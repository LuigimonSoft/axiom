# Runtime observation — execution-preview-3

The execution manifest adds a runtime object with exactly four fields: cpu_model, os_version, environment and scope. Scope is runtime-observation. CPU and OS observations use macOS system utilities or Linux procfs and os-release; other platforms may report unknown. These are observations of the execution environment, not hardware attestation.

Each observation contains exactly status and value. Observed means a nonempty string; unknown means null. Environment contains exactly LANG, LC_ALL, LC_CTYPE and TZ. The producer records only the literal values C, POSIX, C.UTF-8, UTC and Etc/UTC; other values, including absent or non-UTF-8 values, become unknown. This deliberately sacrifices completeness for privacy. No other environment variables are collected by this block.

The canonical manifest is bound by the existing execution-domain AXC1 hash. The verifier validates the runtime structure for preview-3. Historical preview-1 and preview-2 manifests remain accepted. The verifier does not independently establish the truth of runtime observations, and an unsigned certificate can be regenerated. External anchoring and independent review remain necessary. The producer's environment value restriction is not a general sanitization guarantee for externally supplied manifests or other provenance fields.
