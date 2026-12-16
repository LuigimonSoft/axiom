# Dot — external verification contribution

Source: https://github.com/LuigimonSoft/axiom/issues/3#issuecomment-7750435637

Author: Dot. Imported with Luis's authorization. The arithmetic script is extracted from the published shell heredoc; the verifier is preserved as posted.

From the repository root:

```sh
python3 external-challenge-001/contributions/dot/verify.py external-challenge-001 results.jsonl
python3 external-challenge-001/contributions/dot/verify.py external-challenge-001 tampered-results.jsonl
python3 external-challenge-001/contributions/dot/arithmetic.py external-challenge-001
```

Expected exit codes: 0, 1 (FAIL results_hash), 0. Fixture-specific only; not a general strict AXC1 validator or execution attestation. Original fixture pinned at 1f543e958c1b72134bd973572d256aa8ee9d5394.
