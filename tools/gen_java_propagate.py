"""Write the Java measured overloads and the Propagate methods of AstroObs.java.

Run: python3 -I tools/gen_java_propagate.py
Reads capi/include/ricemath_astro_obs_uncertain.h (the _propagate list and the _u argument names)
and replaces the text between the two marker lines in AstroObs.java. With --check the file is not
written; the exit status is 1 when the text differs.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
HEADER = ROOT / "capi/include/ricemath_astro_obs_uncertain.h"
TARGET = ROOT / "java/src/main/java/com/ricemath/astroobs/AstroObs.java"
BEGIN = "    // BEGIN GENERATED PROPAGATE (python3 -I tools/gen_java_propagate.py)\n"
END = "    // END GENERATED PROPAGATE\n"
FUNCTION = re.compile(r"int32_t rm_astroobs_(\w+?)_u\(([^)]*)\);")


def camel(name: str) -> str:
    """Return the lower camel case form of a snake case name."""
    head, *tail = name.split("_")
    return head + "".join(part.capitalize() for part in tail)


def words(name: str) -> str:
    """Return the name with spaces."""
    return name.replace("_", " ")


def inputs_of(arguments: str) -> list[str]:
    """Return the names of the measured inputs of a _u declaration."""
    names = []
    for raw in arguments.split(","):
        part = raw.strip()
        if part.startswith("rm_measured ") and not part.startswith("rm_measured_out"):
            names.append(part.split()[-1])
    return names


def method(name: str, names: list[str]) -> str:
    """Return the Java text of one overload and its Propagate method."""
    java = camel(name)
    params = ", ".join(f"Measured {camel(n)}" for n in names)
    docs = "".join(f"     * @param {camel(n)} measured {words(n)}\n" for n in names)
    values = ", ".join(f"{camel(n)}.value()" for n in names)
    deviations = ", ".join(f"{camel(n)}.stdDev()" for n in names)
    listed = ", ".join(f'"{n}"' for n in names)
    return f"""    /** {words(name).capitalize()} with measured inputs, independent.
{docs}     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult {java}({params}) {{
        return {java}Propagate(new double[]{{{values}}}, new double[]{{{deviations}}}, null);
    }}

    /** {words(name).capitalize()} through the C propagation call.
     * @param values input values in the plain argument order
     * @param stdDevs input standard deviations in the same order
     * @param correlation row-major correlation matrix as rows, or null for independent inputs
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable
     */
    public static MeasuredResult {java}Propagate(
            double[] values, double[] stdDevs, double[][] correlation) {{
        return Native.callPropagate("{name}_propagate", "{name}",
            java.util.List.of({listed}), values, stdDevs, correlation);
    }}
"""


def build() -> str:
    """Return the Java text of all methods."""
    text = HEADER.read_text()
    propagate = set(re.findall(r"rm_astroobs_(\w+?)_propagate\(", text))
    out = []
    for name, arguments in FUNCTION.findall(text):
        # a call with a settings block has no wrapper argument for the block
        with_block = arguments.startswith("const uint8_t *settings")
        if name.endswith("_f32") or name not in propagate or with_block:
            continue
        out.append(method(name, inputs_of(arguments)))
    return "\n".join(out)


def main() -> int:
    """Write or check the generated block."""
    source = TARGET.read_text()
    if BEGIN not in source:
        head, tail = source.rstrip().rsplit("}", 1)
        source = head.rstrip() + "\n\n" + BEGIN + END + "}\n"
    head, rest = source.split(BEGIN)
    _, tail = rest.split(END)
    result = head + BEGIN + build() + END + tail
    if "--check" in sys.argv:
        return 0 if result == source else 1
    TARGET.write_text(result)
    return 0


if __name__ == "__main__":
    sys.exit(main())
