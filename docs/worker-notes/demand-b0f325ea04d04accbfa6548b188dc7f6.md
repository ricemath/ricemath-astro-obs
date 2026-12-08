# Worker notes demand-b0f325ea04d04accbfa6548b188dc7f6

- Plan: pin actions in .github/workflows/wheels.yml, add publish job on py-v* tag, version check, dist name check.
- Add docs/python-release.md with release steps and trusted publisher fields.
- Add a gate check in tools/gate.sh that parses wheels.yml as plain text.
- Run tools/gate.sh and confirm GATE GREEN.
- Done: wheels.yml trigger, publish job (with checkout), docs/python-release.md, gate step added before release files.
- Blocked: running tools/gate.sh was refused by the permission system ("requires approval"), so GATE GREEN is not verified here. Not retried.
