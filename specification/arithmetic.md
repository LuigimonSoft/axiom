# Arithmetic subset — draft 0.1

I64 denotes signed integers from -2^63 to 2^63-1. ADD, SUB and MUL compute the exact mathematical result and return Overflow if outside I64. DIV returns DivisionByZero if the divisor is zero; otherwise it truncates toward zero and returns Overflow if the quotient is outside I64. No implicit conversions.

CLI: `axiom <add|sub|mul|div> <a> <b>`. Successful arithmetic returns JSON `{"ok":"16"}` with decimal strings to preserve I64 precision. Arithmetic errors return `{"error":"OVERFLOW"}` or `{"error":"DIVISION_BY_ZERO"}`. Both are normal Result outcomes (exit 0). Invalid invocation returns exit 2 and a diagnostic on stderr. This is a draft interoperability contract, not the complete AXIOM language specification.
