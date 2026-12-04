Implement the MATLAB slice wrappers for langley_fit and magnitude_total in the assigned files.
Read the plan and existing gateway contracts, then add shape tests before implementation.
Regenerate wrappers, verify exact Rust result bits and errors, and run the declared project gate.
Keep changes within the task paths plus this required session record; do not write git metadata.
Confirmed both deferred exports take slices; Langley returns a struct and neither export has a caller buffer or callback. Will preserve named line fields and native error identifiers.
