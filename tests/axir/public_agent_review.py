"""M1 public expected-only pilot. Do not run without separate authorization."""
import copy
import hashlib
import json
import os
from pathlib import Path
import stat
import subprocess
import sys
import tempfile

# Exact independent M1 pins from Vega #8294141824; recipes from #8292703760.
PINS = """F 499 43558c898ac66a62137a07a2719a68e803e13d0fefc5361321b3649b1f7e09a6
A 499 aad492aa957aab29bf1a3f6d67a2fd35673cf9cb03a3af9fab007deed08187b1
P 827 14d07ad1b644eea3c01aee4ccdb8f25335eb8201be2de883a1ad8272cf2b60d9
Ps 827 c212a6dec2fe9c101b9ffb1347b2fbaa691912db068c3bb1a38d5bb2d7598b53
Po 753 32a4adb1914d32b72c720cfdb7dfc1922da452b17193016aa8e879ec0c053bf8
VF 109 5c79e43c53a199705d9b6201896e3fbdcd71cd3b132c776a96d994b9a07e255c
VA 109 3565c9a3952c6e1330f437ea21ae955503f88e3ce0ef9f24a7e3ec6598f4f957
T 745 ac99df09a8d30faeb9e9ec1b0aae7d87d43279c5e01277d8a7366aa9e55cbd39
B0 418 2c9b2ecebdef1b1ff2aae9aef9fc6dd8c6f4efebdc3c1321b728c709bf46ecac
J 495 ac7c2873aaf93383fef1f68d7dba008283076461fa315dff5d7daa0da335e009
S 506 466f2bcb6111411ffcb1e8fece072941ce3b5a7a6805fc36d591a2c05bcc747e
OLD 500 85d198ca502c2f010c98cd0df516d64cc94b4f5eba6619d66fe0259036ed5dca
EF0 503 ae4e0709b2ec2666a8191611832a61c83841e4a272f717f8cd90a3987b484343
EF1 503 caca2d2831edb1da65e2087138620237922d7f79bb489420a49c1ee0a29f1089
EA0 503 46c74fbc4c117c27f070c78058f795da3b794b81effdea51ca3da79fc65295ea
EA1 503 da7e6ee396f1070fc764921215451703d4d086950372dded3de70402be58e3c8
I1 17 bf97697a966e97c0bbdd78f5bffbf859605a0b74e8cefd04fc63632866d867c0
I2 17 cc1b42aadfb208e659f4262fba4b48f2dae015c73624870df12f483bd9148af0
I3 35 244bf07e9e1f0b64fed6803d619a9748821aceda857c3519b82ed316359e871f
I4 35 47a7be3840de09453d3a1a36b36d7bd57b5994c4c5a21edd87ebb7c5ea093dfc
I5 36 456f720dfad91bd5f8ba9f0322273cdefecbffa258c8df8d5ba155c97e4ede54
I6 2 4f53cda18c2baa0c0354bb5f9a3ecbe5ed12ab4d8e11ba873c2f11161202b945
I7 35 2cf14bd8f8ee124f4336a9307621020b5fe5f9b1e350a2b94515e30ecec6fd33
O22 11 dd9fc87ca7851bc3d45ddcb8c9adad62b584e8d0ab4859a83fffdbf69b7d67af
O-2 11 f8f00e9fab47b44bcf67d1449fc93716f3ad153d9f18b29eda04d9edb9242139
O7 10 500077bf768c8dd9fd1398a8a9c958835b2966ad7036efe619b4de3d6928e6b2
O9223372036854775807 28 197c4aa4cb671cda4039a9c7ee7c363598e87a9c39b8ed13c1863d28ead19c26
O9223372036854775805 28 025d39f0e6c9bfe4e76fbd483570ec681ac1a39d553b77dfe0a74a83f6fdfe03
Fws 501 1db86db4c0a7a58e27b9f9e36916a2ffe0304ce53beeb26c75555add687fa959
Pws 828 25f61d74504e697d8974acdfed0cde9fadf2d1c53f44b12a9bee76dff41352b3
Iws 19 d103c3af607428416b54cfbe929f449edf64c2a1ccde811ed7f4b765b4ac6ed7
empty 0 e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855
badbase 2 44136fa355b3678a1146ad16f7e8649e94fb4fc21fe77e8310c060f61caaff8a"""


def c(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":")).encode("ascii")


def h(data):
    return hashlib.sha256(data).hexdigest()


def identity(data):
    return "axc1-sha256:" + h(b"axc/1\0axir.p0.structural\0" +
                             len(data).to_bytes(8, "big") + data)


def dictionary():
    # Lossless expansion of independently derived Vega V0/M1, not product output.
    f = json.loads(r'{"contract":"p0.2","effects":[],"inputs":["I64","I64","I64","I64"],"instructions":[{"args":[{"input":0},{"input":1}],"id":"a","op":"checked.add","type":"I64"},{"args":[{"node":"a"},{"input":2}],"id":"b","op":"checked.mul","type":"I64"},{"args":[{"input":1},{"input":3}],"id":"c","op":"checked.sub","type":"I64"},{"args":[{"node":"b"},{"node":"c"}],"id":"d","op":"checked.add","type":"I64"}],"return":{"node":"d"},"return_type":"Result<I64,ArithmeticError>","schema":"axir-p0-v1","unit":"public_fan"}')
    a = copy.deepcopy(f)
    a["instructions"][0]["op"] = "checked.sub"
    hf, ha = identity(c(f)), identity(c(a))
    assert hf == "axc1-sha256:40db48fe2c15074ce2dc58cd6a8c7b3ce8bb6def674e906028f577dea3412847"
    assert ha == "axc1-sha256:0405ab18ace5e8c596f938a005ac443038f57510e102cebb6b9f087211193476"
    p = {"assumptions": [], "base_identity": hf, "contract": "p0.2",
         "edits": [{"new": a["instructions"][0], "old": f["instructions"][0],
                    "path": "/instructions/0"}],
         "evidence_refs": [], "expected_candidate_identity": ha, "intent": "repair",
         "preconditions": [], "read_set": sorted([
             "/contract", "/effects", "/inputs", "/inputs/0", "/inputs/1",
             "/inputs/2", "/inputs/3", "/instructions", "/instructions/0",
             "/instructions/1", "/instructions/2", "/instructions/3", "/return",
             "/return_type", "/schema", "/unit", "@limits/p0.2"]),
         "requested_review": "independent", "schema": "axir-patch-v1",
         "write_set": ["/instructions/0"]}
    ps = copy.deepcopy(p)
    ps["base_identity"] = ha
    po = copy.deepcopy(p)
    po["expected_candidate_identity"] = None
    po["edits"][0]["old"]["op"] = "checked.mul"

    def d(ident, rule, rank, doc, pointer, node, cls, expected=None, actual=None):
        return c({"actual_type": actual, "assumptions": [], "base_identity": ident,
                  "contract": "p0.2", "counterexample": None, "dependencies": [],
                  "expected_type": expected,
                  "first_error": rank[2] if cls == "PROGRAM_ERROR" else None,
                  "location": {"doc": doc, "pointer": pointer, "space": "canonical"},
                  "message_key": rule, "node_id": node, "outcome_class": cls,
                  "phase": rank[1], "preconditions": [], "rank": rank,
                  "rule_id": rule, "schema": "axir-diagnostic-v1",
                  "witness_status": "none"})

    result = {
        "F": c(f), "A": c(a), "P": c(p), "Ps": c(ps), "Po": c(po),
        "VF": c({"base_identity": hf, "valid": True}),
        "VA": c({"base_identity": ha, "valid": True}),
        "T": c({"base_identity": hf, "candidate": a, "candidate_identity": ha,
                "disposition": "STRUCTURAL_CANDIDATE"}),
        "B0": d(None, "IR.MISSING", [0, 3, 0, 1], "base", "/contract", None, "INVALID_IR"),
        "J": d(hf, "INPUT.ARITY", [2, 8, 0, 0], "input", "", None,
               "INVALID_INPUT", "array", "array"),
        "S": d(hf, "PATCH.STALE", [1, 10, 1, 1], "patch", "/base_identity", None,
               "PATCH_REJECTED"),
        "OLD": d(hf, "PATCH.OLD", [1, 10, 3, 1], "patch", "/edits/0/old", None,
                 "PATCH_REJECTED"),
        "I1": b'["2","3","4","1"]', "I2": b'["2","0","4","1"]',
        "I3": b'["9223372036854775807","1","2","0"]',
        "I4": b'["9223372036854775807","1","1","0"]',
        "I5": b'["9223372036854775807","-1","1","0"]',
        "I6": b'[]', "I7": b'["2","0","9223372036854775807","0"]',
        "empty": b"", "badbase": b"{}"}
    for prefix, ident in (("EF", hf), ("EA", ha)):
        for i, node in enumerate(("a", "b")):
            result[prefix + str(i)] = d(ident, "EVAL.OVERFLOW", [0, 9, i, 1],
                                          "base", "/instructions/" + str(i), node,
                                          "PROGRAM_ERROR")
    for decimal in ("22", "-2", "7", "9223372036854775807", "9223372036854775805"):
        result["O" + decimal] = c({"ok": decimal})
    result["Fws"] = b" " + result["F"] + b"\n"
    result["Pws"] = result["P"] + b"\n"
    result["Iws"] = b" " + result["I1"] + b"\n"
    pins = {name: (int(size), digest) for name, size, digest in
            (line.split() for line in PINS.splitlines() if line)}
    assert len(pins) == 33 and set(result) == set(pins)
    for name, data in result.items():
        assert (len(data), h(data)) == pins[name], name
    return result


# Exact M1 table: source tokens, ordered stdout tokens, accepted/pairs/changed,
# candidate presence, terminal label and first fatal stage/rule.
CASES = [
    ("R01", "F P I1", "VF T VA O22 O-2", 5, 1, 1, True, "D", None),
    ("R02", "F P I2", "VF T VA O7 O7", 5, 1, 0, True, "U", None),
    ("R03", "F P I3", "VF T VA EF0 EA1", 5, 1, 1, True, "D", None),
    ("R04", "F P I4", "VF T VA EF0 O9223372036854775807", 5, 1, 1, True, "D", None),
    ("R05", "F P I5", "VF T VA O9223372036854775805 EA0", 5, 1, 1, True, "D", None),
    ("R06", "F Ps I1", "VF S", 1, 0, 0, False, "I", "P: PATCH_REJECTED PATCH.STALE"),
    ("R07", "F Po I1", "VF OLD", 1, 0, 0, False, "I", "P: PATCH_REJECTED PATCH.OLD"),
    ("R08", "badbase P I1", "B0", 0, 0, 0, False, "I", "V0: INVALID_IR IR.MISSING"),
    ("R09", "F P I6", "VF T VA J", 3, 0, 0, True, "I", "E0(1): INVALID_INPUT INPUT.ARITY"),
    ("R10", "Fws Pws Iws", "VF T VA O22 O-2", 5, 1, 1, True, "D", None),
    ("R11", "F P I2 I1", "VF T VA O7 O7 O22 O-2", 7, 2, 1, True, "D", None),
    ("R12", "F P I2 I6", "VF T VA O7 O7 J", 5, 1, 0, True, "I", "E0(2): INVALID_INPUT INPUT.ARITY"),
    ("R13", "F P I7", "VF T VA EF1 EA1", 5, 1, 0, True, "U", None),
]
LABELS = {"D": "COMPLETE — OBSERVED DIFFERENCE",
          "U": "COMPLETE — NO OBSERVED DIFFERENCE", "I": "INCOMPLETE"}


def mode(path, expected):
    s = path.lstat()
    assert stat.S_ISREG(s.st_mode) and stat.S_IMODE(s.st_mode) == expected, path


def fields(path):
    records = path.read_text(encoding="ascii").splitlines()
    pairs = [line.split(": ", 1) for line in records]
    assert len({k for k, _ in pairs}) == len(records)
    return {k: json.loads(v) for k, v in pairs}


def run_case(root, exe, script, fixture, case):
    rid, sources, tokens, accepted, pairs, changed, candidate, label, fatal = case
    home = root / rid
    home.mkdir()
    output = home / "output"
    output.mkdir()
    source_names = ["base.json", "patch.json"] + [
        "input-%03d.json" % i for i in range(1, len(sources.split()) - 1)]
    originals = {}
    for name, token in zip(source_names, sources.split()):
        path = home / name
        path.write_bytes(fixture[token])
        originals[path] = fixture[token]
    original_stat = {path: path.stat() for path in originals}
    exe_bytes = exe.read_bytes()
    exe_stat = exe.stat()
    proc = subprocess.run([sys.executable, "-B", str(script), str(exe),
                           str(home / "base.json"), str(home / "patch.json"),
                           str(output), *[str(home / name) for name in source_names[2:]]],
                          cwd=home, stdin=subprocess.DEVNULL, capture_output=True,
                          timeout=620, check=False)
    assert proc.returncode == int(label == "I"), (rid, proc.returncode, proc.stderr)
    assert not proc.stderr, (rid, proc.stderr)
    dirs = list(output.iterdir())
    assert len(dirs) == 1
    w = dirs[0]
    assert stat.S_ISDIR(w.lstat().st_mode) and stat.S_IMODE(w.lstat().st_mode) == 0o700
    assert proc.stdout == (LABELS[label] + ": " + str(w) + "\n").encode("utf-8")
    expected = {name: fixture[token] for name, token in zip(source_names, sources.split())}
    expected["executable"] = exe_bytes
    if candidate:
        expected["candidate.json"] = fixture["A"]
    for name, raw in expected.items():
        mode(w / name, 0o500 if name == "executable" else 0o400)
        assert (w / name).read_bytes() == raw, (rid, name)
    plan = [("V0", None, "validate", ["base.json"]),
            ("P", None, "patch", ["base.json", "patch.json"]),
            ("V1", None, "validate", ["candidate.json"])]
    for i, name in enumerate(source_names[2:], 1):
        plan += [("E0", i, "evaluate", ["base.json", name]),
                 ("E1", i, "evaluate", ["candidate.json", name])]
    names = set(expected) | {"report.txt"}
    count = len(tokens.split())
    meta_order = ["attempt", "stage", "input ordinal", "argv", "cwd", "executable SHA256",
                  "snapshots", "launched", "terminal kind", "terminal value", "stdout",
                  "stderr", "EOF", "capture complete", "elapsed ns", "capture fault",
                  "persistence fault"]
    expected_rows = []
    for i, (token, (stage, ordinal, verb, args)) in enumerate(zip(tokens.split(), plan), 1):
        prefix = "call-%03d" % i
        out, err, meta = [w / (prefix + suffix) for suffix in
                          (".stdout.bin", ".stderr.bin", ".meta.txt")]
        names.update((out.name, err.name, meta.name))
        for path in (out, err, meta):
            mode(path, 0o400)
        raw = fixture[token]
        assert out.read_bytes() == raw and err.read_bytes() == b"", (rid, token)
        status = 0 if token in ("VF", "T", "VA") or token.startswith("O") and token != "OLD" else 2
        md = fields(meta)
        assert list(md) == meta_order
        assert md["attempt"] == i and md["stage"] == stage and md["input ordinal"] == ordinal
        assert md["argv"] == [str(w / "executable"), "axir", verb, *[str(w / a) for a in args]]
        assert md["cwd"] == str(w) and md["executable SHA256"] == h(exe_bytes)
        snapshots = {n: [len(data), h(data)] for n, data in expected.items()
                     if n != "candidate.json" or i >= 3}
        assert md["snapshots"] == snapshots
        assert md["launched"] is True and md["terminal kind"] == "exit" and md["terminal value"] == status
        assert md["stdout"] == [len(raw), h(raw)] and md["stderr"] == [0, h(b"")]
        assert md["EOF"] == [True, True] and md["capture complete"] is True
        assert type(md["elapsed ns"]) is int and md["elapsed ns"] >= 0
        assert md["capture fault"] is None and md["persistence fault"] is None
        if stage == "E0":
            expected_rows.append([ordinal, None, None])
        if stage in ("E0", "E1") and i <= accepted:
            obj = json.loads(raw)
            value = ["SUCCESS", obj["ok"]] if status == 0 else [
                "PROGRAM_ERROR", obj["rule_id"], obj["first_error"], obj["node_id"]]
            expected_rows[-1][1 if stage == "E0" else 2] = value
    assert set(os.listdir(w)) == names
    mode(w / "report.txt", 0o400)
    lines = (w / "report.txt").read_text(encoding="utf-8").splitlines()
    assert lines[0] == LABELS[label] and "Human review required" in lines[1]
    report = dict(line.split(": ", 1) for line in lines[2:])
    assert report["workspace"] == str(w)
    assert int(report["requested"]) == len(source_names) - 2
    for key in ("attempted", "launched", "exited", "captured"):
        assert int(report[key]) == count, (rid, key)
    for key, value in (("accepted", accepted), ("pairs", pairs), ("changed", changed)):
        assert int(report[key]) == value, (rid, key)
    assert json.loads(report["faults"]) == ([] if fatal is None else [fatal])
    assert json.loads(report["rows"]) == expected_rows
    assert report["H0"] == ("None" if rid == "R08" else json.loads(fixture["VF"])["base_identity"])
    assert report["H1"] == (json.loads(fixture["VA"])["base_identity"] if candidate else "None")
    assert set(json.loads(report["artifacts"])) == names - {"report.txt"}
    assert json.loads(report["partial"]) == {}
    # Original bytes, inode and modification metadata; atime is deliberately ignored.
    for path, raw in originals.items():
        assert path.read_bytes() == raw
        before, after = original_stat[path], path.stat()
        assert (before.st_dev, before.st_ino, before.st_mode, before.st_size,
                before.st_mtime_ns, before.st_ctime_ns) == (
                    after.st_dev, after.st_ino, after.st_mode, after.st_size,
                    after.st_mtime_ns, after.st_ctime_ns)
    assert exe.read_bytes() == exe_bytes
    after = exe.stat()
    assert (exe_stat.st_dev, exe_stat.st_ino, exe_stat.st_mode, exe_stat.st_size,
            exe_stat.st_mtime_ns, exe_stat.st_ctime_ns) == (
                after.st_dev, after.st_ino, after.st_mode, after.st_size,
                after.st_mtime_ns, after.st_ctime_ns)
    assert set(os.listdir(home)) == set(source_names) | {"output"}
    return count, accepted, pairs, changed


def main():
    # Explicit executable and trusted isolated output parent; no build or discovery.
    if len(sys.argv) != 3 or not all(os.path.isabs(x) for x in sys.argv[1:]):
        raise SystemExit("usage: public_agent_review.py ABS_EXE ABS_TEST_PARENT")
    if not __debug__:
        raise SystemExit("assertions required")
    fixture = dictionary()  # Fail before any child if any independent pin differs.
    exe, parent = map(Path, sys.argv[1:])
    script = Path(__file__).resolve().parents[2] / "scripts" / "axir_review.py"
    root = Path(tempfile.mkdtemp(prefix="m1-review-", dir=str(parent)))
    totals = [0, 0, 0, 0]
    for case in CASES:
        values = run_case(root, exe, script, fixture, case)
        totals = [a + b for a, b in zip(totals, values)]
        print(case[0] + " PASS")
    assert totals == [57, 52, 10, 6]
    assert len(CASES) == 13 and sum(len(row[1].split()) - 2 for row in CASES) == 15
    print("M1 only: 13 workflows, 57 calls, 52 accepted, 10 pairs, 6 changed; " + str(root))


if __name__ == "__main__":
    main()
