"""Write the Swift wrapper files, the replay table, the absent-call list and the page tables.

The tool reads the C headers. It writes:
  swift/Sources/RiceMathConjunction/Types.swift
  swift/Sources/RiceMathConjunction/Errors.swift
  swift/Sources/RiceMathConjunction/Conjunction.swift
  swift/tests/RiceMathConjunctionTests/ReplayTable.swift
  swift/not-in-this-package.tsv
  the function table and the function sections of swift/README.md, between marker comments.
With --check it writes nothing and exits 1 when a file differs.
"""

import re
import sys
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "swift/Sources/RiceMathConjunction"
REPLAY = ROOT / "swift/tests/RiceMathConjunctionTests/ReplayTable.swift"
TSV = ROOT / "swift/not-in-this-package.tsv"
PAGE = ROOT / "swift/README.md"
JAVA_PAGE = ROOT / "java/README.md"
HEADERS = (
    "capi/include/ricemath_conjunction.h",
    "capi/include/ricemath_conjunction_uncertain.h",
    "capi/include/ricemath_measured_types.h",
)
BEGIN = "<!-- BEGIN FUNCTION TABLE (python3 -I tools/gen_swift.py) -->"
END = "<!-- END FUNCTION TABLE -->"
SEC_BEGIN = "<!-- BEGIN FUNCTION SECTIONS (python3 -I tools/gen_swift.py) -->"
SEC_END = "<!-- END FUNCTION SECTIONS -->"
PREFIX = "rm_conjunction_"
BANNER = (
    "// DO NOT EDIT: written by python3 -I tools/gen_swift.py from the C headers.\n"
    "// A change goes in the generator or in the headers.\n\n"
)
SCALARS = {"double": "Double", "float": "Float", "uint64_t": "UInt64", "int32_t": "Int32"}
SPECIAL = ("error_kind", "error_kind_name", "version", "note_text")
RUST_ONLY = ("apsis_gap_batch", "encounter_duration_batch", "batch_kernel", "mahalanobis_3d_batch")
STRUCT_UNITS = {
    "State": "L and L/t",
    "Cov3": "L squared",
    "Encounter": "L and L squared",
    "Vec3": "unit of the input",
    "Measured": "unit of the plain input, and its standard deviation",
    "MeasuredEncounter": "L and L squared, each with a standard deviation",
}
SCALAR_UNITS = {
    "r": "L", "d": "L", "miss": "L", "speed": "L/t", "a1": "L", "a2": "L",
    "sxx": "L squared", "sxy": "L squared", "syy": "L squared", "lo": "unit of the variable",
    "hi": "unit of the variable", "centre": "unit of the variable",
    "half": "unit of the variable", "code": "none",
}
NO_C_REASON = "the C library has no function for this call"
ABSENT_REASON = (
    "the Swift package calls the measured form, a value with a standard deviation, "
    "not the array form"
)


@dataclass(frozen=True)
class Field:
    """One field of a C struct."""

    ctype: str
    name: str
    count: int


@dataclass(frozen=True)
class CStruct:
    """One C struct type."""

    cname: str
    fields: tuple[Field, ...]


@dataclass(frozen=True)
class Param:
    """One parameter of a C function."""

    ctype: str
    name: str
    ptr: bool


@dataclass(frozen=True)
class Proto:
    """One C function prototype."""

    name: str
    ret: str
    params: tuple[Param, ...]
    doc: str


def type_name(cname: str) -> str:
    """Return the Swift type name of a C type name."""
    base = cname.removeprefix(PREFIX) if cname.startswith(PREFIX) else cname.removeprefix("rm_")
    return "".join(p.capitalize() for p in base.split("_"))


def lower_camel(name: str) -> str:
    """Return the lower camel case form of a snake case name."""
    parts = name.split("_")
    return parts[0] + "".join(p.capitalize() for p in parts[1:])


def func_name(cname: str) -> str:
    """Return the Swift function name of a C function name."""
    base = cname.removeprefix(PREFIX).removesuffix("_u").removesuffix("_f32")
    return lower_camel(base)


def read_headers() -> str:
    """Return the text of the three headers."""
    return "\n".join((ROOT / h).read_text() for h in HEADERS)


def parse_structs(text: str) -> dict[str, CStruct]:
    """Return the C struct types of the headers, by C name."""
    found: dict[str, CStruct] = {}
    for body, cname in re.findall(r"typedef struct \{(.*?)\} (\w+);", text):
        if cname.endswith("error_detail"):
            continue
        fields = []
        for part in (p.strip() for p in body.split(";")):
            if not part:
                continue
            m = re.fullmatch(r"(\w+) (\w+)(?:\[(\d+)\])?", part)
            if m is None:
                message = f"cannot read field: {part}"
                raise SystemExit(message)
            fields.append(Field(m.group(1), m.group(2), int(m.group(3) or 0)))
        found[cname] = CStruct(cname, tuple(fields))
    return found


def parse_param(text: str) -> Param:
    """Return one parameter of a prototype."""
    m = re.fullmatch(r"(const )?(\w+)\s*(\*?)\s*(\w+)", text.strip())
    if m is None:
        message = f"cannot read parameter: {text}"
        raise SystemExit(message)
    return Param(m.group(2), m.group(4), bool(m.group(3)))


def parse_protos(text: str) -> list[Proto]:
    """Return every prototype of the headers, in header order."""
    rx = re.compile(
        r"(?:/\*\s*(?P<doc>[^*]*?)\s*\*/\s*)?"
        r"(?P<ret>int32_t|const char \*)\s*(?P<name>rm_conjunction_\w+)\((?P<args>[^)]*)\);",
    )
    protos = []
    for m in rx.finditer(text):
        args = m["args"].strip()
        params = () if args in ("void", "") else tuple(parse_param(a) for a in args.split(","))
        doc = " ".join((m["doc"] or "").split())
        protos.append(Proto(m["name"], m["ret"], params, doc))
    return protos


def swift_scalar(ctype: str) -> str:
    """Return the Swift type of a scalar C type, or of a struct."""
    return SCALARS.get(ctype) or type_name(ctype)


def field_type(f: Field) -> str:
    """Return the Swift type of a struct field."""
    base = swift_scalar(f.ctype)
    return f"SIMD3<{base}>" if f.count else base


def render_struct(s: CStruct) -> str:
    """Return the Swift text of one struct."""
    name = type_name(s.cname)
    lines = [f"public struct {name}: Sendable, Equatable {{"]
    lines += [f"    public var {lower_camel(f.name)}: {field_type(f)}" for f in s.fields]
    args = ", ".join(
        f"{lower_camel(f.name)}: {field_type(f)}" + (" = 0" if f.name == "std_dev" else "")
        for f in s.fields
    )
    lines.append(f"    public init({args}) {{")
    lines += [f"        self.{lower_camel(f.name)} = {lower_camel(f.name)}" for f in s.fields]
    lines += ["    }", f"    init(c: {s.cname}) {{"]
    for f in s.fields:
        n = lower_camel(f.name)
        if f.count:
            lines.append(f"        self.{n} = SIMD3(c.{f.name}.0, c.{f.name}.1, c.{f.name}.2)")
        elif f.ctype in SCALARS:
            lines.append(f"        self.{n} = c.{f.name}")
        else:
            lines.append(f"        self.{n} = {swift_scalar(f.ctype)}(c: c.{f.name})")
    lines += ["    }", f"    var cValue: {s.cname} {{", f"        var o = {s.cname}()"]
    for f in s.fields:
        n = lower_camel(f.name)
        if f.count:
            lines.append(f"        o.{f.name} = ({n}.x, {n}.y, {n}.z)")
        elif f.ctype in SCALARS:
            lines.append(f"        o.{f.name} = {n}")
        else:
            lines.append(f"        o.{f.name} = {n}.cValue")
    lines += ["        return o", "    }", "}", ""]
    return "\n".join(lines)


def render_types(structs: dict[str, CStruct]) -> str:
    """Return the text of Types.swift."""
    body = "\n".join(render_struct(s) for s in structs.values())
    return f"{BANNER}import CRiceMathConjunction\n\n{body}"


ERRORS_SWIFT = """import CRiceMathConjunction

/// The kind of an error that the C library reports.
public enum ErrorKind: Int32, Sendable {
    case invalidInput = 1
    case noValue = 2
    case noConvergence = 3
    case nullPointer = 4
    case panic = 5
    case unknownError = 6
    case unavailable = 7
}

/// An error from the C library: the kind, the argument, the name of the input and the reason.
public struct ConjunctionError: Error, Sendable, CustomStringConvertible {
    /// The kind of the error.
    public let kind: ErrorKind
    /// The raw status code of the C call.
    public let status: Int32
    /// The one-based position of the argument, or 0 when no argument is named.
    public let argument: Int
    /// The name of the input that the library names, or an empty text.
    public let field: String
    /// The reason in English.
    public let reason: String

    init(status: Int32, detail: rm_conjunction_error_detail) {
        var copy = detail
        self.status = status
        self.kind = ErrorKind(rawValue: status & 0xff) ?? .unknownError
        self.argument = Int(status >> 8)
        self.field = withUnsafeBytes(of: &copy.field) { ConjunctionError.text($0) }
        self.reason = withUnsafeBytes(of: &copy.reason) { ConjunctionError.text($0) }
    }

    private static func text(_ bytes: UnsafeRawBufferPointer) -> String {
        String(decoding: bytes.prefix(while: { $0 != 0 }), as: UTF8.self)
    }

    public var description: String {
        "\\(kind): \\(reason)" + (field.isEmpty ? "" : " (input \\(field))")
    }
}

/// Return the version text of the C library.
public func version() -> String {
    String(cString: rm_conjunction_version())
}

/// Return the error kind of a status code, or nil for a code that is not an error.
public func errorKind(_ code: Int32) -> ErrorKind? {
    ErrorKind(rawValue: rm_conjunction_error_kind(code))
}

/// Return the name of the error kind of a status code.
public func errorKindName(_ code: Int32) -> String {
    String(cString: rm_conjunction_error_kind_name(code))
}

/// Return the text of a note of a result with a standard deviation.
public func noteText(_ note: Int32) -> String {
    String(cString: rm_conjunction_note_text(note))
}
"""

MONTE_CARLO = """
/// Estimate the collision probability with the given normal samples.
public func pcMonteCarlo(
    _ relative: State{s}, covariance: [{t}], r: {t}, normals: [{t}], alpha: {t}
) throws -> MonteCarlo{s} {{
    var rel = relative.cValue
    var out = rm_conjunction_monte_carlo{f}()
    var detail = rm_conjunction_error_detail()
    let status = covariance.withUnsafeBufferPointer {{ cov in
        normals.withUnsafeBufferPointer {{ nor in
            rm_conjunction_pc_monte_carlo{f}(
                &rel, cov.baseAddress, r, nor.baseAddress, UInt64(nor.count), alpha, &out,
                &detail)
        }}
    }}
    if status != 0 {{ throw ConjunctionError(status: status, detail: detail) }}
    return MonteCarlo{s}(c: out)
}}
"""


def is_plain_wrapped(p: Proto) -> bool:
    """Return True when the generic wrapper writer handles this prototype."""
    base = p.name.removeprefix(PREFIX)
    if base in SPECIAL or base.startswith("pc_monte_carlo"):
        return False
    return not base.endswith(("_propagate", "_propagate_f32"))


def swift_params(p: Proto) -> list[tuple[str, str]]:
    """Return the Swift (name, type) of the inputs of a prototype."""
    return [(lower_camel(q.name), swift_scalar(q.ctype)) for q in p.params[:-2]]


def swift_result(p: Proto) -> str:
    """Return the Swift result type of a prototype."""
    return swift_scalar(p.params[-2].ctype)


def signature(p: Proto) -> str:
    """Return the Swift signature of a wrapped function."""
    args = ", ".join(f"_ {n}: {t}" for n, t in swift_params(p))
    return f"public func {func_name(p.name)}({args}) throws -> {swift_result(p)}"


def render_function(p: Proto) -> str:
    """Return the Swift text of one wrapped function."""
    setup, call = [], []
    for q in p.params[:-2]:
        n = lower_camel(q.name)
        if q.ptr:
            setup.append(f"    var {n}C = {n}.cValue")
            call.append(f"&{n}C")
        elif q.ctype in SCALARS:
            call.append(n)
        else:
            call.append(f"{n}.cValue")
    out = p.params[-2]
    if out.ctype in SCALARS:
        setup.append(f"    var out: {SCALARS[out.ctype]} = 0")
        ret = "out"
    else:
        setup.append(f"    var out = {out.ctype}()")
        ret = f"{type_name(out.ctype)}(c: out)"
    setup.append("    var detail = rm_conjunction_error_detail()")
    joined = ", ".join([*call, "&out", "&detail"])
    doc = p.doc[:1].upper() + p.doc[1:] if p.doc else func_name(p.name)
    return "\n".join([
        f"/// {doc}",
        f"{signature(p)} {{",
        *setup,
        f"    let status = {p.name}({joined})",
        "    if status != 0 { throw ConjunctionError(status: status, detail: detail) }",
        f"    return {ret}",
        "}",
        "",
    ])


def render_conjunction(protos: list[Proto]) -> str:
    """Return the text of Conjunction.swift."""
    parts = [f"{BANNER}import CRiceMathConjunction\n"]
    parts += [render_function(p) for p in protos if is_plain_wrapped(p)]
    for scalar, suffix, flag in (("Double", "", ""), ("Float", "F32", "_f32")):
        parts.append(MONTE_CARLO.format(t=scalar, s=suffix, f=flag))
    return "\n".join(parts)


def absent_protos(protos: list[Proto]) -> list[Proto]:
    """Return the prototypes that have no Swift call."""
    return [p for p in protos if not is_plain_wrapped(p) and "propagate" in p.name]


def render_tsv(protos: list[Proto]) -> str:
    """Return the text of the list of absent calls."""
    head = "# function\treason (written by python3 -I tools/gen_swift.py)\n"
    rows = [f"{p.name}\t{ABSENT_REASON}\n" for p in absent_protos(protos)]
    number_header = ROOT / "capi/include/ricemath_conjunction_numbers.h"
    number_names = re.findall(r"int32_t (rm_conjunction_\w+)\(", number_header.read_text())
    rows += [f"{name}\tthe forms of this language come with its own task\n"
             for name in number_names]
    return head + "".join(rows)


def numbers(stype: str, structs: dict[str, CStruct], counter: list[int], conv: str) -> str:
    """Return the Swift expression that builds a value from the number list `a`."""
    if stype in SCALARS.values():
        counter[0] += 1
        return f"{conv}(a[{counter[0] - 1}])"
    cname = next(c for c in structs if type_name(c) == stype)
    parts = []
    for f in structs[cname].fields:
        n = lower_camel(f.name)
        if f.count:
            items = ", ".join(numbers(swift_scalar(f.ctype), structs, counter, conv) for _ in "123")
            parts.append(f"{n}: SIMD3({items})")
        else:
            parts.append(f"{n}: {numbers(swift_scalar(f.ctype), structs, counter, conv)}")
    return f"{stype}({', '.join(parts)})"


def result_items(p: Proto, structs: dict[str, CStruct]) -> str:
    """Return the Swift dictionary literal that lists the numbers of a plain result."""
    out = p.params[-2]
    if out.ctype in SCALARS:
        return '["-": Double(o)]'
    items = []
    for f in structs[out.ctype].fields:
        n = lower_camel(f.name)
        if f.count:
            items += [f'"{f.name}_{c}": Double(o.{n}.{c})' for c in "xyz"]
        else:
            items.append(f'"{f.name}": Double(o.{n})')
    return "[" + ", ".join(items) + "]"


def replay_cases(protos: list[Proto], structs: dict[str, CStruct], *, narrow: bool) -> str:
    """Return the cases of the plain replay switch for one precision."""
    conv = "Float" if narrow else "Double"
    cases = []
    for p in protos:
        base = p.name.removeprefix(PREFIX)
        if not is_plain_wrapped(p) or base.endswith("_u") or base.endswith("_f32") != narrow:
            continue
        counter = [0]
        args = ", ".join(
            numbers(t, structs, counter, conv) for _, t in swift_params(p)
        )
        cases.append(
            f'    case "{base.removesuffix("_f32")}":\n'
            f"        let o = try {func_name(p.name)}({args})\n"
            f"        return {result_items(p, structs)}",
        )
    return "\n".join(cases)


def measured_numbers(stype: str, structs: dict[str, CStruct], counter: list[int]) -> str:
    """Return the Swift expression that builds a measured input from the lists `v` and `s`."""
    if stype == "Measured":
        counter[0] += 1
        i = counter[0] - 1
        return f"Measured(value: v[{i}], stdDev: s[{i}])"
    cname = next(c for c in structs if type_name(c) == stype)
    parts = [
        f"{lower_camel(f.name)}: {measured_numbers(swift_scalar(f.ctype), structs, counter)}"
        for f in structs[cname].fields
    ]
    return f"{stype}({', '.join(parts)})"


def measured_items(p: Proto, structs: dict[str, CStruct]) -> str:
    """Return the Swift dictionary literal of the parts of a measured result."""
    out = p.params[-2]
    if out.ctype == "rm_measured_out":
        return '["": [o.value, o.stdDev]]'
    items = [
        f'"{f.name}": [o.{lower_camel(f.name)}.value, o.{lower_camel(f.name)}.stdDev]'
        for f in structs[out.ctype].fields
    ]
    return "[" + ", ".join(items) + "]"


def measured_cases(protos: list[Proto], structs: dict[str, CStruct]) -> str:
    """Return the cases of the replay switch of the measured calls."""
    cases = []
    for p in protos:
        base = p.name.removeprefix(PREFIX)
        if not base.endswith("_u") or "_f32" in base:
            continue
        counter = [0]
        args = ", ".join(measured_numbers(t, structs, counter) for _, t in swift_params(p))
        cases.append(
            f'    case "{base.removesuffix("_u")}":\n'
            f"        let o = try {func_name(p.name)}({args})\n"
            f"        return {measured_items(p, structs)}",
        )
    return "\n".join(cases)


def render_replay(protos: list[Proto], structs: dict[str, CStruct]) -> str:
    """Return the text of ReplayTable.swift."""
    head = f"{BANNER}import RiceMathConjunction\n\n"
    head += "struct ReplayError: Error { let name: String }\n\n"
    out = [head]
    for title, narrow in (("replayDouble", False), ("replayFloat", True)):
        cases = replay_cases(protos, structs, narrow=narrow)
        out.append(
            f"func {title}(_ name: String, _ a: [Double]) throws -> [String: Double] {{\n"
            f"    switch name {{\n{cases}\n    default: throw ReplayError(name: name)\n"
            "    }\n}\n",
        )
    cases = measured_cases(protos, structs)
    out.append(
        "func replayMeasured(_ name: String, _ v: [Double], _ s: [Double]) throws"
        f" -> [String: [Double]] {{\n    switch name {{\n{cases}\n"
        "    default: throw ReplayError(name: name)\n    }\n}\n",
    )
    return "\n".join(out)


def unit_of(stype: str, name: str) -> str:
    """Return the unit text of one input."""
    plain = stype.removesuffix("F32")
    return STRUCT_UNITS.get(plain) or SCALAR_UNITS.get(name, "none")


def table_row(p: Proto, *, has_measured: bool) -> str:
    """Return one table line for the forms of one function."""
    ins = "; ".join(f"`{n}`: {t} ({unit_of(t, n)})" for n, t in swift_params(p)) or "none"
    unit = re.sub(r"\.$", "", p.doc) or "none"
    forms = "Double and Float"
    if has_measured:
        forms += ", and Measured with a standard deviation"
    return f"| `{func_name(p.name)}` | {ins} | {swift_result(p)} ({unit}). Forms: {forms}. |"


def render_table(protos: list[Proto]) -> str:
    """Return the function table, with one line for each function."""
    rows = ["| Function | Inputs (unit) | Result (unit) |", "| --- | --- | --- |"]
    measured = {func_name(p.name) for p in protos if p.name.endswith("_u")}
    seen: set[str] = set()
    for p in protos:
        if not is_plain_wrapped(p) or p.name.endswith(("_f32", "_u")):
            continue
        seen.add(func_name(p.name))
        rows.append(table_row(p, has_measured=func_name(p.name) in measured))
    rows.append(
        "| `pcMonteCarlo` | `relative`: State (L and L/t); `covariance`: [Double] (L squared); "
        "`r`: Double (L); `normals`: [Double] (none); `alpha`: Double (none) | "
        "MonteCarlo (counts and none). Forms: Double and Float. |",
    )
    rows += [
        "| `version` | none | String (none). |",
        "| `errorKind` | `code`: Int32 (none) | ErrorKind (none). |",
        "| `errorKindName` | `code`: Int32 (none) | String (none). |",
        "| `noteText` | `note`: Int32 (none) | String (none). |",
    ]
    done: set[str] = set()
    for p in absent_protos(protos):
        key = func_name(p.name.removesuffix("_f32")) + "Propagate"
        if key not in done:
            done.add(key)
            rows.append(f"| `{key}` | none | No Swift call: {ABSENT_REASON}. |")
    rows += [
        f"| `{lower_camel(n)}` | none | No Swift call: {NO_C_REASON}. |"
        for n in RUST_ONLY
    ]
    return "\n".join(rows)


def render_sections(protos: list[Proto]) -> str:
    """Return one section for each function that the Java page describes."""
    groups: dict[str, list[Proto]] = {}
    for p in protos:
        if is_plain_wrapped(p) and not p.name.endswith("_u"):
            groups.setdefault(func_name(p.name), []).append(p)
    rx = re.compile(r"^### `(\w+)`\n\n(\*\*In plain words:\*\*.*?)\n\n", re.DOTALL | re.MULTILINE)
    out = []
    for name, words in rx.findall(JAVA_PAGE.read_text()):
        if name in groups:
            sigs = "\n".join(signature(p) for p in groups[name])
            out.append(f"### `{name}`\n\n{words}\n\n```swift\n{sigs}\n```\n")
    return "\n".join(out)


def fill_page(table: str, sections: str) -> str:
    """Return the Swift page with the generated blocks put between their markers."""
    text = PAGE.read_text()
    marks = ((BEGIN, END, table), (SEC_BEGIN, SEC_END, sections))
    for begin, end, body in marks:
        head = text[: text.index(begin) + len(begin)]
        text = head + "\n\n" + body + "\n\n" + text[text.index(end) :]
    return text


def outputs() -> dict[Path, str]:
    """Return every generated file with its text."""
    text = read_headers()
    structs, protos = parse_structs(text), parse_protos(text)
    return {
        OUT / "Types.swift": render_types(structs),
        OUT / "Errors.swift": BANNER + ERRORS_SWIFT,
        OUT / "Conjunction.swift": render_conjunction(protos),
        REPLAY: render_replay(protos, structs),
        TSV: render_tsv(protos),
        PAGE: fill_page(render_table(protos), render_sections(protos)),
    }


def main(argv: list[str]) -> int:
    """Write the generated files, or with --check count the files that differ."""
    files = outputs()
    if "--check" not in argv:
        for path, text in files.items():
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
        return 0
    stale = [p for p, t in files.items() if not p.exists() or p.read_text() != t]
    for path in stale:
        sys.stderr.write(f"differs from the generator: {path.relative_to(ROOT)}\n")
    return 1 if stale else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
