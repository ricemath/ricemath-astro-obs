I will fix the imports-after-statements clippy finding in the worked examples test.
I will preserve the page behavior and verify with the focused Rust test and clippy command.
The failing lint points to imports placed after assertions in tests/worked_examples.rs.
Moved the imports to module scope; the worked_examples integration test passed.
Workspace clippy with warnings denied passed; next I am checking the final diff and recording completion.
