I will inspect the retained refraction implementation and its Rust tests.
I will resolve the reported spec and clippy failures without changing the mathematical method or fixtures.
I will run the focused tests with both feature modes, then the project gate.
Only the refraction file set and this required worker record will change.
Reproduced clippy::double_comparisons in differential_refraction; replaced the paired comparisons with exact zero equality. The spec already names all four implemented functions. Running focused replay and property tests next.
