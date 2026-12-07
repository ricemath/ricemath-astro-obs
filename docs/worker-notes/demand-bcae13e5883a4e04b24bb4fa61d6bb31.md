# Worker notes: ASTROOBS-SVERIF-FIX-R3-4-DOC-SEMANTIC-AUDIT
Plan: compare each public fn doc (units, ranges, endpoints, validation order, NoValue, accuracy) in src/ against spec/*.yaml.
Record each gap by item with spec line in docs/sverif/report.md; add doc checks in tests/doc_examples.rs if useful.
Packet scope lists no src/ path, so src/ doc comments stay unchanged; gaps are reported instead.
Keep tools/lint/check_fn_docs.py and tools/gate.sh green.
- extracted summary/Errors/Usage of 53 fns; comparing to spec range_note lines
- order in code = argument order for all multi-arg fns; writing tests + report gaps now
- report updated with G1-G4; running gate
- gate: fixed rustfmt and clippy needless_pass_by_value in new helper; rerunning
