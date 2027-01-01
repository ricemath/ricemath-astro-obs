I will resolve the retained language coverage conflict while preserving both sides' intent.
I will reproduce the COBOL generator mismatch and regenerate outputs through the existing generator.
I will check the C number forms and run focused generator, Rust, and lint checks without the whole gate.
The factory will run the full gate after this session, as required by the session limits.
Resolved the coverage table conflict by retaining the C form exceptions and incoming MATLAB settings mappings, removing only identical rows. Reproducing the COBOL generator check before regeneration.
Regeneration exposed the root cause: the COBOL parser accepts ratio and i64 exports as zero-input floating calls, producing invalid dispatchers and redundant coverage exceptions. Added a parser regression test; mw-test automatic selection mixed Python paths into Cargo, so focused calls now use --full to retain only the explicitly named tests.
The new regression test failed on ratio/i64 exports before the parser fix. The parser now skips only those suffixed forms whose plain declaration exists; plain names ending in ratio stay supported. Regenerating dispatchers and running COBOL conformance, coverage, and language parity tests.
Extended the parser fix to recognize plain settings functions declared in the settings header; generated dispatchers now contain the original 83 floating functions. Checking all header-consuming generators and required lint commands next.
