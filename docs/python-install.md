# Install pyrmathastroobs

## Requirements

You need CPython 3.11 or later (`requires-python = ">=3.11"`).
The wheels use the stable ABI (`cp311-abi3`).
One wheel for a platform serves CPython 3.11 and later.
The [wheel notes](python-wheels.md) list the platforms.

## Install in a virtual environment

On Linux and macOS, run these commands:

```sh
python3 -m venv .venv
. .venv/bin/activate
pip install pyrmathastroobs
```

On Windows, run these commands in PowerShell:

```powershell
py -m venv .venv
.venv\Scripts\Activate.ps1
pip install pyrmathastroobs
```

## Check the installation

Run this command:

```sh
python -c "import pyrmathastroobs as astro; print(f'{astro.airmass_spherical(1.2, 758.0):.6f}')"
```

The command prints `2.747780`.

You can run the same check in Python:

```python
import pyrmathastroobs as astro

print(f"{astro.airmass_spherical(1.2, 758.0):.6f}")
```

## Build from source

Use this procedure when no wheel matches your platform.

1. Get a checkout of the [repository](https://github.com/ricemath/ricemath-astro-obs).
2. Install Rust. The file `rust-toolchain.toml` selects the `stable` channel.
3. Make sure that your Rust version is 1.85 or later.
4. Install maturin 1.9 or a later 1.x version.
5. Run a build command from the root of the checkout.
6. Install the wheel.

The repository check script, `tools/gate.sh`, uses this build command on Linux:

```sh
(cd python && maturin build --quiet --release --locked --offline --compatibility linux \
  --interpreter python3 --target-dir ../target/pyo3 --out ../target/wheels)
```

The `--offline` option needs all Rust dependencies on your computer.
Remove this option to let Cargo download them.
On macOS and Windows, use this shorter command:

```sh
cd python
maturin build --release --locked --out ../target/wheels
cd ..
```

Then install the wheel from the root of the checkout:

```sh
pip install target/wheels/pyrmathastroobs-*.whl
```

PowerShell does not expand `*` for pip.
On Windows, type the full file name of the wheel.

## Use a self-built C library

The package normally uses its compiled pyo3 module.
It uses the ctypes layer only when it cannot import that module.
The ctypes layer needs the C library.
A wheel that maturin builds does not hold the C library.

1. Build the library from the root of the checkout.
2. Set `RICEMATH_ASTRO_OBS_LIB` to the full path of the library.
3. Set the variable before you import the package.

```sh
cargo build --release --locked -p ricemath-astro-obs-capi
export RICEMATH_ASTRO_OBS_LIB="$PWD/target/release/libricemath_astro_obs_capi.so"
```

The file name is `libricemath_astro_obs_capi.dylib` on macOS.
It is `ricemath_astro_obs_capi.dll` on Windows.

When the ctypes layer finds no library, the import raises `LibraryNotFoundError`.
This class is an `OSError`.
The message has this form:

```text
C library not found: RICEMATH_ASTRO_OBS_LIB=None, installed wheel copy <path>, default <path>
```

## Uninstall

```sh
pip uninstall pyrmathastroobs
```
