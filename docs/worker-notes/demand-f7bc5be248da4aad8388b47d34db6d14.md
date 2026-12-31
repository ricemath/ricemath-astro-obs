Starting the worked examples page task.
I read PLAN.md and tests/doc_examples.rs; examples should cover distinct function groups and match repository conventions.
I will inspect the docs page checker and relevant existing Rust/Python examples, then write the page, link, and focused checks.
The initial Rust output check exposed incorrect ST flux and SNR values; the page now uses computed results.
Python execution needed the local C library, which I built from the workspace; all three Python outputs matched.
I am running final focused formatting, lint, and page checks, then I will inspect the diff and record completion.
The Python example harness now uses pytester to run the extracted blocks without a lint exception; focused Python test and Ruff checks pass.
I will rerun Rust and page checks, review all changed files, and leave the final note before stopping.
Final focused Rust, Python, Ruff, page, parts, and bibliography checks pass; the full gate was not run per the task time budget.
