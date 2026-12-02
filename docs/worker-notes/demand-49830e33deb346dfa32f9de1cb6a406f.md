Implement the assigned C99 smoke test for the existing 39-function C API in both precisions.
Read the repository plan, provenance rules, header, Rust boundary, and gate before writing checks.
Add the smoke gate step, verify strict C lint and sanitizers, and try an altered header outside the checkout.
Record the check count and validation evidence here because the launcher manages commits.
Added the smoke checks and the dedicated C99 gate step; existing C lint remains unchanged. Next: compile and run focused checks.
