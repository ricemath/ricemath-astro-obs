# demand-2b40b26f notes
- Plan: replace on: line in .github/workflows/ci.yml with point-1 text; fix test 61 regex in gate-prerequisites.mjs; add CHANGELOG line under Unreleased.
- Why: GitHub gate runs per task branch push; restrict to main/dev-*/release/** and tags.
- Fixed test 61 regex to new on: text; running gate-prerequisites.mjs test only.
