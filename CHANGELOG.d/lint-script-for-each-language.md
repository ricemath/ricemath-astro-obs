# Lint script for each language

- tools/lint.sh lints the languages other than Rust and Python; with no argument it takes only the languages that the branch changed. The gate runs it with `--all`.
- Lint script regression tests detect the unpacked crate by its absent language folder, so the selected tools/ files in the package do not trigger repository-only checks.
