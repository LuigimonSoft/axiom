# Lineage identity — proposed contract

Status: candidate specification for review; not implemented and not a release gate result.

A lineage identifier names a persistent logical unit, not its content, executable, author or proof. Allocate explicitly at creation, using an opaque UUIDv4 supplied by the project tooling. Canonical spelling: lowercase hexadecimal UUID with hyphens, version 4 and RFC variant. Reject malformed identifiers and duplicate allocations within a project registry. No implicit allocation during parsing, printing, hashing or verification.

Preserve the identifier across edits, renames and verified transformations of the same logical unit. Copies intended as new units receive new identifiers; historical snapshots retain the original. Splits and merges require explicit identity decisions and parent references; never infer continuity from equal content. Registry conflicts require explicit resolution, not silent reassignment.

Lineage metadata is separate from the AXS preview-3 projection and does not change its structural or normalized hash. A future revision record binds lineage_id, structural_hash, normalized_hash and parent revision identities using a separately specified canonical domain. Artifact identity remains independent. Equal lineage does not imply equal semantics; equal semantic hashes do not imply equal lineage. Evidence must bind the actual revision and relevant semantic identities, not lineage alone. No authorization or authenticity follows from UUID allocation.

Acceptance tests before implementation approval: edit preserves lineage but changes structural hash when content changes; rename preserves lineage; copy has distinct lineage even when hashes match; malformed and duplicate IDs rejected; serialization deterministic; historical preview-3 vectors unchanged; conflicting concurrent allocation rejected. Registry persistence, revision schema and transaction semantics require review before implementation.
