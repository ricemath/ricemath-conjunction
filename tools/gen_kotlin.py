"""Write the Kotlin wrapper files, the function table of the page and the list of absent calls.

The tool reads the Java sources and the C headers. It writes:
  kotlin/src/main/kotlin/com/ricemath/conjunction/kotlin/Conjunction.kt
  kotlin/src/main/kotlin/com/ricemath/conjunction/kotlin/Types.kt
  kotlin/not-in-this-package.tsv
  the function table of kotlin/README.md, between two marker comments.
With --check it writes nothing and exits 1 when a file differs.
"""

import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
JAVA = ROOT / "java/src/main/java/com/ricemath/conjunction"
OUT = ROOT / "kotlin/src/main/kotlin/com/ricemath/conjunction/kotlin"
HEADERS = (
    "capi/include/ricemath_conjunction.h",
    "capi/include/ricemath_conjunction_numbers.h",
    "capi/include/ricemath_conjunction_uncertain.h",
    "capi/include/ricemath_measured_types.h",
)
TSV = ROOT / "kotlin/not-in-this-package.tsv"
PAGE = ROOT / "kotlin/README.md"
BEGIN = "<!-- BEGIN FUNCTION TABLE (python3 -I tools/gen_kotlin.py) -->"
END = "<!-- END FUNCTION TABLE -->"
SEC_BEGIN = "<!-- BEGIN FUNCTION SECTIONS (python3 -I tools/gen_kotlin.py) -->"
SEC_END = "<!-- END FUNCTION SECTIONS -->"
RUST_ONLY = (
    "apsis_gap_batch", "encounter_duration_batch", "batch_kernel", "mahalanobis_3d_batch",
)
JAVA_PAGE = ROOT / "java/README.md"
PREFIX = "rm_conjunction_"
JAVA_PACKAGE = "com.ricemath.conjunction"
BANNER = (
    "// DO NOT EDIT: written by python3 -I tools/gen_kotlin.py from the Java sources.\n"
    "// A change goes in the generator or in the Java package.\n"
)
SCALARS = {"double": "Double", "float": "Float", "int": "Int", "long": "Long"}
DEFAULT_ZERO = {"stdDev", "xy", "xz", "yz"}
RECORD_UNITS = {
    "State": "L and L/t",
    "Cov3": "L squared",
    "Encounter": "L and L squared",
    "Approach": "t, L, L/t",
    "Frame": "none",
    "Principal2": "L squared, L squared, radians",
    "PcMax": "none",
    "Pair": "unit of the result",
    "Vec3": "unit of the input",
    "MonteCarlo": "counts and none",
    "Measured": "unit of the plain input",
}
SCALAR_UNITS = {
    "r": "L", "d": "L", "miss": "L", "speed": "L/t", "a1": "L", "a2": "L",
    "sxx": "L squared", "sxy": "L squared", "syy": "L squared", "lo": "unit of the variable",
    "hi": "unit of the variable", "centre": "unit of the variable",
    "half": "unit of the variable", "code": "none",
}
RESULT_UNITS = (
    ("pc", "none"), ("mahalanobis", "none"), ("normal", "none"), ("apsisGap", "L"),
    ("encounterDuration", "t"), ("ellipsoidDuration", "t"), ("version", "text"),
)
HANDLE_RE = re.compile(r'(\w+)\s*=\s*(?:NativeLibrary\.)?bind\("([a-z0-9_]+)"')
METHOD_RE = re.compile(r"public static ([\w.\[\]<>]+) (\w+)\(([^)]*)\) \{")
RECORD_RE = re.compile(r"^public record (\w+)\(([^)]*)\)", re.DOTALL | re.MULTILINE)
TYPE_RE = re.compile(r"^public (?:final )?(?:record|class|enum) (\w+)", re.MULTILINE)


@dataclass
class Doc:
    """The parts of one Java doc comment."""

    summary: str = ""
    params: dict[str, str] = field(default_factory=dict)
    ret: str = ""


@dataclass
class Method:
    """One public static method of the Java class."""

    ret: str
    name: str
    params: list[tuple[str, str]]
    doc: Doc
    cnames: list[str] = field(default_factory=list)


def parse_doc(text: str) -> Doc:
    """Return the parts of a doc comment text."""
    doc = Doc()
    lines = [re.sub(r"^\s*\*? ?", "", ln) for ln in text.strip().splitlines()]
    body = " ".join(ln.strip() for ln in lines if ln.strip() and not ln.startswith("@"))
    body = re.sub(r"\{@link ([^}]*)\}", r"\1", body)
    doc.summary = body.strip()
    for ln in lines:
        m = re.match(r"@param (\w+) (.*)", ln)
        if m:
            doc.params[m.group(1)] = m.group(2).strip()
        elif ln.startswith("@return "):
            doc.ret = ln[8:].strip()
    return doc


def doc_before(src: str, pos: int) -> str:
    """Return the doc comment text that ends right before pos, or an empty string."""
    head = src[:pos].rstrip()
    if not head.endswith("*/"):
        return ""
    start = head.rfind("/**")
    return head[start + 3 : -2] if start >= 0 else ""


def body_of(src: str, pos: int) -> str:
    """Return the text of a block whose first brace is just before pos."""
    depth = 1
    i = pos
    while depth and i < len(src):
        depth += {"{": 1, "}": -1}.get(src[i], 0)
        i += 1
    return src[pos:i]


def split_params(text: str) -> list[tuple[str, str]]:
    """Return the (type, name) pairs of a Java parameter list."""
    out = []
    for raw in text.split(","):
        part = raw.strip()
        if part:
            kind, name = part.rsplit(" ", 1)
            out.append((kind, name))
    return out


def c_names(body: str, handles: dict[str, str], names: dict[str, list[str]]) -> list[str]:
    """Return the C names that a method body uses, directly or through another method."""
    found = [handles[c] for c in re.findall(r"\b[A-Z][A-Z0-9_]+\b", body) if c in handles]
    for callee in re.findall(r"\b([a-z]\w*)\(", body):
        if callee in names:
            found.extend(names[callee])
    return sorted(set(found))


def parse_methods() -> list[Method]:
    """Return the public static methods of the Java class, in source order."""
    src = (JAVA / "Conjunction.java").read_text()
    handles = {}
    for const, raw in HANDLE_RE.findall(src):
        handles[const] = raw if raw.startswith(PREFIX) else PREFIX + raw
    methods, bodies = [], []
    for m in METHOD_RE.finditer(src):
        doc = parse_doc(doc_before(src, m.start()))
        methods.append(Method(m.group(1), m.group(2), split_params(m.group(3)), doc))
        bodies.append(body_of(src, m.end()))
    by_name: dict[str, list[str]] = {}
    for meth, body in zip(methods, bodies, strict=True):
        own = [handles[c] for c in re.findall(r"\b[A-Z][A-Z0-9_]+\b", body) if c in handles]
        by_name.setdefault(meth.name, []).extend(own)
    for meth, body in zip(methods, bodies, strict=True):
        meth.cnames = c_names(body, handles, {k: v for k, v in by_name.items() if k != meth.name})
    return methods


def kotlin_type(java: str) -> str:
    """Return the Kotlin type for a Java type name."""
    if java == "double[][]":
        return "Array<DoubleArray>"
    if java == "double[]":
        return "DoubleArray"
    if java == "float[]":
        return "FloatArray"
    return SCALARS.get(java, java.replace("ConjunctionException.Kind", "ErrorKind"))


def kdoc(summary: str, extra: list[str], indent: str = "") -> str:
    """Return a KDoc block."""
    lines = [f"{indent}/**", f"{indent} * {summary}".rstrip()]
    if extra:
        lines.append(f"{indent} *")
        lines.extend(f"{indent} * {e}" for e in extra)
    lines.append(f"{indent} */")
    return "\n".join(lines)


def wrapper_group(group: list[Method]) -> list[Method]:
    """Drop the short form of a Propagate method; the long form has a default."""
    longest = max(len(m.params) for m in group)
    if group[0].name.endswith("Propagate"):
        return [m for m in group if len(m.params) == longest]
    return group


def signature(meth: Method) -> str:
    """Return the Kotlin signature of a wrapper function."""
    args = []
    for kind, name in meth.params:
        text = f"{name}: {kotlin_type(kind)}"
        args.append(f"{name}: Array<DoubleArray>? = null" if name == "correlation" else text)
    return f"fun {meth.name}({', '.join(args)}): {kotlin_type(meth.ret)}"


def render_function(meth: Method) -> str:
    """Return the Kotlin source of one wrapper function."""
    args, call = [], []
    for kind, name in meth.params:
        text = f"{name}: {kotlin_type(kind)}"
        if name == "correlation":
            text = f"{name}: Array<DoubleArray>? = null"
        args.append(text)
        call.append(name)
    extra = [f"@param {k} {v}" for k, v in meth.doc.params.items()]
    if meth.doc.ret:
        extra.append(f"@return {meth.doc.ret}")
    extra.append("@throws ConjunctionException when the C library rejects the input")
    note = [f"C function: {', '.join(meth.cnames)}."] if meth.cnames else []
    head = kdoc(meth.doc.summary, [*note, *extra])
    sig = f"fun {meth.name}({', '.join(args)}): {kotlin_type(meth.ret)} ="
    return f"{head}\n{sig} JavaConjunction.{meth.name}({', '.join(call)})\n"


def group_methods(methods: list[Method]) -> dict[str, list[Method]]:
    """Group the methods by name; keep the source order."""
    groups: dict[str, list[Method]] = {}
    for meth in methods:
        groups.setdefault(meth.name, []).append(meth)
    return groups


def render_conjunction(methods: list[Method]) -> str:
    """Return the text of Conjunction.kt."""
    out = [
        BANNER,
        '@file:Suppress("unused")\n',
        "package com.ricemath.conjunction.kotlin\n",
        f"import {JAVA_PACKAGE}.Conjunction as JavaConjunction\n",
    ]
    for group in group_methods(methods).values():
        out.extend(render_function(m) for m in wrapper_group(group))
    return "\n".join(out)


def public_types() -> list[str]:
    """Return the public type names of the Java package, except the native helpers."""
    names = []
    for path in sorted(JAVA.glob("*.java")):
        m = TYPE_RE.search(path.read_text())
        if m and m.group(1) not in ("Conjunction", "NativeLibrary"):
            names.append(m.group(1))
    return names


def render_types() -> str:
    """Return the text of Types.kt: names for the Java types and factory functions."""
    out = [BANNER, '@file:Suppress("unused")\n', "package com.ricemath.conjunction.kotlin\n"]
    for name in public_types():
        src = (JAVA / f"{name}.java").read_text()
        summary = parse_doc(doc_before(src, src.index("public "))).summary
        see = ["@see " + JAVA_PACKAGE + "." + name]
        out.extend((
            kdoc(summary or f"The Java type {name}.", see),
            f"typealias {name} = {JAVA_PACKAGE}.{name}\n",
        ))
    out.extend((
        kdoc("The kind of a conjunction error.", []),
        f"typealias ErrorKind = {JAVA_PACKAGE}.ConjunctionException.Kind\n",
        kdoc("A warning about one input of an uncertain result.", []),
        f"typealias Warning = {JAVA_PACKAGE}.UncertainResult.Warning\n",
    ))
    for name in public_types():
        out.extend(render_factory(name))
    return "\n".join(out)


def render_factory(name: str) -> list[str]:
    """Return the factory function with named arguments for one input record."""
    src = (JAVA / f"{name}.java").read_text()
    m = RECORD_RE.search(src)
    if not m or m.group(1) != name:
        return []
    fields = split_params(re.sub(r"\s+", " ", m.group(2)))
    if any(kind not in SCALARS for kind, _ in fields):
        return []
    doc = parse_doc(doc_before(src, m.start()))
    args = []
    for kind, fname in fields:
        text = f"{fname}: {kotlin_type(kind)}"
        if fname in DEFAULT_ZERO:
            text += " = 0.0" if kind == "double" else " = 0.0f"
        args.append(text)
    fn = name[0].lower() + name[1:]
    extra = [f"@param {k} {v}" for k, v in doc.params.items()]
    head = kdoc(f"Makes a {name} with named arguments.", extra)
    call = ", ".join(f for _, f in fields)
    return [f"{head}\nfun {fn}({', '.join(args)}): {name} = {name}({call})\n"]


def header_names() -> list[str]:
    """Return every C function name of the headers, sorted, with no duplicate."""
    found: set[str] = set()
    for rel in HEADERS:
        found.update(re.findall(r"\b(rm_conjunction_\w+)\s*\(", (ROOT / rel).read_text()))
    return sorted(found)


def tsv_reason(name: str) -> str:
    """Return the reason that the Java package has no call for a C function."""
    if name.endswith(("_ratio", "_i64")):
        return "the forms of this language come with its own task"
    if name.endswith(("_propagate", "_propagate_f32")):
        return "the Java package has no array form of this function"
    if name.endswith(("_u", "_f32_u")):
        return "the Java package calls the propagate form, not this native uncertain form"
    return "the Java package has no public method that calls this function"


def render_tsv(methods: list[Method]) -> tuple[str, list[str]]:
    """Return the text of the list of absent calls and the names in it."""
    covered = {c for m in methods for c in m.cnames}
    absent = [n for n in header_names() if n not in covered]
    text = "# function\treason (written by python3 -I tools/gen_kotlin.py)\n"
    text += "".join(f"{n}\t{tsv_reason(n)}\n" for n in absent)
    return text, absent


def camel(name: str) -> str:
    """Return the camel case form of a C name without prefix."""
    parts = name.removeprefix(PREFIX).removesuffix("_f32").split("_")
    return parts[0] + "".join(p.capitalize() for p in parts[1:])


def unit_of_result(meth: Method) -> str:
    """Return the text of the unit of a result."""
    kind = meth.ret
    if kind in RECORD_UNITS or kind.removesuffix("F32") in RECORD_UNITS:
        return RECORD_UNITS.get(kind, RECORD_UNITS.get(kind.removesuffix("F32"), "none"))
    for prefix, unit in RESULT_UNITS:
        if meth.name.startswith(prefix):
            return unit
    return "none"


def table_row(group: list[Method]) -> str:
    """Return one table line for the forms of one function."""
    meth = wrapper_group(group)[0]
    ins = []
    for kind, name in meth.params:
        if kind in RECORD_UNITS:
            unit = RECORD_UNITS[kind]
        elif kind.removesuffix("F32") in RECORD_UNITS:
            unit = RECORD_UNITS[kind.removesuffix("F32")]
        else:
            unit = SCALAR_UNITS.get(name, "none")
        ins.append(f"`{name}`: {kotlin_type(kind)} ({unit})")
    forms = ["Float and Double"] if any("F32" in m.ret or m.ret == "float" for m in group) else []
    if any(m.params and m.params[0][0] == "Measured" for m in group):
        forms.append("Measured")
    shown = " ".join(ins) if len(ins) < 2 else "; ".join(ins)
    note = f" Forms: {', '.join(forms)}." if forms else ""
    result = f"{kotlin_type(meth.ret)} ({unit_of_result(meth)})"
    return f"| `{meth.name}` | {shown or 'none'} | {result}.{note} |"


def render_table(methods: list[Method], absent: list[str]) -> str:
    """Return the function table, with one line for each function."""
    rows = ["| Function | Inputs (unit) | Result (unit) |", "| --- | --- | --- |"]
    groups = group_methods(methods)
    rows.extend(table_row(g) for g in groups.values())
    done = set()
    for name in absent:
        key = camel(name) + ("U" if name.endswith("_u") else "")
        if key in done:
            continue
        done.add(key)
        rows.append(f"| `{key}` | none | No Kotlin call: {tsv_reason(name)}. |")
    rows.extend(
        f"| `{camel(n)}` | none | No Kotlin call: the C library has no function for this call. |"
        for n in RUST_ONLY
    )
    return "\n".join(rows)


def render_sections(methods: list[Method]) -> str:
    """Return one section for each function that the Java page describes."""
    groups = group_methods(methods)
    rx = re.compile(r"^### `(\w+)`\n\n(\*\*In plain words:\*\*.*?)\n\n", re.DOTALL | re.MULTILINE)
    out = []
    for name, words in rx.findall(JAVA_PAGE.read_text()):
        if name not in groups:
            continue
        sigs = "\n".join(signature(m) for m in wrapper_group(groups[name]))
        out.append(f"### `{name}`\n\n{words}\n\n```kotlin\n{sigs}\n```\n")
    return "\n".join(out)


def page_text(table: str, sections: str) -> str:
    """Return the page text with the table and the sections between their markers."""
    text = PAGE.read_text()
    for begin, end, body in ((BEGIN, END, table), (SEC_BEGIN, SEC_END, sections)):
        start, stop = text.index(begin), text.index(end)
        text = text[: start + len(begin)] + "\n\n" + body + "\n\n" + text[stop:]
    return text


def outputs() -> dict[Path, str]:
    """Return every generated file with its text."""
    methods = parse_methods()
    tsv, absent = render_tsv(methods)
    return {
        OUT / "Conjunction.kt": render_conjunction(methods),
        OUT / "Types.kt": render_types(),
        TSV: tsv,
        PAGE: page_text(render_table(methods, absent), render_sections(methods)),
    }


def main(argv: list[str]) -> int:
    """Write the files, or with --check compare them."""
    check = "--check" in argv
    bad = 0
    for path, text in outputs().items():
        if check:
            if not path.exists() or path.read_text() != text:
                sys.stderr.write(f"differs from the generator: {path.relative_to(ROOT)}\n")
                bad = 1
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
    return bad


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
