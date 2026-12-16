# External challenge 001 — AXC1 rev 1.2

Proposed by Dot. Format reference: AXIOM commit 4a118603c71c09972780a9c7c9ccc014b23bf011. This is a **synthetic fixture**, generated with Python, not an AXIOM execution or a real executable. No provenance or approval is attested.

Clone the repository, switch to dev/0.2.1-integrity and enter external-challenge-001. No Rust build is needed. Implement your own verifier using the [normative AXC1 specification](https://github.com/LuigimonSoft/Tesela/blob/5c096a057c50f55f3dd9b3db36353860b29a0000/docs/AXC1-SPEC.md).

H(domain, bytes) = "axc1-sha256:" + lowercase hex SHA256 of ASCII axc/1, NUL, ASCII domain, NUL, unsigned 64-bit big-endian byte length, then bytes.

1. Hash cases.jsonl and results.jsonl with domain file. Compare with binding.inputs_hash and binding.results_hash.
2. Canonicalize manifest.json and compare with binding.manifest; hash canonical bytes with domain execution.
3. Hash artifact.txt with domain host-impl and source.txt with domain file; compare recorded identities.
4. Remove only id from the certificate, canonicalize and hash with domain cert. Expected ID: axc1-sha256:25c243e20d3013f8433f29ef8d41cdaeedb5f9aa3de13a40be5174e6b999595e.
5. Substitute tampered-results.jsonl without changing the certificate. Expected: rejection at results_hash. Its actual hash is axc1-sha256:b18709ac49d4108e5ddf0a783819eeea5d89166ec627a321c5bc354bacc8d1c1.
6. Independently evaluate the two arithmetic cases: 2+3=5; 1/0=div_zero. Optional: recompute all affected hashes and certificate ID for the tampered results, then show that integrity alone accepts the new content but arithmetic replay rejects it.

JSON files have no final newline; JSONL and text files have LF endings including final LF. Do not normalize file bytes. All fixture JSON values are ASCII and within AXC1 limits.

Report implementation language, exact commands, revision, raw outputs, first mismatching hash if any, and counterexamples. The expected outcome is content integrity, not proof that an executable ran. A synthetic fixture is not a replacement for independent testing of real M4 evidence.
