"""Verify registry archive bytes against the locked SHA-256 identities."""
import hashlib
import json
import tarfile
from pathlib import PurePosixPath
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


def verify_tree(archive, root):
    expected = set()
    with tarfile.open(archive, "r:gz") as tar:
        for member in tar:
            parts = PurePosixPath(member.name).parts
            if not parts or parts[0] != root.name or ".." in parts:
                raise ValueError(f"unexpected archive path: {member.name}")
            if member.isdir():
                continue
            if not member.isfile():
                raise ValueError(f"unsupported archive member: {member.name}")
            relative = Path(*parts[1:])
            if relative in expected:
                raise ValueError(f"duplicate archive member: {member.name}")
            expected.add(relative)
            path = root / relative
            if not path.is_file() or path.is_symlink() or not path.resolve().is_relative_to(root.resolve()):
                raise ValueError(f"missing or unsafe extracted file: {path}")
            if path.read_bytes() != tar.extractfile(member).read():
                raise ValueError(f"extracted bytes mismatch: {path}")
    actual = set()
    for path in root.rglob("*"):
        if path.is_symlink():
            raise ValueError(f"unexpected symlink: {path}")
        if path.is_file():
            actual.add(path.relative_to(root))
    # Cargo creates this extraction marker; it is not package source.
    if actual - expected - {Path(".cargo-ok")}:
        raise ValueError(f"unexpected extracted files: {actual - expected}")
    return len(expected)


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
            roots = list(home.glob(f'registry/src/*/{package["name"]}-{package["version"]}'))
            if len(roots) != 1:
                raise ValueError(f"expected one extracted tree for {name}: {roots}")
            count = verify_tree(paths[0], roots[0])
            print(f"PASS extracted {name}: {count} files", flush=True)
            checked.append((paths[0], expected, roots[0]))
        if not checked:
            raise ValueError("no registry archives checked")
        # Compile offline using the same isolated cache, with a fresh target.
        result = subprocess.run(
            ["cargo", "+1.85.1", "build", "--locked", "--offline",
             "--target-dir", str(home / "target"), "--message-format=json"],
            env=env, check=True, stdout=subprocess.PIPE, text=True,
        )
        metadata = json.loads(subprocess.check_output(
            ["cargo", "+1.85.1", "metadata", "--locked", "--offline", "--format-version=1"],
            env=env, text=True,
        ))
        nodes = {node["id"]: node for node in metadata["resolve"]["nodes"]}
        host = subprocess.check_output(
            ["rustc", "+1.85.1", "-vV"], env=env, text=True
        ).split("host: ", 1)[1].splitlines()[0]
        units = []
        scripts = []
        target_dir = (home / "target").resolve()
        roots = {root.resolve(): archive for archive, _, root in checked}
        used = set()
        for line in result.stdout.splitlines():
            message = json.loads(line)
            if message.get("reason") == "build-script-executed":
                scripts.append(message)
            if message.get("reason") != "compiler-artifact":
                continue
            if message["fresh"]:
                raise ValueError("unexpected fresh artifact in isolated build")
            package_id = message["package_id"]
            artifacts = []
            for filename in message["filenames"]:
                artifact = Path(filename).resolve()
                if not artifact.is_relative_to(target_dir) or not artifact.is_file():
                    raise ValueError(f"unexpected artifact: {artifact}")
                artifacts.append({
                    "path": str(artifact.relative_to(target_dir)),
                    "sha256": hashlib.sha256(artifact.read_bytes()).hexdigest(),
                })
            units.append({
                "package_id": package_id,
                "target": message["target"],
                "features": sorted(message["features"]),
                "profile": message["profile"],
                "fresh": message["fresh"],
                "resolved_dependencies": nodes[package_id]["deps"],
                "artifacts": artifacts,
            })
            manifest = Path(message["manifest_path"]).resolve()
            if manifest == Path("Cargo.toml").resolve():
                continue
            root = manifest.parent
            if root not in roots:
                raise ValueError(f"unverified compiler artifact manifest: {manifest}")
            source = Path(message["target"]["src_path"]).resolve()
            if not source.is_relative_to(root) or not source.is_file():
                raise ValueError(f"unexpected compiler target source: {source}")
            used.add(root)
            print(f"PASS compiler target {root.name}: {source.relative_to(root)}", flush=True)
        report = {
            "schema": "cargo-observed-units-preview-1",
            "host": host,
            "requested_profile": "dev",
            "requested_target": "default-host",
            "lock_sha256": hashlib.sha256(Path("Cargo.lock").read_bytes()).hexdigest(),
            "units": units,
            "build_scripts": scripts,
        }
        print("CARGO_UNIT_REPORT " + json.dumps(report, sort_keys=True), flush=True)
        if not units or not scripts:
            raise ValueError("missing compilation or build script observations")
        if not used:
            raise ValueError("no registry compiler artifacts observed")
        for root, archive in roots.items():
            verify_tree(archive, root)
        print(f"Verified extracted trees before and after build; {len(used)} registry packages observed")
        original, expected, root = checked[0]
        source = next(p for p in root.rglob("*.rs") if p.is_file())
        saved = source.read_bytes()
        try:
            source.write_bytes(saved + b"\n// tamper probe\n")
            try:
                verify_tree(original, root)
            except ValueError as error:
                print(f"PASS extracted tamper rejected: {error}", flush=True)
            else:
                raise RuntimeError("tampered extracted source accepted")
        finally:
            source.write_bytes(saved)
        verify_tree(original, root)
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
