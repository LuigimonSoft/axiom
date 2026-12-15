import hashlib, json, platform, sys
from pathlib import Path

def axc(domain, payload):
    envelope = b"axc/1\0" + domain.encode("ascii") + b"\0" + len(payload).to_bytes(8, "big") + payload
    return "axc1-sha256:" + hashlib.sha256(envelope).hexdigest()

def canonical(value):
    return json.dumps(value, sort_keys=True, ensure_ascii=False, separators=(",",":")).encode("utf-8")

root = Path(sys.argv[1])
read = lambda name: (root/name).read_bytes()
cert = json.loads(read("certificate.json"))
m = json.loads(read("manifest.json"))
binding = cert["binding"]

def check(label, observed, expected):
    if observed != expected:
        raise SystemExit(f"FAIL {label}: got {observed}; expected {expected}")
    print(f"PASS {label}: {observed}")

print(platform.system(), platform.machine(), "Python", platform.python_version())
check("inputs_hash", axc("file", read("cases.jsonl")), binding["inputs_hash"])
check("manifest embedded", canonical(m) == canonical(binding["manifest"]), True)
check("manifest_hash", axc("execution", canonical(m)), binding["manifest_hash"])
check("artifact_hash", axc("host-impl", read("artifact.txt")), m["artifact_hash"])
check("source_hash", axc("file", read("source.txt")), cert["source_files"][0]["hash"])
check("certificate_id", axc("cert",canonical({k:v for k,v in cert.items() if k!="id"})), cert["id"])
result = axc("file", read(sys.argv[2]))
check("results_hash", result, binding["results_hash"])
