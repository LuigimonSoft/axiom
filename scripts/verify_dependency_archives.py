"""Verify registry archive bytes against the locked SHA-256 identities."""
import hashlib
import os
from pathlib import Path
import subprocess
import tempfile
import tomllib


def verify(path, expected):
    observed = hashlib.sha256(path.read_bytes()).hexdigest()
    if observed != expected:
        raise ValueError(f"{path.name}: expected {expected}, observed {observed}")
    return observed


def main():
    # Isolate the download cache from any previous build or user cache.
    with tempfile.TemporaryDirectory() as tmp:
        home = Path(tmp)
        env = dict(os.environ, CARGO_HOME=str(home))
        subprocess.run(
            ["cargo", "+1.85.1", "fetch", "--locked"], env=env, check=True
        )
        packages = tomllib.loads(Path("Cargo.lock").read_text())["package"]
        checked = []
        for package in packages:
            if package["name"] == "axiom" and "source" not in package:
                continue
            if package.get("source") != "registry+https://github.com/rust-lang/crates.io-index":
                raise ValueError(f"unsupported source: {package}")
            name = f'{package["name"]}-{package["version"]}.crate'
            paths = list(home.glob(f"registry/cache/*/{name}"))
            if len(paths) != 1:
                raise ValueError(f"expected one archive for {name}: {paths}")
            expected = package["checksum"]
            observed = verify(paths[0], expected)
            print(f"PASS {name} sha256:{observed}", flush=True)
            checked.append((paths[0], expected))
        if not checked:
            raise ValueError("no registry archives checked")
        original, expected = checked[0]
        altered = home / "tampered.crate"
        data = bytearray(original.read_bytes())
        data[len(data) // 2] ^= 1
        altered.write_bytes(data)
        try:
            verify(altered, expected)
        except ValueError as error:
            print(f"PASS tamper rejected: {error}", flush=True)
        else:
            raise RuntimeError("tampered archive accepted")
        print(f"Verified {len(checked)} locked registry archives", flush=True)


if __name__ == "__main__":
    main()
