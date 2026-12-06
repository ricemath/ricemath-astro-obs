I will check the planned refactory scope against the current checkout and repository rules.
I will fix remaining listed lint findings while preserving public APIs and arithmetic order.
I will run focused checks and tools/gate.sh, and record any blocked validation.
The listed tree/go paths resolve to go/; the baseline already has no entries for these files. Running the original Go lint and XLL analyzer compilation before edits; the full gate has passed prerequisites and reached Clippy.
Grouped adjacent Go parameters of the same type in the seven listed implementation files; only declarations changed. XLL harness compilation with the gate flags and -fanalyzer passed unchanged, so docs.c needs no edit. Started all Go package tests.
