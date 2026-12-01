I will inspect the retained refraction implementation and its Rust tests.
I will resolve the reported spec and clippy failures without changing the mathematical method or fixtures.
I will run the focused tests with both feature modes, then the project gate.
Only the refraction file set and this required worker record will change.
Reproduced clippy::double_comparisons in differential_refraction; replaced the paired comparisons with exact zero equality. The spec already names all four implemented functions. Running focused replay and property tests next.
Focused tests exposed a 3e-17 near-horizon property error against the required 1e-17 bound. Rewriting n*sqrt(1-v*v) as sqrt((n-1)*(n+1)+cos(z)^2) preserves the single-asin method and avoids rounded-v cancellation; fixture data and tolerance remain unchanged.
