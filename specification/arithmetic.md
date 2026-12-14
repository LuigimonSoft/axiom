# Arithmetic subset — draft 0.1

I64 denotes signed integers from -2^63 to 2^63-1. ADD, SUB and MUL compute the exact mathematical result and return Overflow if outside I64. DIV returns DivisionByZero if the divisor is zero; otherwise it truncates toward zero and returns Overflow if the quotient is outside I64. No implicit conversions.

CLI: `axiom <add|sub|mul|div> <a> <b>`. Successful arithmetic returns JSON `{"ok":"16"}` with decimal strings to preserve I64 precision. Arithmetic errors return `{"error":"OVERFLOW"}` or `{"error":"DIVISION_BY_ZERO"}`. Both are normal Result outcomes (exit 0). Invalid invocation returns exit 2 and a diagnostic on stderr. This is a draft interoperability contract, not the complete AXIOM language specification.

## 0.2.1 candidate input contract

All entry points accept only ASCII decimal `0|-?[1-9][0-9]*` within I64. Validate operation first, then operand a, then b, then arithmetic. Grammar errors precede range errors within each operand. CLI input errors exit 2 with `bad_literal` or `out_of_range` on stderr. Wire hex uses lowercase ASCII digits only, even length; empty fields are valid encodings. Malformed transport terminates with nonzero exit. AXS unit names are limited to 128 ASCII bytes and reserved grammar words are rejected.
