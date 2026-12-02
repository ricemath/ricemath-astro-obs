Review attempt: fix reported generator import diagnostics and function budget.
Preserve CCD math, generated data, and the authorized file set.
Validate oracle reproduction, focused Rust tests, and the project gate.
Reproduced pyright and vulture findings; consolidate four single-use generator helpers and scope precision with workdps.
Pyright, Vulture, and Ruff pass; both oracle data files reproduce byte for byte. Removed four helper definitions while preserving every property assertion.
Complete: all four focused tests pass; full tools/gate.sh ends GATE GREEN, including no_std and microcontroller checks. Pyright, Vulture, Ruff, and byte-for-byte oracle reproduction pass.
