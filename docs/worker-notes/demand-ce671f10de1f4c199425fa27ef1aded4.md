I will compare the existing lint standard with the requested v1 rules and preserve the current API and numerical behavior.
I will fix only verified gaps, keep the exception baseline accurate, and leave fixtures and Cargo.lock unchanged.
I will run focused checker tests and the declared tools/gate.sh gate, recording results here.
The requested standard is already present; the checker and its mutation self-test pass with three Python baseline pairs and zero source suppression markers. The full gate is running to verify all acceptance criteria before deciding whether any fix is needed.
