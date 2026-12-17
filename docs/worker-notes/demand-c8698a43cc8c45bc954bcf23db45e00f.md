Plan: port dawes_limit, seeing_fwhm_fried, seeing_fwhm_power from Rust (src/seeing.rs) to go/seeing.go with go/seeing_test.go.
Method: follow go/platescale.go layout; use Go stdlib math; check Rust results agree.
Doc says three functions built in Rust, so no NEEDS line.
Added go/seeing.go and go/seeing_test.go, copied seeing.tsv to go/testdata/fixtures; go test Seeing passes. Next: gate.
