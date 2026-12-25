"""Generate the Measured overloads and Propagate methods of the Java binding.

Reads the export_propagate! lines of capi/src/uncertain.rs and rewrites the block between the
BEGIN/END GENERATED UNCERTAIN markers of java/.../Conjunction.java. Do not edit that block by hand.
"""

import argparse
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SOURCE = ROOT / "capi/src/uncertain.rs"
TARGET = ROOT / "java/src/main/java/com/ricemath/conjunction/Conjunction.java"
BEGIN = "    // BEGIN GENERATED UNCERTAIN (python3 -I tools/gen_java_uncertain.py)\n"
END = "    // END GENERATED UNCERTAIN\n"
LINE = re.compile(
    r'^export_propagate! \{ "([^"\n]*)", rm_conjunction_(\w+)_propagate, rm_conjunction_\w+, '
    r"[\w:]+, (\w+), (\d+), (\d+), \[([^\]\n]*)\] \}$",
    re.MULTILINE,
)
# kind: Java result type
KINDS = {
    "single": "UncertainResult",
    "pc_max": "UncertainPcMax",
    "pair": "UncertainPair",
    "principal": "UncertainPrincipal2",
}


def camel(text: str) -> str:
    """Return the lower camel case form of a snake case name."""
    head, *rest = text.split("_")
    return head + "".join(p[:1].upper() + p[1:] for p in rest)


def const(text: str) -> str:
    """Return an upper case constant stem."""
    return text.upper()


def method(name: str, doc: str, inputs: list[str], outputs: int, kind: str) -> str:
    """Return the Java text of one function."""
    java = camel(name)
    result = KINDS[kind]
    stem = const(name)
    names = ", ".join(f'"{i}"' for i in inputs)
    out = [
        (
            f"    private static final MethodHandle {stem}_PROPAGATE = NativeLibrary.bind("
            f'"rm_conjunction_{name}_propagate", Propagation.descriptor());'
        ),
        f"    private static final String[] {stem}_INPUTS = {{{names}}};",
        "",
    ]
    wrap = {
        "single": "r[0]",
        "pc_max": "new UncertainPcMax(r[0], r[1])",
        "pair": "new UncertainPair(r[0], r[1])",
        "principal": "new UncertainPrincipal2(r[0], r[1], r[2])",
    }[kind]
    params = ", ".join(f"Measured {i}" for i in inputs)
    pdoc = "".join(f"     * @param {i} the measured input {i}\n" for i in inputs)
    out.append(
        f"    /** {doc} Uses one measured value per input in plain order.\n"
        f"{pdoc}     * @return the result with its uncertainty\n"
        "     * @throws ConjunctionException if the input is rejected or no output remains\n"
        "     */\n"
        f"    public static {result} {java}({params}) {{\n"
        f"        double[][] vs = Propagation.split({stem}_INPUTS, {', '.join(inputs)});\n"
        f"        return {java}Propagate(vs[0], vs[1]);\n"
        "    }\n"
    )
    out.append(
        f"    /** {doc} Takes arrays and a correlation matrix.\n"
        "     * @param value the nominal values, in the order of the plain function\n"
        "     * @param stdDev the standard deviations, in the same units, zero for an exact input\n"
        "     * @return the result with its uncertainty, independent inputs\n"
        "     * @throws ConjunctionException if the input is rejected or no output remains\n"
        "     */\n"
        f"    public static {result} {java}Propagate(double[] value, double[] stdDev) {{\n"
        f"        return {java}Propagate(value, stdDev, null);\n"
        "    }\n"
    )
    out.append(
        f"    /** {doc} Takes arrays and a correlation matrix.\n"
        "     * @param value the nominal values, in the order of the plain function\n"
        "     * @param stdDev the standard deviations, in the same units, zero for an exact input\n"
        "     * @param correlation a symmetric square matrix with unit diagonal, or null\n"
        "     * @return the result with its uncertainty\n"
        "     * @throws ConjunctionException if the input is rejected or no output remains\n"
        "     */\n"
        f"    public static {result} {java}Propagate(double[] value, double[] stdDev, "
        "double[][] correlation) {\n"
        f"        UncertainResult[] r = Propagation.run({stem}_PROPAGATE, {stem}_INPUTS,\n"
        f"            {outputs}, value, stdDev, correlation);\n"
        f"        return {wrap};\n"
        "    }\n"
    )
    return "\n".join(out)


def generate() -> str:
    """Build the generated block from the Rust export lines."""
    source = SOURCE.read_text(encoding="utf-8")
    items = []
    skipped = 0
    for doc, name, kind, outputs, count, inputs in LINE.findall(source):
        if kind == "multi":
            # Vector results (the geometry functions) have no Java result type yet.
            skipped += 1
            continue
        names = re.findall(r'"(\w+)"', inputs)
        if len(names) != int(count):
            sys.exit(f"input count differs for {name}")
        items.append(
            method(name, doc.split(", inputs")[0].rstrip(".") + ".", names, int(outputs), kind)
        )
    if len(items) + skipped != source.count("\nexport_propagate! {"):
        sys.exit("cannot read an export_propagate! line")
    return BEGIN + "\n".join(items) + END


def main() -> None:
    """Rewrite the block, or check that it is current."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    text = TARGET.read_text(encoding="utf-8")
    start, stop = text.index(BEGIN), text.index(END) + len(END)
    new = text[:start] + generate() + text[stop:]
    if args.check:
        if new != text:
            sys.exit("not current: Conjunction.java")
    else:
        TARGET.write_text(new, encoding="utf-8")


if __name__ == "__main__":
    main()
