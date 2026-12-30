# AXIOM

[English](README.md) | [Español](README.es.md)

**Designed by Intelligence. Verified by Evidence. Executed by Silicon.**

AXIOM is an experimental AI-native programming language project designed for multi-agent development, verifiable safety, deterministic debugging and native execution. Its long-term engineering challenge is implementing ML-KEM-768 in AXIOM itself.

## Current status: 0.2.1 remediation candidate (not released)

This Rust crate (using the pinned SHA-256 dependency sha2 and its transitive dependencies) implements checked signed 64-bit arithmetic and a JSON command-line interface. It is not yet an AXIOM compiler, VM, sandbox or cryptographic implementation. No formal proof or Apple M4 benchmark is claimed. CI and physical M4 evidence refer to their exact tested commits; this remediation candidate requires new validation.

## Getting started (Apple Silicon)

Install Apple's command-line tools (`xcode-select --install`, if missing) and stable Rust from https://rustup.rs/. Rust 1.70 or newer is required. From the repository root:

```sh
rustc -vV
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked
file target/release/axiom
./target/release/axiom add 12 4
./target/release/axiom div 12 0
```

Expected host: `aarch64-apple-darwin`. Expected binary: ARM64 Mach-O. Expected JSON: `{"ok":"16"}` and `{"error":"DIVISION_BY_ZERO"}`. Integer results are decimal strings to preserve full I64 precision.

## Repository layout

- `src/lib.rs`: arithmetic semantics.
- `src/main.rs`: CLI adapter.
- `tests/`: boundary, deterministic differential and CLI tests.
- [Arithmetic specification](specification/arithmetic.md): draft shared contract.

The differential test is designed to compare 40,324 operations against an i128 reference, using seed 42 and boundary-biased inputs. It is not an independently authored Tesela implementation or a proof.

## Roadmap

1. Freeze core semantics and compare independently with Tesela.
2. Implement AXS, typed AXIR and deterministic VM.
3. Generate native ARM64 executables and bind evidence to artifacts.
4. Add agent debugging isolation and release authorization.
5. Add fixed arrays, secret types and verified cryptographic operations; pursue ML-KEM-768 with official vectors and external audit.

Apple Silicon is the first target. The founder retains release authority. Experimental cryptography must not be used in production. License selection is pending founder approval.

## 0.2.0 preview
[AXS preview specification](specification/axs-preview.md). Run `cargo fmt`, `cargo test --locked`, `cargo build --release --locked`. Then `./target/release/axiom run examples/add.axm --a 12 --b 4` and `./target/release/axiom graph examples/add.axm`.

Cross-check (Python 3 transport only): `python3 interoperability/compare.py independent/tesela/results/cases.jsonl independent/tesela/results/spec.jsonl`. Consult the SHA-specific CI and independent audit records before acceptance. No full compiler yet.

## Experimental AXIR (Gate I)

Uncertified experimental interface; not a release or a replacement for AXS.

```sh
axiom axir --help
axiom axir validate BASE
axiom axir evaluate BASE INPUT
axiom axir patch BASE PATCH
```

Patch returns a structural candidate only, without applying changes or proving equivalence. See [AXIR P0.2](specification/axir-p0.md) for limits, compatibility and rollback.
