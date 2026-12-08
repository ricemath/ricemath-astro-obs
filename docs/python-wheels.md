# pyrmathastroobs wheels

The workflow [`wheels.yml`](../.github/workflows/wheels.yml) builds the wheels with maturin.

## Platforms

| Operating system | CPU | Wheel platform tag | Python and ABI tag |
|---|---|---|---|
| Linux with glibc | x86_64 | manylinux, `x86_64` | `cp311-abi3` |
| Linux with glibc | aarch64 | manylinux, `aarch64` | `cp311-abi3` |
| Linux with musl | x86_64 | `musllinux_1_2_x86_64` | `cp311-abi3` |
| Linux with musl | aarch64 | `musllinux_1_2_aarch64` | `cp311-abi3` |
| macOS | x86_64 | `macosx_11_0_x86_64` | `cp311-abi3` |
| macOS | arm64 | `macosx_11_0_arm64` | `cp311-abi3` |
| Windows | x86_64 (AMD64) | `win_amd64` | `cp311-abi3` |

## Minimum system versions

The macOS wheels need macOS 11.0 or later.
The workflow sets `MACOSX_DEPLOYMENT_TARGET` to `11.0`.
The musllinux wheels use the `musllinux_1_2` policy.
For the glibc wheels, the workflow uses the `auto` manylinux setting.
It does not set a minimum glibc version.

## Contents of a wheel

- The compiled pyo3 module `pyrmathastroobs._native_pyo3`. It contains the Rust calculations.
- The Python files of the package, which include the ctypes layer.
- The type stub `__init__.pyi`.
- The marker file `py.typed`.

A wheel does not contain the separate C library.
See [how to use a self-built C library](python-install.md#use-a-self-built-c-library).

## Runtime dependencies

The package has no runtime dependency (`dependencies = []`).

## Tests of the wheels

The workflow installs each glibc, macOS and Windows wheel in a new virtual environment.
It then compares the results of the wheel with the Rust results, bit for bit.
The workflow does not run this test on the musllinux wheels.

## Source distribution

The workflow builds no source distribution.
To use another platform, [build from source](python-install.md#build-from-source).

## Workflow start and output

The workflow starts on a tag that begins with `v`.
You can also start it by hand.
It keeps the wheels as workflow artifacts.
The workflow does not upload the wheels to a package index, and it uses no secret.
