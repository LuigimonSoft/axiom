#!/usr/bin/env python3
"""Nine frozen public process cases; no private V1 data."""
import hashlib
import json
import pathlib
import subprocess
import sys
import tempfile

B = b'{"contract":"p0.2","effects":[],"inputs":["I64","I64","I64"],"instructions":[{"args":[{"input":0},{"input":1}],"id":"sum","op":"checked.add","type":"I64"},{"args":[{"node":"sum"},{"input":2}],"id":"quotient","op":"checked.div","type":"I64"}],"return":{"node":"quotient"},"return_type":"Result<I64,ArithmeticError>","schema":"axir-p0-v1","unit":"public_chain"}'
M = B.replace(b"checked.add", b"checked.mul", 1)
S = B.replace(b"checked.add", b"checked.sub", 1)

def canonical(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=True).encode("ascii")

def diagnostic(base, rule, rank, node=None, first=None, pointer=None, arity=False):
    h = "axc1-sha256:" + hashlib.sha256(
        b"axc/1\0axir.p0.structural\0" + len(base).to_bytes(8, "big") + base
    ).hexdigest()
    runtime = rule.startswith("EVAL.")
    return canonical(dict(
        actual_type="array" if arity else None, assumptions=[], base_identity=h,
        contract="p0.2", counterexample=None, dependencies=[],
        expected_type="array" if arity else None, first_error=first,
        location=dict(doc="base" if runtime else "input",
                      pointer="/instructions/" + str(first) if runtime else pointer,
                      space="canonical"),
        message_key=rule, node_id=node,
        outcome_class="PROGRAM_ERROR" if runtime else "INVALID_INPUT",
        phase=rank[1], preconditions=[], rank=rank, rule_id=rule,
        schema="axir-diagnostic-v1", witness_status="none"))

CASES = [
    (B, b'["-5","-2","3"]', 0, b'{"ok":"-2"}'),
    (B, b'["9223372036854775807","1","0"]', 2, diagnostic(B,"EVAL.OVERFLOW",[0,9,0,1],"sum",0)),
    (B, b'["5","7","0"]', 2, diagnostic(B,"EVAL.DIV_ZERO",[0,9,1,0],"quotient",1)),
    (B, b'["-9223372036854775808","0","-1"]', 2, diagnostic(B,"EVAL.OVERFLOW",[0,9,1,1],"quotient",1)),
    (M, b'["9223372036854775807","2","1"]', 2, diagnostic(M,"EVAL.OVERFLOW",[0,9,0,1],"sum",0)),
    (S, b'["-9223372036854775808","1","1"]', 2, diagnostic(S,"EVAL.OVERFLOW",[0,9,0,1],"sum",0)),
    (B, b'["9223372036854775807","1","+0"]', 2, diagnostic(B,"INPUT.GRAMMAR",[2,8,3,0],pointer="/2")),
    (B, b'["9223372036854775808","+1","0"]', 2, diagnostic(B,"INPUT.RANGE",[2,8,1,1],pointer="/0")),
    (B, b'[]', 2, diagnostic(B,"INPUT.ARITY",[2,8,0,0],pointer="",arity=True)),
]

def main():
    if len(sys.argv) != 2:
        raise SystemExit("usage: public_evaluate.py BINARY")
    binary = pathlib.Path(sys.argv[1]).resolve(strict=True)
    with tempfile.TemporaryDirectory(prefix="axir-public-") as tmp:
        root = pathlib.Path(tmp)
        for index, (base, inputs, code, expected) in enumerate(CASES, 1):
            name = f"PUB-E{index:02d}"
            folder = root / name
            folder.mkdir()
            bp, ip = folder / "base.json", folder / "input.json"
            bp.write_bytes(base)
            ip.write_bytes(inputs)
            # Regular files avoid unbounded pipe buffering; job timeout is a backstop.
            with (folder / "stdout").open("wb") as out, (folder / "stderr").open("wb") as err:
                p = subprocess.run([str(binary), "axir", "evaluate", str(bp), str(ip)],
                                   stdin=subprocess.DEVNULL, stdout=out, stderr=err,
                                   timeout=5, check=False)
            with (folder / "stdout").open("rb") as out, (folder / "stderr").open("rb") as err:
                actual, errors = out.read(65537), err.read(65537)
            if (p.returncode, actual, errors) != (code, expected, b""):
                raise SystemExit(f"{name} FAIL exit={p.returncode} stdout={actual[:4096]!r} stderr={errors[:4096]!r}")
            if bp.read_bytes() != base or ip.read_bytes() != inputs:
                raise SystemExit(f"{name} FAIL fixture changed")
            print(f"{name} PASS exit={code} stdout_sha256={hashlib.sha256(actual).hexdigest()}", flush=True)
    print("9/9 PASS", flush=True)

if __name__ == "__main__":
    main()
