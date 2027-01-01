# Experimental AXS to AXIR P0 lowering

This is a bounded bridge for the existing AXS preview, not a general compiler.
It targets the existing AXIR P0.2 contract. The existing Rust library method
is also exposed by the experimental CLI command `axiom lower FILE`:

```rust
Graph::lower_axir_p0(&self) -> Result<Vec<u8>, &'static str>
```

Given a graph from `axiom::axs::parse`, this method returns AXC/1 canonical
UTF-8 Unit bytes without a trailing newline. The existing AXC/1 encoder's
error is propagated unchanged. The graph is not mutated. Parsing, printing,
running, structural and normalized identities, and AXS canonical output
retain their existing definitions. No AXIR private API is exposed.

## Mapping

- Schema `axir-p0-v1`, contract `p0.2`, original AXS unit name.
- Two ordered inputs of type `I64`, even if one is unused; empty effects.
- One instruction, ID `result`, original `checked.add`, `checked.sub`,
  `checked.mul`, or `checked.div`, result type `I64`.
- Each original operand is independently mapped to an input reference:
  `a` to index 0, `b` to index 1. Order and repeated references are preserved.
- Return the instruction by node reference; return type
  `Result<I64,ArithmeticError>`.

No normalization, renaming, folding, or reordering occurs. A unit named
`result` is legal. Only already parsed AXS graphs are accepted; the existing
AXS identifier and grammar restrictions apply. The AXIR Unit identity is
separate from both AXS identities.

For example, lowering
`unit bridge input a:I64 b:I64 output Result<I64,ArithmeticError> effects {} return checked.add a b end`
produces these exact bytes (excluding the Markdown fence and its newline):

```json
{"contract":"p0.2","effects":[],"inputs":["I64","I64"],"instructions":[{"args":[{"input":0},{"input":1}],"id":"result","op":"checked.add","type":"I64"}],"return":{"node":"result"},"return_type":"Result<I64,ArithmeticError>","schema":"axir-p0-v1","unit":"bridge"}
```

Applications may write the returned bytes to a regular file for the existing
`axiom axir validate BASE` and `axiom axir evaluate BASE INPUT` commands.
Evaluation input is the existing two-element array of signed decimal strings,
for example `["-7","3"]`. Checked I64 arithmetic, division truncation toward
zero, overflow, division by zero and diagnostic ordering are unchanged.

## Experimental CLI export

`axiom lower FILE` exposes the same library method. FILE is exactly one
literal native positional path (even "-" or a flag-looking name) to a
trusted local regular UTF-8 AXS file. This is a caller precondition, not
enforced file-type validation. There are no flags, stdin aliases or output
path arguments; reading follows the existing AXS read-to-string semantics.

Export completes parsing and lowering before writing any stdout. Success
writes and flushes the canonical Unit bytes without a trailing newline,
exits 0 and emits no stderr. It does not run arithmetic or validate the Unit.
Arity, read, parse and lowering failures exit 2 with zero stdout and the
following exact stderr lines (each followed by one LF):

| Failure | stderr |
| --- | --- |
| Wrong arity | `Usage: axiom lower FILE` |
| Read failure, including invalid UTF-8 | `axiom lower: input read failed` |
| Parse failure | `AXS_SYNTAX`, `AXS_UNKNOWN_OPERATION` or `AXS_UNKNOWN_INPUT` as returned by the parser |
| Lowering failure | `axiom lower: lowering failed` |

Write or flush failure exits 2 and emits `axiom lower: output write failed`
plus LF where stderr is writable. Stdout may contain partial or complete
bytes; output is not transactional. Check exit status before consuming
the export. Shell redirection may create or truncate a file independently.
No new security or resource guarantees are made. Existing CLI commands
and their exit/output conventions are unchanged.

## Public acceptance roster

The new integration tests preserve all existing AXS tests. S01–S16 cover
four operations crossed with the four ordered operand pairs aa, ab, ba, bb.
C01–C04 cover whitespace, rename, unit named result, and 128-byte name.
C05–C11 reject a 129-byte name, reserved unit/I64, invalid initial digit,
unknown operation, unknown second operand, and missing end, respectively.
E01–E36 cover the signed ordinary values and checked arithmetic boundaries
with 25 expected successes, seven overflow and four division-by-zero errors.

Canonical Unit bytes, pinned structural identity and complete CLI stdout,
exit status and empty stderr are checked against literal public expectations.
The arithmetic result of AXS run is a secondary cross-check, not an independent
oracle. Each supported CI profile has 20 validate and 36 evaluate calls;
seven parser negatives do not invoke the CLI. Across six existing profiles,
336 process calls are planned. These are expectations, not execution evidence.

The additional CLI-only roster L01-L15 has five composed
lower/validate/evaluate scenarios, one whitespace export, seven
pre-output failures and two legacy run controls. It plans 25 process
calls per profile (150 across six profiles), separate from the 63-case
library roster. Encoder and output-write/flush failure branches are
reviewed statically, not dynamically covered by these cases.

The bridge does not claim general AXIR compilation, symbolic equivalence,
incremental/session behavior, ledger conformance, private fixture coverage,
performance improvement or release clearance.
