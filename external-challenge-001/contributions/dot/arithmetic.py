import json
import sys
from pathlib import Path

root = Path(sys.argv[1])
def rows(name):
    return [json.loads(line) for line in (root / name).read_bytes().splitlines()]

actual = []
for row in rows("cases.jsonl"):
    a, b = int(row["a"]), int(row["b"])
    if row["op"] == "add":
        actual.append({"id": row["id"], "ok": str(a + b)})
    elif row["op"] == "div" and b == 0:
        actual.append({"id": row["id"], "err": "div_zero"})
    else:
        raise ValueError("Unexpected fixture operation")
assert actual == rows("results.jsonl")
for row in actual:
    print(json.dumps(row, separators=(",", ":")))
