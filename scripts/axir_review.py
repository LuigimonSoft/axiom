"""Optional local finite AXIR review. All supplied paths and executable are trusted."""
import hashlib
import json
import os
from pathlib import Path
import re
import selectors
import signal
import stat
import subprocess
import sys
import tempfile
import time

MIB = 1024 * 1024
CAPS = (4 * MIB, 65536)
AGG = 64 * MIB
SAFE = 2**53
IDENT = re.compile(r"axc1-sha256:[0-9a-f]{64}\Z")
PRINTABLE = re.compile(r"[ -~]*\Z")


class Stop(Exception):
    pass


def need(condition, reason):
    if not condition:
        raise Stop(reason)


def sha(data):
    return hashlib.sha256(data).hexdigest()


def canonical(value):
    return json.dumps(value, ensure_ascii=True, sort_keys=True,
                      separators=(",", ":")).encode("ascii")


def integer(token):
    need(len(token) <= 17 and token != "-0", "JSON integer token")
    value = int(token)
    need(-SAFE <= value <= SAFE, "JSON integer range")
    return value


def reject_number(token):
    raise Stop("JSON unsupported number")


def unique(pairs):
    result = {}
    for k, v in pairs:
        need(k not in result, "JSON duplicate key")
        result[k] = v
    return result


def decode(data):
    # Lexical container bound before invoking the recursive standard decoder.
    depth = count = 0
    quoted = escaped = scalar = False
    for c in data:
        if quoted:
            if escaped:
                escaped = False
            elif c == 92:
                escaped = True
            elif c == 34:
                quoted = False
        elif c == 34:
            quoted = True
            scalar = False
            count += 1
        elif c in (91, 123):
            scalar = False
            count += 1
            depth += 1
            need(depth <= 40, "JSON depth")
        elif c in (93, 125):
            depth -= 1
            need(depth >= 0, "JSON delimiters")
            scalar = False
        elif c in b" \t\r\n,:":
            scalar = False
        elif not scalar:
            scalar = True
            count += 1
        need(count <= 262144, "JSON lexical value/key count")
    try:
        value = json.loads(data.decode("utf-8"), object_pairs_hook=unique,
                           parse_int=integer, parse_float=reject_number,
                           parse_constant=reject_number)
    except (ValueError, UnicodeError, RecursionError) as exc:
        raise Stop("JSON syntax") from exc
    stack = [value]
    count = 0
    while stack:
        item = stack.pop()
        count += 1
        need(count <= 262144, "JSON value/key count")
        if isinstance(item, dict):
            stack.extend(item.keys())
            stack.extend(item.values())
        elif isinstance(item, list):
            stack.extend(item)
        elif isinstance(item, str):
            need(len(item) <= 4096 and PRINTABLE.fullmatch(item),
                 "JSON string subset")
    return value


def unit_ids(value):
    stack = [value]
    while stack:
        item = stack.pop()
        if isinstance(item, dict):
            stack.extend(item.values())
        elif isinstance(item, list):
            stack.extend(item)
        else:
            need(isinstance(item, str) or
                 (type(item) is int and 0 <= item <= SAFE), "unit subset")
    need(isinstance(value, dict) and isinstance(value.get("instructions"), list),
         "unit instructions")
    ids = []
    for row in value["instructions"]:
        need(isinstance(row, dict) and isinstance(row.get("id"), str)
             and row["id"], "unit instruction id")
        ids.append(row["id"])
    return ids


def identity(value):
    return isinstance(value, str) and IDENT.fullmatch(value) is not None


def nonnegative(value):
    return type(value) is int and value >= 0


def keys(value, names):
    return isinstance(value, dict) and set(value) == set(names.split())


DIAG = ("actual_type assumptions base_identity contract counterexample "
        "dependencies expected_type first_error location message_key node_id "
        "outcome_class phase preconditions rank rule_id schema witness_status")


def diagnostic(obj, established, ids, evaluation):
    need(keys(obj, DIAG), "diagnostic fields")
    need(obj["schema"] == "axir-diagnostic-v1" and obj["contract"] == "p0.2",
         "diagnostic version")
    rule = obj["rule_id"]
    need(isinstance(rule, str) and rule and obj["message_key"] == rule,
         "diagnostic rule")
    need(all(obj[k] == [] for k in ("assumptions", "dependencies", "preconditions"))
         and obj["counterexample"] is None, "diagnostic evidence")
    for k in ("actual_type", "expected_type", "node_id"):
        need(obj[k] is None or isinstance(obj[k], str), "diagnostic type")
    h = obj["base_identity"]
    need(h is None or (identity(h) and (established is None or h == established)),
         "diagnostic identity")
    rank = obj["rank"]
    loc = obj["location"]
    doc = None
    if rank is None:
        need(all(obj[k] is None for k in ("phase", "location", "first_error",
                                          "node_id", "base_identity")), "emergency shape")
    else:
        need(isinstance(rank, list) and len(rank) == 4
             and all(nonnegative(x) for x in rank) and rank[0] <= 4
             and nonnegative(obj["phase"]) and obj["phase"] == rank[1],
             "diagnostic rank")
        doc = ("base", "patch", "input", "candidate", "request")[rank[0]]
        if loc is not None:
            need(isinstance(loc, dict) and loc.get("doc") == doc, "location document")
            if loc.get("space") == "canonical":
                need(keys(loc, "doc space pointer") and isinstance(loc["pointer"], str),
                     "canonical location")
            else:
                need(keys(loc, "doc space start end") and loc["space"] == "raw"
                     and nonnegative(loc["start"]) and nonnegative(loc["end"])
                     and loc["start"] <= loc["end"], "raw location")
    cls = ("RESOURCE_EXHAUSTED" if rule.startswith("LIMIT.") else
           "INTERNAL_FAILURE" if rule == "INTERNAL.FAILURE" else
           "PROGRAM_ERROR" if rule.startswith("EVAL.") else
           "INVALID_INPUT" if rule.startswith("INPUT.") or doc == "input" else
           "PATCH_REJECTED" if rule.startswith("PATCH.") or doc in ("patch", "candidate")
           else "INVALID_IR")
    need(obj["outcome_class"] == cls, "diagnostic class")
    need(obj["witness_status"] == "none" or
         (obj["witness_status"] == "omitted_limit" and cls == "RESOURCE_EXHAUSTED"
          and rank is None), "diagnostic witness")
    if cls != "PROGRAM_ERROR":
        need(obj["first_error"] is None, "diagnostic first_error")
        raise Stop(cls + " " + rule)
    need(evaluation and rule in ("EVAL.DIV_ZERO", "EVAL.OVERFLOW")
         and rank is not None, "unexpected program error")
    i = rank[2]
    need(rank == [0, 9, i, int(rule == "EVAL.OVERFLOW")]
         and nonnegative(obj["first_error"]) and obj["first_error"] == i
         and loc == {"doc": "base", "space": "canonical", "pointer": "/instructions/" + str(i)}
         and h == established and i < len(ids) and obj["node_id"] == ids[i]
         and obj["actual_type"] is None and obj["expected_type"] is None
         and obj["witness_status"] == "none", "program error binding")
    return ("PROGRAM_ERROR", rule, i, ids[i])


def response(stage, status, out, err, established=None, ids=()):
    need(status in (0, 2) and not err, "status/stderr")
    obj = decode(out)
    need(canonical(obj) == out, "noncanonical response")
    if status == 2:
        return diagnostic(obj, established, ids, stage in ("E0", "E1"))
    if stage in ("V0", "V1"):
        need(keys(obj, "base_identity valid") and obj["valid"] is True
             and identity(obj["base_identity"]), "validation envelope")
        return obj["base_identity"]
    if stage == "P":
        need(keys(obj, "base_identity candidate candidate_identity disposition")
             and obj["base_identity"] == established
             and identity(obj["candidate_identity"])
             and isinstance(obj["candidate"], dict)
             and obj["disposition"] == "STRUCTURAL_CANDIDATE", "patch envelope")
        return obj
    need(keys(obj, "ok") and isinstance(obj["ok"], str)
         and re.fullmatch(r"0|-?[1-9][0-9]{0,18}", obj["ok"])
         and -(2**63) <= int(obj["ok"]) < 2**63, "evaluation envelope")
    return ("SUCCESS", obj["ok"])


def signature(s):
    return (s.st_dev, s.st_ino, s.st_mode, s.st_size, s.st_mtime_ns, s.st_ctime_ns)


def read_regular(path, cap):
    fd = os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK)
    with os.fdopen(fd, "rb") as stream:
        initial = os.fstat(stream.fileno())
        need(stat.S_ISREG(initial.st_mode) and initial.st_size <= cap, "source type/size")
        data = stream.read(cap + 1)
        final = os.fstat(stream.fileno())
    need(len(data) <= cap and len(data) == initial.st_size
         and signature(initial) == signature(final), "file changed/size")
    return data, signature(final)


def absolute(raw):
    need(os.path.isabs(raw) and ".." not in Path(raw).parts, "absolute path required")
    return Path(raw)


class Review:
    def __init__(self):
        self.w = None
        self.files = {}
        self.partial = set()
        self.directory = None
        self.total = 0
        self.start = None
        self.counts = dict(attempted=0, launched=0, exited=0, captured=0, accepted=0,
                           pairs=0, changed=0)
        self.stage = "PRECHECK"
        self.faults = []
        self.rows = []
        self.n = 0
        self.h0 = self.h1 = None
        self.provenance = {}

    def dirsig(self):
        s = self.w.lstat()
        return (s.st_dev, s.st_ino, s.st_mode)

    def put(self, name, data, mode=0o400):
        path = self.w / name
        initial = 0o700 if mode == 0o500 else 0o600
        fd = os.open(path, os.O_WRONLY | os.O_CREAT | os.O_EXCL | os.O_NOFOLLOW, initial)
        self.partial.add(name)
        with os.fdopen(fd, "wb") as stream:
            need(stream.write(data) == len(data), "short write")
            stream.flush()
        os.chmod(path, mode)
        actual, sig = read_regular(path, len(data))
        need(actual == data and stat.S_IMODE(sig[2]) == mode
             and signature(path.lstat()) == sig, "artifact write verification")
        self.files[name] = (sig, len(data), sha(data))
        self.partial.remove(name)

    def check(self):
        need(self.dirsig() == self.directory, "workspace metadata")
        need(set(os.listdir(self.w)) == set(self.files) | self.partial, "workspace inventory")
        for name, (sig, length, digest) in self.files.items():
            path = self.w / name
            need(signature(path.lstat()) == sig, "artifact metadata: " + name)
            data, current = read_regular(path, length)
            need(current == sig and sha(data) == digest, "artifact bytes: " + name)
        for name in self.partial:
            need(stat.S_ISREG((self.w / name).lstat().st_mode), "partial artifact type")

    def preflight(self, argv):
        need(sys.platform in ("linux", "darwin") and os.name == "posix", "platform")
        need(5 <= len(argv) <= 68, "usage: EXE BASE PATCH OUTPUT_PARENT INPUT [INPUT ...]")
        self.n = len(argv) - 4
        exe, base, patch, parent, *inputs = map(absolute, argv)
        need(stat.S_ISDIR(parent.lstat().st_mode), "output parent")
        paths = [exe, base, patch] + inputs
        names = ["executable", "base.json", "patch.json"] + [
            "input-%03d.json" % i for i in range(1, self.n + 1)]
        caps = [128 * MIB, 2 * MIB, 256 * 1024] + [65536] * self.n
        seen_paths, seen_inodes, originals = set(), set(), {}
        for path, name, cap in zip(paths, names, caps):
            resolved = path.resolve(strict=True)
            data, sig = read_regular(path, cap)
            need(resolved not in seen_paths and sig[:2] not in seen_inodes,
                 "source alias")
            need(signature(path.lstat()) == sig, "source path changed")
            if name == "executable":
                need(sig[2] & 0o111, "source executable mode")
            seen_paths.add(resolved)
            seen_inodes.add(sig[:2])
            originals[name] = data
            self.provenance[name] = [str(path), sig, len(data), sha(data)]
        self.stage = "SNAPSHOT"
        self.w = Path(tempfile.mkdtemp(prefix="axir-review-", dir=parent.resolve()))
        self.directory = self.dirsig()
        need(stat.S_IMODE(self.directory[2]) == 0o700, "workspace mode")
        for name, data in originals.items():
            self.put(name, data, 0o500 if name == "executable" else 0o400)
        return originals["base.json"]

    def deadline(self):
        return self.start + 600_000_000_000

    def capture(self, argv, begin):
        streams = [bytearray(), bytearray()]
        eof = [False, False]
        status = None
        faults = []
        child = None
        end = min(begin + 30_000_000_000, self.deadline())

        def clock_check():
            need(time.monotonic_ns() < end, "capture deadline")

        try:
            clock_check()
            child = subprocess.Popen(argv, cwd=self.w, stdin=subprocess.DEVNULL,
                                     stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                                     start_new_session=True, shell=False)
            self.counts["launched"] += 1
            with selectors.DefaultSelector() as sel:
                for i, pipe in enumerate((child.stdout, child.stderr)):
                    os.set_blocking(pipe.fileno(), False)
                    sel.register(pipe, selectors.EVENT_READ, i)
                while True:
                    clock_check()
                    remaining = (end - time.monotonic_ns()) / 1e9
                    ready = sel.select(max(0, min(0.05, remaining)))
                    clock_check()
                    for key, _ in sorted(ready, key=lambda event: event[0].data):
                        clock_check()
                        i = key.data
                        try:
                            chunk = os.read(key.fd, 4096)
                        except BlockingIOError:
                            continue
                        clock_check()
                        if not chunk:
                            eof[i] = True
                            sel.unregister(key.fileobj)
                            continue
                        room = min(CAPS[i] - len(streams[i]), AGG - self.total)
                        admitted = chunk[:room]
                        streams[i].extend(admitted)
                        self.total += len(admitted)
                        need(len(admitted) == len(chunk), "capture overflow")
                    clock_check()
                    if status is None:
                        status = child.poll()
                    clock_check()
                    if all(eof) and status is not None:
                        break
        except KeyboardInterrupt:
            faults.append("capture interrupted by user")
        except (OSError, Stop, ValueError) as exc:
            faults.append(str(exc))
        finally:
            if child is not None:
                if faults:
                    # Separate bounded cleanup; never retain additional bytes.
                    for sig, seconds in ((signal.SIGTERM, 2), (signal.SIGKILL, 2)):
                        try:
                            os.killpg(child.pid, sig)
                        except ProcessLookupError:
                            pass
                        except OSError as exc:
                            faults.append("cleanup: " + str(exc))
                        until = time.monotonic() + seconds
                        while time.monotonic() < until:
                            try:
                                if status is None:
                                    status = child.poll()
                                os.killpg(child.pid, 0)
                            except ProcessLookupError:
                                if status is not None:
                                    break
                            except OSError as exc:
                                faults.append("cleanup: " + str(exc))
                                break
                            time.sleep(0.01)
                    if status is None:
                        status = child.poll()
                    if status is None:
                        faults.append("cleanup: terminal status unavailable")
                for pipe in (child.stdout, child.stderr):
                    try:
                        pipe.close()
                    except OSError as exc:
                        faults.append("capture close: " + str(exc))
        if status is not None:
            self.counts["exited"] += 1
        complete = all(eof) and status is not None and not faults
        return (child is not None, status, tuple(map(bytes, streams)), eof, complete,
                time.monotonic_ns() - begin, faults)

    def call(self, stage, verb, names, ordinal=None, established=None, ids=(),
             expected_identity=None):
        self.stage = stage if ordinal is None else stage + "(" + str(ordinal) + ")"
        self.check()
        if self.start is None:
            self.start = time.monotonic_ns()
        need(time.monotonic_ns() < self.deadline(), "overall deadline before launch")
        self.counts["attempted"] += 1
        seq = self.counts["attempted"]
        argv = [str(self.w / "executable"), "axir", verb] + [str(self.w / n) for n in names]
        begin = time.monotonic_ns()
        launched, status, streams, eof, complete, elapsed, faults = self.capture(argv, begin)
        if status is not None and status < 0:
            faults.append("signal " + str(-status))
        persisted = []
        prefix = "call-%03d" % seq
        def persist(suffix, data):
            try:
                self.put(prefix + suffix, data)
            except (OSError, Stop) as exc:
                persisted.append(suffix + ": " + str(exc))
        persist(".stdout.bin", streams[0])
        persist(".stderr.bin", streams[1])
        kind = ("not-launched" if not launched else "unknown" if status is None else
                "signal" if status < 0 else "exit")
        snapshots = {n: [self.files[n][1], self.files[n][2]] for n in sorted(self.files)
                     if not n.startswith("call-")}
        fields = [
            ("attempt", seq), ("stage", stage), ("input ordinal", ordinal),
            ("argv", argv), ("cwd", str(self.w)),
            ("executable SHA256", self.files["executable"][2]),
            ("snapshots", snapshots), ("launched", launched),
            ("terminal kind", kind), ("terminal value", abs(status) if status is not None else None),
            ("stdout", [len(streams[0]), sha(streams[0])]),
            ("stderr", [len(streams[1]), sha(streams[1])]),
            ("EOF", eof), ("capture complete", complete), ("elapsed ns", elapsed),
            ("capture fault", faults or None), ("persistence fault", persisted[:] or None)]
        meta = "".join(k + ": " + json.dumps(v, ensure_ascii=True) + "\n" for k, v in fields)
        persist(".meta.txt", meta.encode("ascii"))
        if complete and not persisted:
            self.counts["captured"] += 1
        faults.extend(persisted)
        try:
            self.check()
        except (OSError, Stop) as exc:
            faults.append("postcheck: " + str(exc))
        if time.monotonic_ns() >= self.deadline():
            faults.append("overall deadline after postcheck")
        if faults:
            self.faults.extend(self.stage + ": " + f for f in faults)
            raise Stop("call not admitted")
        result = response(stage, status, *streams, established, ids)
        if expected_identity is not None:
            need(result == expected_identity, "candidate identity mismatch")
        self.counts["accepted"] += 1
        return result

    def run(self, argv):
        try:
            base = self.preflight(argv)
            self.h0 = self.call("V0", "validate", ["base.json"])
            self.stage = "M"
            base_ids = unit_ids(decode(base))
            patch = self.call("P", "patch", ["base.json", "patch.json"], established=self.h0)
            self.stage = "X"
            candidate = patch["candidate"]
            candidate_ids = unit_ids(candidate)
            data = canonical(candidate)
            need(len(data) <= MIB, "candidate size")
            self.put("candidate.json", data)
            self.h1 = self.call("V1", "validate", ["candidate.json"],
                                expected_identity=patch["candidate_identity"])
            for i in range(1, self.n + 1):
                name = "input-%03d.json" % i
                row = [i, None, None]
                self.rows.append(row)
                row[1] = self.call("E0", "evaluate", ["base.json", name], i, self.h0, base_ids)
                row[2] = self.call("E1", "evaluate", ["candidate.json", name], i,
                                   self.h1, candidate_ids)
                self.counts["pairs"] += 1
                self.counts["changed"] += int(row[1] != row[2])
        except (OSError, Stop, ValueError) as exc:
            if str(exc) != "call not admitted":
                self.faults.append(self.stage + ": " + str(exc))
        if self.w is None:
            print("INCOMPLETE:", self.faults, file=sys.stderr)
            return 1
        try:
            self.check()
        except (OSError, Stop) as exc:
            self.faults.append("final integrity: " + str(exc))
        complete = not self.faults and self.counts["pairs"] == self.n
        label = ("INCOMPLETE" if not complete else "COMPLETE — OBSERVED DIFFERENCE"
                 if self.counts["changed"] else "COMPLETE — NO OBSERVED DIFFERENCE")
        # Actual partial/absent artifacts stay untouched; enumerate what exists.
        try:
            inventory = sorted(os.listdir(self.w))
            # Report the capture files planned for each actual attempt, even if
            # their exclusive creation failed. This view excludes report.txt
            # itself, whose write and final check take place subsequently.
            planned = set(self.files) | self.partial
            for attempt in range(1, self.counts["attempted"] + 1):
                for suffix in (".stdout.bin", ".stderr.bin", ".meta.txt"):
                    planned.add("call-%03d" % attempt + suffix)
            observations = {}
            for name in sorted(planned | set(inventory)):
                record = {"planned": name in planned}
                try:
                    info = (self.w / name).lstat()
                    record.update(presence="present", size=info.st_size,
                                  mode=oct(stat.S_IMODE(info.st_mode)))
                except FileNotFoundError:
                    record.update(presence="absent", size=None, mode=None)
                except OSError as exc:
                    record.update(presence="unavailable", size=None, mode=None,
                                  error=str(exc))
                observations[name] = record
            lines = [label, "Human review required; no automatic application.",
                     "workspace: " + str(self.w), "requested: " + str(self.n)]
            lines.extend(k + ": " + str(v) for k, v in self.counts.items())
            lines += ["H0: " + str(self.h0), "H1: " + str(self.h1),
                      "provenance: " + json.dumps(self.provenance),
                      "faults: " + json.dumps(self.faults),
                      "rows: " + json.dumps(self.rows),
                      "artifacts: " + json.dumps(inventory),
                      "artifact observations before report: " + json.dumps(observations),
                      "partial: " + json.dumps({n: (self.w / n).lstat().st_size
                                                  for n in self.partial if n in inventory})]
            self.put("report.txt", ("\n".join(lines) + "\n").encode("utf-8"))
            self.check()
        except (OSError, Stop) as exc:
            print("INCOMPLETE: report/final check:", exc, "workspace:", self.w,
                  "prior faults:", json.dumps(self.faults), file=sys.stderr)
            # Best-effort actual evidence if even the human report cannot persist.
            planned = set(self.files) | self.partial | {"report.txt"}
            for attempt in range(1, self.counts["attempted"] + 1):
                for suffix in (".stdout.bin", ".stderr.bin", ".meta.txt"):
                    planned.add("call-%03d" % attempt + suffix)
            for name in sorted(planned):
                try:
                    info = (self.w / name).lstat()
                    print("artifact:", name, "present", info.st_size,
                          oct(stat.S_IMODE(info.st_mode)), file=sys.stderr)
                except FileNotFoundError:
                    print("artifact:", name, "absent", file=sys.stderr)
                except OSError as inspect_error:
                    print("artifact:", name, "unavailable", inspect_error, file=sys.stderr)
            return 1
        print(label + ": " + str(self.w))
        return 0 if complete else 1


if __name__ == "__main__":
    sys.exit(Review().run(sys.argv[1:]))
