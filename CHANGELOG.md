# Changelog

## Unreleased

- Repository seeded (gate, rules, licences, lint standard v1 in `tools/lint/`).
- Shared API: the sealed `Float` trait (f32, f64, libm, the constants of the crate), `Error` with the
  input checks, and the struct `LineFit`.
- The airmass of a plane-parallel and of a homogeneous spherical atmosphere (`airmass`), with unit tests
  and the replay of every fixture row (f64 and f32).
- Stub modules and specs for the other 37 functions; fixtures for all of them with an mpmath oracle, an
  independent mpmath route and numpy or scipy values; fixture and spec checks in the gate.
