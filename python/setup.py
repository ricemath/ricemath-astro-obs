"""Build the platform wheel: compile the Rust C library and put it in pyrmathastroobs/_lib/."""

import os
import shutil
import sys
from pathlib import Path

from setuptools import Distribution, setup
from setuptools.command.bdist_wheel import bdist_wheel
from setuptools.command.build_py import build_py

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
CRATE = "ricemath-astro-obs-capi"


def library_name() -> str:
    """Return the file name of the shared C library on this platform."""
    if sys.platform == "darwin":
        return "libricemath_astro_obs_capi.dylib"
    if sys.platform == "win32":
        return "ricemath_astro_obs_capi.dll"
    return "libricemath_astro_obs_capi.so"


class BuildWithLibrary(build_py):
    """Run cargo, then copy the shared library into the build copy of the package."""

    def run(self) -> None:
        """Build the Python files and add the C library."""
        super().run()
        cargo = shutil.which("cargo")
        if cargo is None:
            message = "cargo is required to build the pyrmathastroobs wheel"
            raise RuntimeError(message)
        manifest = str(ROOT / "Cargo.toml")
        # The build runs in the repository root workspace; CARGO_NET_OFFLINE and
        # CARGO_BUILD_TARGET from the environment are honoured by cargo itself.
        command = [cargo, "build", "--release", "--locked", "--manifest-path", manifest]
        self.spawn([*command, "-p", CRATE])
        triple = os.environ.get("CARGO_BUILD_TARGET")
        release = ROOT / "target" / triple / "release" if triple else ROOT / "target" / "release"
        source = release / library_name()
        if not source.is_file():
            message = f"C library not built: {source}"
            raise FileNotFoundError(message)
        folder = Path(self.build_lib) / "pyrmathastroobs" / "_lib"
        folder.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, folder / library_name())


class BinaryDistribution(Distribution):
    """Mark the distribution as platform specific, so the wheel tag is never -any."""

    def has_ext_modules(self) -> bool:
        """Return True: the wheel holds a native library."""
        return True


class PlatformWheel(bdist_wheel):
    """Tag the wheel py3-none-<platform>: ctypes needs no CPython ABI, but the library is native."""

    def get_tag(self) -> tuple[str, str, str]:
        """Keep the platform tag of the build and drop the interpreter and ABI tags."""
        _, _, platform = super().get_tag()
        return "py3", "none", platform


# project.license-files cannot name ../; copy the root licence files in (python/.gitignore).
for licence in ("LICENSE-MIT", "LICENSE-APACHE"):
    if (ROOT / licence).is_file():
        shutil.copyfile(ROOT / licence, HERE / licence)
# Keep build files and egg-info under target/, out of the source tree.
BUILD = ROOT / "target" / "python-build"
BUILD.mkdir(parents=True, exist_ok=True)
setup(
    cmdclass={"build_py": BuildWithLibrary, "bdist_wheel": PlatformWheel},
    distclass=BinaryDistribution,
    options={"build": {"build_base": str(BUILD)}, "egg_info": {"egg_base": str(BUILD)}},
)
