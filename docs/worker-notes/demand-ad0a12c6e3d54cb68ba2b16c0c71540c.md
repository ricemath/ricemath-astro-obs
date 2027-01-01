Plan: add src/batch.rs batch calls for 3 plain f64 fns (airmass_plane_parallel, observed_magnitude, signal_to_noise), tests/batch.rs, docs/benchmarks.md decisions, capi/python wrappers.
wrote src/batch.rs, tests/batch.rs; next run test, then docs, capi, python
done: src/batch, tests/batch, docs, capi/src/batch.rs + header. next: run language check, python wrapper
python _batch.py, header, gap lists done; running focused tests
final: all focused tests pass; done
