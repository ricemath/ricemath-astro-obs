# Worker notes demand-b0f325ea04d04accbfa6548b188dc7f6

- Plan: pin actions in .github/workflows/wheels.yml, add publish job on py-v* tag, version check, dist name check.
- Add docs/python-release.md with release steps and trusted publisher fields.
- Add a gate check in tools/gate.sh that parses wheels.yml as plain text.
- Run tools/gate.sh and confirm GATE GREEN.
