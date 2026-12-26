# Runtime observation — execution-preview-3

The execution manifest adds a runtime object with exactly four fields: cpu_model, os_version, environment and scope. Scope is runtime-observation. CPU and OS observations use macOS system utilities or Linux procfs and os-release; other platforms may report unknown. These are observations of the execution environment, not hardware attestation.

Each observation contains exactly status and value. Observed means a nonempty string; unknown means null. Environment contains exactly LANG, LC_ALL, LC_CTYPE and TZ. The producer records only the literal values C, POSIX, C.UTF-8, UTC and Etc/UTC; other values, including absent or non-UTF-8 values, become unknown. This deliberately sacrifices completeness for privacy. No other environment variables are collected by this block.

The canonical manifest is bound by the existing execution-domain AXC1 hash. The verifier validates the runtime structure and enforces the same environment value allowlist for preview-3 and preview-4. Previously accepted externally supplied observations outside that allowlist are now rejected; producer-generated observations conform to this policy. Historical preview-1 and preview-2 manifests remain accepted. The verifier does not independently establish the truth of runtime observations, and an unsigned certificate can be regenerated. External anchoring and independent review remain necessary. The environment value restriction is not a general sanitization guarantee for externally supplied manifests or other provenance fields.


## Operator declarations — execution-preview-4

`axiom certify ROOT CASES NEW_OUTPUT_DIR --declare FILE SOURCE [SOURCE ...]`
accepts an explicit AXC1 rev 1.2 JSON object, with exactly four string fields:

- `processor`: operator-supplied CPU description.
- `os`: operator-supplied operating system and version.
- `environment_type`: physical, virtual-machine, container, ci, or unknown.
- `specification`: operator-supplied contract identity (prefer the pinned revision
  and digest of the specification in use).

All four may be explicitly unknown; the old CLI invocation without --declare
records unknown for all four. Nonempty processor, os and specification strings
are limited to 256 UTF-8 bytes and exclude control characters. These values
are declarations, not measurements. Only public, non-sensitive information
should be supplied. No automatic inference of physical execution is made.

Preview-4 validates these fields and the preview-3 runtime structure. Preview-1
through preview-3 remain readable for historical evidence. The build object
also records package_version from Cargo. `axiom --version` reports the package
version; a candidate version does not authorize a release.

The certificate binds the declaration bytes after AXC1 canonicalization. It
does not establish the truth of the declarations or of the specification
identity; comparison with independently pinned expectations remains external.
Approval remains null and execution_attested remains false.


## Build input state

The build object records git_dirty as true when any byte in the fixed
build-input inventory differs from the corresponding HEAD blob, false when
all comparisons succeed and match, and null if no difference is established
but comparisons are incomplete. git_dirty_scope is fixed-build-input-inventory.
This is intentionally narrower than whole-checkout status: ignored/untracked
files outside the inventory, unrelated tracked files and Git index state are
not covered. The runtime observed.dirty remains a separate observation of
the checkout at certification time. Neither field is attestation.

The comparisons are performed only by the build script, not during arithmetic
execution. CI exercises fresh, cached, changed-input, restored-input, detached
HEAD, packed-ref and linked-worktree builds.
