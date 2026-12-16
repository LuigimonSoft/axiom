"""Verify registry archive bytes against the locked SHA-256 identities."""
import hashlib
import json
import shutil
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


def canonical(value):
    return json.dumps(value, ensure_ascii=False, sort_keys=True,
                      separators=(",", ":")).encode("utf-8")


def axc_hash(domain, data):
    prefix = b"axc/1\0" + domain.encode("ascii") + b"\0"
    return "axc1-sha256:" + hashlib.sha256(
        prefix + len(data).to_bytes(8, "big") + data
    ).hexdigest()


def verify_package(package, expected_id, trusted_executable):
    if package.is_symlink() or not package.is_dir():
        raise ValueError("unsafe package root")
    manifest_path = package / "package-manifest.json"
    if manifest_path.is_symlink() or not manifest_path.is_file():
        raise ValueError("unsafe package manifest")
    raw = manifest_path.read_bytes()
    def unique_object(pairs):
        result = {}
        for key, value in pairs:
            if key in result:
                raise ValueError("duplicate manifest key")
            result[key] = value
        return result
    manifest = json.loads(raw, object_pairs_hook=unique_object)
    if not isinstance(manifest, dict) or set(manifest) != {
        "schema", "certificate_id", "sources", "files"
    }:
        raise ValueError("invalid package manifest fields")
    if not isinstance(manifest["sources"], list) or not isinstance(manifest["files"], dict):
        raise ValueError("invalid package inventory")
    for name in manifest["sources"]:
        if (not isinstance(name, str) or not name or "\\" in name
                or ":" in name or any(ord(c) < 32 for c in name)
                or any(part in ("", ".", "..") for part in name.split("/"))):
            raise ValueError("unsafe source path")
    if canonical(manifest) != raw or axc_hash("file", raw) != expected_id:
        raise ValueError("package manifest identity mismatch")
    if manifest["schema"] != "axiom-evidence-package-preview-1":
        raise ValueError("unsupported package schema")
    sources = manifest["sources"]
    if len(sources) != len(set(sources)):
        raise ValueError("duplicate source path")
    required = {"bin/axiom", "evidence/certificate.json", "evidence/cases.jsonl",
                "evidence/results.jsonl", "evidence/cargo-report.json"}
    required.update("sources/" + name for name in sources)
    if set(manifest["files"]) != required:
        raise ValueError("package inventory mismatch")
    actual = set()
    for path in package.rglob("*"):
        if path.is_symlink():
            raise ValueError("package symlink")
        if path.is_file():
            actual.add(path.relative_to(package).as_posix())
        elif not path.is_dir():
            raise ValueError("unsupported package entry")
    if actual != required | {"package-manifest.json"}:
        raise ValueError("package file set mismatch")
    for name, digest in manifest["files"].items():
        path = package / name
        if not path.resolve().is_relative_to(package.resolve()):
            raise ValueError("unsafe package path")
        if axc_hash("file", path.read_bytes()) != digest:
            raise ValueError(f"package file hash mismatch: {name}")
    binary = package / "bin/axiom"
    evidence = package / "evidence"
    cert = json.loads((evidence / "certificate.json").read_bytes())
    if cert["id"] != manifest["certificate_id"]:
        raise ValueError("package certificate identity mismatch")
    unsigned = dict(cert)
    del unsigned["id"]
    if axc_hash("cert", canonical(unsigned)) != cert["id"]:
        raise ValueError("certificate identity mismatch")
    observed = cert["binding"]["manifest"]
    if axc_hash("host-impl", binary.read_bytes()) != observed["artifact_hash"]:
        raise ValueError("package executable mismatch")
    report = (evidence / "cargo-report.json").read_bytes()
    if axc_hash("file", report) != observed["cargo_report_hash"]:
        raise ValueError("package report mismatch")
    matches = [a for u in json.loads(report)["units"]
               if u["target"]["name"] == "axiom" and "bin" in u["target"]["kind"]
               for a in u["artifacts"]
               if a["path"] == observed["cargo_report_executable"]]
    if len(matches) != 1 or matches[0]["sha256"] != hashlib.sha256(binary.read_bytes()).hexdigest():
        raise ValueError("package report executable mismatch")
    subprocess.run([str(trusted_executable), "verify", str(package / "sources"),
                    str(evidence), str(binary), *sources], cwd=package, check=True)


def test_package(home, root, sources, bundle, executable, certificate_id):
    package = home / "evidence-package"
    package.mkdir()
    (package / "bin").mkdir()
    shutil.copy2(executable, package / "bin/axiom")
    shutil.copytree(bundle, package / "evidence")
    for name in sources:
        destination = package / "sources" / name
        destination.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(root / name, destination)
    files = {p.relative_to(package).as_posix(): axc_hash("file", p.read_bytes())
             for p in sorted(package.rglob("*")) if p.is_file()}
    manifest = canonical({"schema": "axiom-evidence-package-preview-1",
                          "certificate_id": certificate_id,
                          "sources": sorted(sources), "files": files})
    (package / "package-manifest.json").write_bytes(manifest)
    identity = axc_hash("file", manifest)
    with tempfile.TemporaryDirectory() as clean:
        relocated = Path(clean) / "package"
        shutil.copytree(package, relocated)
        shutil.rmtree(package)
        verify_package(relocated, identity, executable)
        print("PASS isolated package baseline accepted", flush=True)
        # Each mutation starts from a separate copy of the untouched baseline.
        # Exercise every inventoried file, not only the Cargo report.
        probes = []
        for name in sorted(files):
            probes.append(("missing", name, "package file set mismatch"))
            probes.append(("modified", name, f"package file hash mismatch: {name}"))
        probes.extend([
            ("extra", "unexpected.txt", "package file set mismatch"),
            ("extra", "evidence/undeclared.json", "package file set mismatch"),
            ("modified", "package-manifest.json", "package manifest identity mismatch"),
        ])
        for index, (operation, name, expected) in enumerate(probes):
            probe = Path(clean) / f"probe-{index}"
            shutil.copytree(relocated, probe)
            try:
                target = probe / name
                if operation == "missing":
                    target.unlink()
                elif operation == "extra":
                    target.write_bytes(b"undeclared")
                else:
                    target.write_bytes(target.read_bytes() + b" ")
                try:
                    verify_package(probe, identity, executable)
                except ValueError as error:
                    if str(error) != expected:
                        raise
                    print(f"PASS isolated package rejected {operation} {name}: {error}", flush=True)
                else:
                    raise RuntimeError(f"invalid package accepted: {operation} {name}")
            finally:
                shutil.rmtree(probe)
        verify_package(relocated, identity, executable)
        print(f"PASS untouched package accepted after {len(probes)} isolated probes", flush=True)
        # Structural attacks use a fresh copy and, where applicable, a new anchor.
        for index, (kind, expected) in enumerate([
            ("root-link", "unsafe package root"),
            ("manifest-link", "unsafe package manifest"),
            ("file-link", "package symlink"),
            ("duplicate-key", "duplicate manifest key"),
            ("absolute-source", "unsafe source path"),
            ("parent-source", "unsafe source path"),
            ("unknown-field", "invalid package manifest fields"),
            ("wrong-certificate", "package certificate identity mismatch"),
        ]):
            probe = Path(clean) / f"structural-{index}"
            shutil.copytree(relocated, probe)
            candidate = probe
            anchor = identity
            manifest_path = probe / "package-manifest.json"
            if kind == "root-link":
                candidate = Path(clean) / "root-link"
                candidate.symlink_to(probe, target_is_directory=True)
            elif kind == "manifest-link":
                manifest_path.unlink()
                manifest_path.symlink_to(relocated / "package-manifest.json")
            elif kind == "file-link":
                target = probe / "bin/axiom"
                target.unlink()
                target.symlink_to(relocated / "bin/axiom")
            else:
                value = json.loads(manifest_path.read_bytes())
                if kind == "duplicate-key":
                    raw = b'{"schema":null,' + manifest_path.read_bytes()[1:]
                else:
                    if kind == "absolute-source":
                        value["sources"].append("/outside")
                    elif kind == "parent-source":
                        value["sources"].append("../outside")
                    elif kind == "unknown-field":
                        value["unexpected"] = True
                    else:
                        value["certificate_id"] = "axc1-sha256:" + "0" * 64
                    raw = canonical(value)
                manifest_path.write_bytes(raw)
                anchor = axc_hash("file", raw)
            try:
                verify_package(candidate, anchor, executable)
            except ValueError as error:
                if str(error) != expected:
                    raise
                print(f"PASS structural package rejected {kind}: {error}", flush=True)
            else:
                raise RuntimeError(f"structural attack accepted: {kind}")
        verify_package(relocated, identity, executable)
        print("PASS untouched package accepted after 8 structural probes", flush=True)
        # Re-anchor fully consistent inventories, not just malformed manifests.
        for kind, expected in [
            ("foreign-certificate", "execution binding mismatch"),
            ("forged-arithmetic", "arithmetic replay mismatch"),
        ]:
            probe = Path(clean) / kind
            shutil.copytree(relocated, probe)
            evidence = probe / "evidence"
            cert_path = evidence / "certificate.json"
            cert = json.loads(cert_path.read_bytes())
            binding = cert["binding"]
            if kind == "foreign-certificate":
                # Produce a genuine certificate for a different input using the
                # trusted producer, then retain the original package's inputs.
                foreign_cases = Path(clean) / "foreign-cases.jsonl"
                foreign_cases.write_bytes(b'{"id":1,"op":"add","a":"2","b":"4"}\n')
                foreign_bundle = Path(clean) / "foreign-bundle"
                subprocess.run([str(executable), "certify", str(root),
                                str(foreign_cases), str(foreign_bundle), *sources],
                               check=True)
                foreign = json.loads((foreign_bundle / "certificate.json").read_bytes())
                binding["inputs_hash"] = foreign["binding"]["inputs_hash"]
                binding["results_hash"] = foreign["binding"]["results_hash"]
            else:
                forged = b'{"id":1,"ok":"6"}\n'
                (evidence / "results.jsonl").write_bytes(forged)
                binding["results_hash"] = axc_hash("file", forged)
            cert.pop("id")
            cert["id"] = axc_hash("cert", canonical(cert))
            cert_path.write_bytes(canonical(cert))
            value = json.loads((probe / "package-manifest.json").read_bytes())
            value["certificate_id"] = cert["id"]
            for name in value["files"]:
                value["files"][name] = axc_hash("file", (probe / name).read_bytes())
            raw = canonical(value)
            (probe / "package-manifest.json").write_bytes(raw)
            anchor = axc_hash("file", raw)
            try:
                verify_package(probe, anchor, executable)
            except subprocess.CalledProcessError as error:
                if error.returncode != 2:
                    raise
                # Confirm the precise native diagnostic, not merely a failure.
                result = subprocess.run(
                    [str(executable), "verify", str(probe / "sources"),
                     str(evidence), str(probe / "bin/axiom"), *sorted(sources)],
                    capture_output=True, text=True)
                if result.returncode != 2 or result.stderr.strip() != expected:
                    raise RuntimeError(f"unexpected rebound rejection: {result}")
                print(f"PASS rebound package rejected {kind}: {expected}", flush=True)
            else:
                raise RuntimeError(f"rebound attack accepted: {kind}")
            verify_package(relocated, identity, executable)
        print("PASS untouched package accepted after 2 rebound probes", flush=True)
    print(f"PASS clean evidence package {identity}: {len(files)} files", flush=True)


def bind_report(home, report, executable):
    root = Path.cwd()
    cases = home / "binding-cases.jsonl"
    cases.write_bytes(b'{"id":1,"op":"add","a":"2","b":"3"}\n')
    bundle = home / "binding-evidence"
    sources = ["Cargo.toml", "Cargo.lock", "build.rs", "src/main.rs",
               "src/lib.rs", "src/axs.rs", "src/axc1.rs", "src/evidence.rs",
               "src/wire.rs", "scripts/verify_dependency_archives.py"]
    subprocess.run([str(executable), "certify", str(root), str(cases),
                    str(bundle), *sources], check=True)
    cert_path = bundle / "certificate.json"
    cert = json.loads(cert_path.read_bytes())
    binding = cert["binding"]
    manifest = binding["manifest"]
    report_bytes = canonical(report)
    artifact = executable.read_bytes()
    artifact_sha = hashlib.sha256(artifact).hexdigest()
    relative = str(executable.relative_to((home / "target").resolve()))
    def verify_report(raw, binary):
        if axc_hash("file", raw) != manifest["cargo_report_hash"]:
            raise ValueError("cargo report hash mismatch")
        if axc_hash("host-impl", binary) != manifest["artifact_hash"]:
            raise ValueError("cargo report executable mismatch")
        observed = json.loads(raw)
        matches = [a for u in observed["units"]
                   if "bin" in u["target"]["kind"] and u["target"]["name"] == "axiom"
                   for a in u["artifacts"] if a["path"] == relative]
        if len(matches) != 1 or matches[0]["sha256"] != hashlib.sha256(binary).hexdigest():
            raise ValueError("cargo artifact record mismatch")
    manifest["cargo_report_hash"] = axc_hash("file", report_bytes)
    manifest["cargo_report_scope"] = "ci-observation-unattested"
    manifest["cargo_report_executable"] = relative
    binding["manifest_hash"] = axc_hash("execution", canonical(manifest))
    cert.pop("id")
    cert["id"] = axc_hash("cert", canonical(cert))
    cert_path.write_bytes(canonical(cert))
    (bundle / "cargo-report.json").write_bytes(report_bytes)
    subprocess.run([str(executable), "verify", str(root), str(bundle),
                    str(executable), *sources], check=True)
    verify_report(report_bytes, artifact)
    sidecar = bundle / "cargo-report.json"
    command = [str(executable), "verify", str(root), str(bundle),
               str(executable), *sources]

    def reject_native(expected):
        result = subprocess.run(command, capture_output=True, text=True)
        if result.returncode != 2 or result.stderr.strip() != expected:
            raise RuntimeError(f"unexpected native rejection: {result}")
        print(f"PASS native report rejected: {expected}", flush=True)

    original_cert = cert_path.read_bytes()
    try:
        sidecar.unlink()
        reject_native("missing or unreadable cargo report")
        sidecar.write_bytes(report_bytes + b" ")
        reject_native("cargo report hash mismatch")
        # Rebind a syntactically valid report with an incorrect executable digest.
        wrong = json.loads(report_bytes)
        for unit in wrong["units"]:
            for output in unit["artifacts"]:
                if output["path"] == relative:
                    output["sha256"] = "0" * 64
        wrong_bytes = canonical(wrong)
        sidecar.write_bytes(wrong_bytes)
        manifest["cargo_report_hash"] = axc_hash("file", wrong_bytes)
        binding["manifest_hash"] = axc_hash("execution", canonical(manifest))
        cert.pop("id")
        cert["id"] = axc_hash("cert", canonical(cert))
        cert_path.write_bytes(canonical(cert))
        reject_native("cargo artifact record mismatch")
        try:
            verify_report(wrong_bytes, artifact)
        except ValueError as error:
            if str(error) != "cargo artifact record mismatch":
                raise
            print(f"PASS independent report rejected: {error}", flush=True)
        else:
            raise RuntimeError("independent verifier accepted wrong executable record")
    finally:
        cert_path.write_bytes(original_cert)
        sidecar.write_bytes(report_bytes)
        cert = json.loads(original_cert)
        manifest = cert["binding"]["manifest"]
    subprocess.run(command, check=True)
    for raw, binary, expected in [
        (report_bytes + b" ", artifact, "cargo report hash mismatch"),
        (report_bytes, artifact + b" ", "cargo report executable mismatch"),
    ]:
        try:
            verify_report(raw, binary)
        except ValueError as error:
            if str(error) != expected:
                raise
            print(f"PASS binding tamper rejected: {error}", flush=True)
        else:
            raise RuntimeError("tampered binding accepted")
    print(f"PASS AXC1 report binding {cert['id']} executable sha256:{artifact_sha}", flush=True)
    test_package(home, root, sources, bundle, executable, cert["id"])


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
        executable = None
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
            if message.get("executable") and message["target"]["name"] == "axiom":
                executable = Path(message["executable"]).resolve()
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
        if executable is None:
            raise ValueError("missing AXIOM executable")
        bind_report(home, report, executable)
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
