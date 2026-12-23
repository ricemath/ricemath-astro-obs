"""Checks the metadata and the files of the built NuGet package. Usage: check_package.py <nupkg> <version> <rid>..."""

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


def main() -> None:
    path, version, *rids = sys.argv[1:]
    with zipfile.ZipFile(path) as package:
        names = package.namelist()
        nuspec = next(n for n in names if n.endswith(".nuspec"))
        root = ET.fromstring(package.read(nuspec))
    ns = {"n": root.tag.split("}")[0].strip("{")}
    meta = root.find("n:metadata", ns)
    assert meta is not None

    def field(name: str) -> str | None:
        node = meta.find(f"n:{name}", ns)
        return node.text if node is not None else None

    problems = []
    if field("id") != "RiceMath.AstroObs":
        problems.append("id")
    if field("version") != version:
        problems.append(f"version {field('version')} differs from Cargo.toml version {version}")
    if field("license") != "MIT OR Apache-2.0":
        problems.append("license expression")
    if field("readme") != "README.md" or "README.md" not in names:
        problems.append("readme")
    repo = meta.find("n:repository", ns)
    if repo is None or not repo.get("url"):
        problems.append("repository url")
    if not field("projectUrl"):
        problems.append("project url")
    if not field("description"):
        problems.append("description")
    if meta.find("n:dependencies/n:group/n:dependency", ns) is not None:
        problems.append("package dependency")
    if "lib/net10.0/RiceMath.AstroObs.xml" not in names:
        problems.append("XML documentation")
    for rid in rids:
        if f"runtimes/{rid}/native/{LIBRARY_FILES[rid]}" not in names:
            problems.append(f"native library of {rid}")
    if problems:
        sys.exit("gate: ERROR: package check failed: " + "; ".join(problems))
    print(f"package ok: {path} ({', '.join(rids)})")


main()
