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

## Reproducible agent workflow (experimental)

Reference source: `02e8f553562c9a7b70614d755fb8cf8024dbac61`. Prepare a fresh separate checkout of that commit with a fresh build directory, without resetting or cleaning existing work. The HEAD containing this guide may be later; any later revalidation requires its own SHA and evidence. From the reference checkout root, verify SHA and clean status before successfully building there; do not use a stale binary. Record actual toolchain and build; clean status does not establish artifact provenance. The following outcomes are expectations, not observations or certification. Use a fresh POSIX-compatible shell and trusted local temporary directory; keep the files and do not reuse paths or overwrite evidence. Stop on any setup, launch, redirection, write or capture failure or missing stream; do not interpret shell failures as AXIOM statuses. Saved statuses are candidate AXIOM statuses: also inspect streams and discard the capture if there is evidence of shell or write failure.

```sh
reference=02e8f553562c9a7b70614d755fb8cf8024dbac61
actual=$(git rev-parse HEAD) || exit 1
[ "$actual" = "$reference" ] || exit 1
dirty=$(git status --porcelain) || exit 1
[ -z "$dirty" ] || exit 1
rustc -vV || exit 1
cargo -V || exit 1
cargo build --release --locked || exit 1
work=$(mktemp -d) || exit 1
printf '%s\n' "$work" || exit 1
capture() {
    name=$1
    shift
    [ -x "$1" ] || exit 1
    (
        exec 3>"$work/$name.stdout" 4>"$work/$name.stderr" || exit 1
        if "$@" >&3 2>&4; then
            status=0
        else
            status=$?
        fi
        case "$status" in
            0|1|2) ;;
            *) exit 1 ;;
        esac
        [ -f "$work/$name.stdout" ] && [ -f "$work/$name.stderr" ] || exit 1
        printf '%s\n' "$status" >"$work/$name.status" || exit 1
    ) || exit 1
}
capture run ./target/release/axiom run examples/add.axm --a 12 --b 4
capture graph ./target/release/axiom graph examples/add.axm
capture print ./target/release/axiom print examples/add.axm
```

Expected: all three exit 0 with empty stderr. Run emits `{"ok":"16"}` plus LF; graph emits the canonical envelope plus LF; print emits deterministic source ending in LF. The structural projection preserves name and operand order; the normalized projection omits the name and sorts references only for add/mul. Hash projections exclude the final LF. Neither AXS identity is the separate AXIR identity or a general equivalence test. See [AXS identity](specification/axs-identity.md).

The following BASE is a separate copied public example named bridge, not the addition unit above or CLI-generated lowering. For programmatic export, see the library-only [Graph::lower_axir_p0](specification/axs-axir-lowering.md). The regular local files below contain exact bytes without LF.

```sh
printf '%s' '{"contract":"p0.2","effects":[],"inputs":["I64","I64"],"instructions":[{"args":[{"input":0},{"input":1}],"id":"result","op":"checked.add","type":"I64"}],"return":{"node":"result"},"return_type":"Result<I64,ArithmeticError>","schema":"axir-p0-v1","unit":"bridge"}' >"$work/base.json" || exit 1
printf '%s' '["-7","3"]' >"$work/input.json" || exit 1
printf '%s' '["9223372036854775807","1"]' >"$work/overflow.json" || exit 1
capture validate ./target/release/axiom axir validate "$work/base.json"
```

Before launching either evaluation, inspect the saved validate files: status 0, envelope with `"valid":true` and `base_identity`, and empty stderr. Stop if any file is missing or differs. Only then continue:

```sh
capture evaluate ./target/release/axiom axir evaluate "$work/base.json" "$work/input.json"
capture overflow ./target/release/axiom axir evaluate "$work/base.json" "$work/overflow.json"
```

Expected: validate exits 0 with `"valid":true` and a `base_identity` field; evaluate exits 0 with `{"ok":"-4"}`; overflow exits 2 with rule `EVAL.OVERFLOW`, rank `[0,9,0,1]` and no success value. All three normal responses have no trailing LF and empty stderr. Legacy arithmetic error envelopes can exit 0; not all legacy errors do. AXIR program errors exit 2. AXIR usage/read/output transport failures exit 1: usage reports stderr, read failure emits emergency INTERNAL.FAILURE stdout plus stderr, and output failure may leave incomplete stdout. Inherited request/patch INTERNAL.FAILURE can exit 2. Inspect both status and envelope; see [AXIR P0.2](specification/axir-p0.md).

Before adopting any patch candidate, independently review and validate it; successful validation or identity alone does not establish equivalence. Do not automatically apply or commit it. For agent handoff, retain the exact source SHA, toolchain, command, input bytes, observed status and raw stdout/stderr, proposed change and independent review. Exclude credentials and private fixtures. This workflow adds no resource guarantee, certification, benchmark or measured token/time savings.

### Optional local finite AXIR review (experimental pilot)

For an already built, trusted AXIOM executable, the optional Python 3 standard-library
helper collects evidence for a **user-supplied** AXIR patch and a finite ordered list
of explicit inputs. It does not generate, apply, edit, commit or approve changes.
Use existing Linux/macOS resources only, with trusted stable absolute local paths:
an executable, base, patch, existing output parent and 1–64 input files. The
parent must be separate from the work being reviewed; keep the evidence for human
review. The positional form (replace every placeholder with an absolute path) is:

```text
python3 scripts/axir_review.py ABS_EXE ABS_BASE ABS_PATCH ABS_OUTPUT_PARENT ABS_INPUT [ABS_INPUT ...]
```

The helper snapshots supplied bytes into a fresh private directory, validates the
base, requests a structural candidate from the existing AXIR CLI, validates that
candidate, then observes base/candidate evaluation in order for every supplied
input. It retains separate raw stdout/stderr and metadata for each attempted
call, plus a human-readable report. The first fatal condition stops later calls;
a checked arithmetic program error can be a completed observation. Exit 0 means
all finite pairs were observed (with or without observed differences), not that
the patch is correct; exit 1 means incomplete. A partial prefix is never a
complete no-change result. No global equivalence, repair proof, security,
sandbox, performance or public API guarantee is made.

The pilot admits a narrower printable-ASCII JSON subset than the product; local
subset rejection is incomplete, not a product diagnostic. Operational bounds:
30 seconds per child, 600 seconds for the child-stage window, 4 MiB stdout and
64 KiB stderr per call, 64 MiB aggregate capture, 1 MiB serialized candidate;
source caps 128 MiB executable, 2 MiB base, 256 KiB patch and 64 KiB per input.
Local filesystem/OS stalls are not hard bounded. The tool trusts the supplied
executable, environment and directory hierarchy; it is not an adversarial
isolation or network sandbox. Nothing is applied to the originals, and the
tool does not clean up evidence automatically.

The public expected-only R01–R13 M1 pilot is separate from ordinary product tests;
it requires the independently pinned 33 fixtures, an explicit executable and a
trusted absolute test parent. Planned per profile: 57 AXIR calls, 52 accepted
responses, 10 completed pairs, 6 observed differences and 13 workflow
classifications. The optional fault/seam roster is outside this pilot; no
measurement or test result is claimed from the preparation alone.
