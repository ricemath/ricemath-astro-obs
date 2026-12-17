# Worker notes demand-08fdb707bdbc4150bb2e25304f53cbd0
- Plan: the doc lists Rayleigh, power law and Angstrom as built; ozone is not built.
- Go already has OpticalDepthPowerLaw, AngstromExponent, RayleighOpticalDepth (go/extinction.go). No ozone function exists, so no new Go function.
- Run go tests for the three functions and tools/gate.sh; add a Go status line to the expansion doc.
