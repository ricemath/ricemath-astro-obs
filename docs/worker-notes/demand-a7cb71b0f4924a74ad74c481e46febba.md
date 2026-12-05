I will inspect the listed test helpers and the repository requirements.
I will check the three listed mutations and add caller-visible tests where they can detect a fault.
I will document equivalent mutations with code-based reasons, then run focused tests and the project gate.
The three mutations affect private test helpers only; their current callers cannot distinguish them with unchanged exports. The first mutation command needed target/ created; retry uses two workers to obey repository CPU limits.
Initial cargo-mutants sweep reproduced all three MISSED helpers, one unviable mutant, and no timeout. Added f64/f32 spherical boundary checks with both sentinel signs, NaN and negative-zero poison; documented all three equivalences.
