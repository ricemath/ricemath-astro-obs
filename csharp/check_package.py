"""Checks the metadata and files of the built NuGet package.

Usage: check_package.py <nupkg> <version> <rid>...
"""

import sys
import xml.etree.ElementTree as ET
import zipfile

LIBRARY_FILES = {
    "linux-x64": "libricemath_astro_obs_capi.so",
    "linux-arm64": "libricemath_astro_obs_capi.so",
    "osx-x64": "libricemath_astro_obs_capi.dylib",
    "osx-arm64": "libricemath_astro_obs_capi.dylib",
    "win-x64": "ricemath_astro_obs_capi.dll",
    "win-arm64": "ricemath_astro_obs_capi.dll",
}


def _read(path: str) -> tuple[list[str], ET.Element, dict[str, str]]:
    with zipfile.ZipFile(path) as package:
        names = package.namelist()
        nuspec = next(n for n in names if n.endswith(".nuspec"))
        parser = ET.XMLPullParser(events=["end"])
        parser.feed(package.read(nuspec))
        root = [element for _, element in parser.read_events()][-1]
    ns = {"n": root.tag.split("}")[0].strip("{")}
    meta = root.find("n:metadata", ns)
    assert meta is not None
    return names, meta, ns


def _metadata_problems(
    names: list[str], meta: ET.Element, ns: dict[str, str], version: str
) -> list[str]:
    def field(name: str) -> str | None:
        node = meta.find(f"n:{name}", ns)
        return node.text if node is not None else None

    repo = meta.find("n:repository", ns)
    checks = [
        ("id", field("id") == "RiceMath.AstroObs"),
        (
            f"version {field('version')} differs from Cargo.toml {version}",
            field("version") == version,
        ),
        ("license expression", field("license") == "MIT OR Apache-2.0"),
        ("readme", field("readme") == "README.md" and "README.md" in names),
        ("repository url", repo is not None and bool(repo.get("url"))),
        ("project url", bool(field("projectUrl"))),
        ("description", bool(field("description"))),
        (
            "package dependency",
            meta.find("n:dependencies/n:group/n:dependency", ns) is None,
        ),
        ("XML documentation", "lib/net10.0/RiceMath.AstroObs.xml" in names),
    ]
    return [name for name, ok in checks if not ok]


def main() -> None:
    """Check the package named on the command line."""
    path, version, *rids = sys.argv[1:]
    names, meta, ns = _read(path)
    problems = _metadata_problems(names, meta, ns, version)
    problems += [
        f"native library of {rid}"
        for rid in rids
        if f"runtimes/{rid}/native/{LIBRARY_FILES[rid]}" not in names
    ]
    if problems:
        sys.exit("gate: ERROR: package check failed: " + "; ".join(problems))
    print(f"package ok: {path} ({', '.join(rids)})")


main()
