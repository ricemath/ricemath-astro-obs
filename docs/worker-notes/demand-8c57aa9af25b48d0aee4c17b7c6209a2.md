Implement the magnitude row using the repository stub and spec as the design.
Write replay and property tests first and confirm they fail on the base.
Implement the eight functions, mark the spec implemented, and run the project gate.
Keep changes to the row files plus this required execution record; do not change fixtures or shared code.
Read the stub, spec, error/Float helpers and replay API; wrote replay/property tests and corrected their generic bound. The base fails because all eight magnitude functions are missing; next implement the documented formulas.
Implemented all eight documented formulas and public examples; both fixture replays pass. Property tests exposed f32 rounding for widely separated source magnitudes and a distance inverse rounding bound; use comparable source magnitudes and inspect the distance case next.
