Worker notes, ASTROOBS-X15-SEEING-DAWES-LIMIT-C (demand-ab9a59f7c4d448d4887ccc565d5de6a9)
- Plan: find why tools/gate.sh fails now; the only failing step is the R lane (testthat test-replay.R).
- Finding: the R native_names list has 53 names; the replay stream has 56 function indices (53-55 are dawes_limit, seeing_fwhm_fried, seeing_fwhm_power). Indices 53-55 map to NA, so the R replay test fails.
- Fix: add the three seeing names to native_names in r/tests/testthat/test-replay.R (test-only file, same kind of change the Perl helper needed).
- Next: run tools/gate.sh and check the last line is GATE GREEN.
