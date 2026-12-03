I will inspect the three named Go errcheck sites and the current lint baseline.
I will handle errors without changing arithmetic, fixture bytes, or public signatures.
I will run focused Go checks and the declared project gate, then record results here.
The checkout index is empty, so CodeGraph returned no source; I am reading the named files directly. The Rust lint baseline is already empty.
All three named sites discard Close errors with blank assignments. No matching suppression or baseline entry remains, so the baseline needs no edit; I will replace each discarded error with explicit handling.
