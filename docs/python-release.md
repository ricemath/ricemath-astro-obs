# Releasing pyrmathastroobs to PyPI

The Python package `pyrmathastroobs` is published by `.github/workflows/wheels.yml`, job `publish`.
It runs only when a tag `py-v<version>` is pushed. Nothing is uploaded by any other push or run.

## One-time setup: PyPI trusted publisher

Create a trusted publisher for the PyPI project `pyrmathastroobs` with these fields:

- PyPI project: `pyrmathastroobs`
- Owner: `ricemath`
- Repository: `ricemath-astro-obs`
- Workflow: `wheels.yml`
- Environment: `pypi`

No API token or secret is stored in GitHub. The publish job uses an OIDC identity token (`id-token: write`).

## Release steps

The Python version follows the crate version. Each PyPI release has a tag that is `py-v` followed by its version, for example
`py-v0.1.1`.

1. Set `version` in `python/pyproject.toml` to `version` of the root `Cargo.toml`. The gate fails
   when they differ.
2. Merge the change to `main`.
3. Push the tag `py-v<version>` on `main`, for example `py-v0.1.1` for version `0.1.1`.
4. The `wheels` jobs build and test the wheels. The `publish` job then checks that the
   version matches the tag and uploads the wheels to PyPI.

The Rust tag `v*` does not start this workflow.
The gate also fails when a file under `.github/workflows/` names a macOS runner that GitHub retired.
