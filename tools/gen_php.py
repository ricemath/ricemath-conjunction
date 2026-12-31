"""Generate the PHP package files from the C headers.

Writes php/src/declarations.h, php/src/Types.php, php/src/Conjunction.php and the generated
blocks of php/README.md. With --check, change nothing and fail when a file is not current.
"""

import argparse
import re
import sys
from dataclasses import dataclass
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from check_pages import root_functions
from gen_java_uncertain import camel

ROOT = Path(__file__).resolve().parent.parent
INCLUDE = ROOT / "capi/include"
HEADERS = (
    "ricemath_measured_types.h",
    "ricemath_conjunction.h",
    "ricemath_conjunction_uncertain.h",
)
PREFIX = "rm_conjunction_"
NS = "RiceMath\\Conjunction"
BEGIN_TABLE = "<!-- php-table:begin -->"
END_TABLE = "<!-- php-table:end -->"
BEGIN_SECTIONS = "<!-- php-sections:begin -->"
END_SECTIONS = "<!-- php-sections:end -->"
NOTICE = "DO NOT EDIT. Made by python3 -I tools/gen_php.py from the C headers."
SKIP_STRUCTS = ("rm_conjunction_error_detail",)
# Sizes of array arguments that have no length argument.
ARRAY_SIZES = {"covariance": 36}
UNITS = {
    "s": "L, L/t",
    "s1": "L, L/t",
    "s2": "L, L/t",
    "relative": "L, L/t",
    "c": "L^2",
    "c1": "L^2",
    "c2": "L^2",
    "c1_rtn": "L^2",
    "c2_rtn": "L^2",
    "covariance": "L^2",
    "e": "L, L^2",
    "r": "L",
    "r1": "L",
    "r2": "L",
    "dr": "L",
    "dv": "L/t",
    "axes": "L",
    "a1": "L",
    "a2": "L",
    "miss": "L",
    "speed": "L/t",
    "sxx": "L^2",
    "sxy": "L^2",
    "syy": "L^2",
}
FUNCTION_UNITS = {
    "encounter_duration:d": "L",
    "pc_small_radius:r": "L",
    "pc_foster:r": "L",
}
PARAM_RE = re.compile(r"^(?P<const>const\s+)?(?P<base>[\w ]+?)\s*(?P<ptr>\*)?\s*(?P<name>\w+)$")
FUNC_RE = re.compile(
    r"(?:/\*\s*(?P<doc>[^*]*?)\s*\*/\s*)?"
    r"(?P<ret>int32_t|const char \*)\s*(?P<name>rm_conjunction_\w+)\((?P<args>[^)]*)\);"
)
STRUCT_RE = re.compile(r"typedef struct \{(?P<body>[^}]*)\} (?P<name>\w+);")


@dataclass(frozen=True)
class Param:
    """One parameter of a C function."""

    base: str
    name: str
    const: bool
    ptr: bool


@dataclass(frozen=True)
class Func:
    """One C function."""

    name: str
    ret: str
    params: tuple[Param, ...]
    doc: str


@dataclass(frozen=True)
class Struct:
    """One C struct: fields are (type, name, array length or 0)."""

    name: str
    fields: tuple[tuple[str, str, int], ...]


def pascal(text: str) -> str:
    """Return the upper camel case form of a snake case name."""
    return "".join(p[:1].upper() + p[1:] for p in text.split("_"))


def read_headers() -> list[str]:
    """Return the text of the three headers, in a fixed order."""
    return [(INCLUDE / name).read_text() for name in HEADERS]


def parse_structs(texts: list[str]) -> list[Struct]:
    """Return each struct one time, in order of first use."""
    seen: dict[str, Struct] = {}
    for text in texts:
        for match in STRUCT_RE.finditer(text):
            fields = []
            for part in match.group("body").split(";"):
                item = part.strip()
                if not item:
                    continue
                field = re.match(r"^(\w+) (\w+)(?:\[(\d+)\])?$", item)
                if field is None:
                    message = f"cannot read struct field: {item}"
                    raise ValueError(message)
                fields.append((field.group(1), field.group(2), int(field.group(3) or 0)))
            seen.setdefault(match.group("name"), Struct(match.group("name"), tuple(fields)))
    return list(seen.values())


def parse_param(text: str) -> Param | None:
    """Return one parameter, or None for `void`."""
    if text.strip() == "void":
        return None
    match = PARAM_RE.match(text.strip())
    if match is None:
        message = f"cannot read parameter: {text}"
        raise ValueError(message)
    base = match.group("base").strip()
    return Param(base, match.group("name"), bool(match.group("const")), bool(match.group("ptr")))


def parse_funcs(texts: list[str]) -> list[Func]:
    """Return each function one time, in order of first use."""
    seen: dict[str, Func] = {}
    for text in texts:
        for match in FUNC_RE.finditer(text):
            params = tuple(p for p in (parse_param(a) for a in match.group("args").split(",")) if p)
            doc = " ".join((match.group("doc") or "").split())
            func = Func(match.group("name"), match.group("ret"), params, doc)
            seen.setdefault(func.name, func)
    for name, func in list(seen.items()):
        base = seen.get(name.removesuffix("_f32"))
        if name.endswith("_f32") and not func.doc and base is not None:
            seen[name] = Func(name, func.ret, func.params, base.doc)
    return list(seen.values())


def c_param(param: Param) -> str:
    """Return the C text of a parameter."""
    star = " *" if param.ptr else " "
    return ("const " if param.const else "") + param.base + star + param.name


def declarations(structs: list[Struct], funcs: list[Func]) -> str:
    """Return the text of declarations.h."""
    lines = [f"/* {NOTICE} */", ""]
    for struct in structs:
        body = " ".join(f"{t} {n}{f'[{c}]' if c else ''};" for t, n, c in struct.fields)
        lines.append(f"typedef struct {{ {body} }} {struct.name};")
    for func in funcs:
        args = ", ".join(c_param(p) for p in func.params) or "void"
        lines.append(f"{func.ret} {func.name}({args});")
    return "\n".join(lines) + "\n"


def class_name(cname: str) -> str:
    """Return the PHP class name of a C struct name."""
    stem = cname.removesuffix("_f32")
    return pascal(stem.removeprefix(PREFIX).removeprefix("rm_"))


def php_type(base: str) -> str:
    """Return the PHP type of a C scalar base type."""
    return "float" if base in ("double", "float") else "int"


def types_php(structs: list[Struct]) -> str:
    """Return the text of Types.php: one readonly class for each struct."""
    out = [
        "<?php",
        "",
        f"// {NOTICE}",
        "",
        "declare(strict_types=1);",
        "",
        f"namespace {NS};",
    ]
    names = {s.name for s in structs}
    for struct in structs:
        if struct.name in SKIP_STRUCTS or struct.name.endswith("_f32"):
            continue
        if struct.name + "_f32" not in names:
            message = f"no float form for {struct.name}"
            raise ValueError(message)
        out += class_text(struct)
    return "\n".join(out) + "\n"


def class_text(struct: Struct) -> list[str]:
    """Return the lines of one value class."""
    args, fields, shape = [], [], []
    for ctype, name, count in struct.fields:
        prop = camel(name)
        if count:
            args.append(f"        /** @var list<float> */\n        public array ${prop},")
            shape.append(f"'{name}' => {count}")
        elif ctype.startswith("rm_"):
            args.append(f"        public {class_name(ctype)} ${prop},")
            shape.append(f"'{name}' => {class_name(ctype)}::class")
        else:
            args.append(f"        public {php_type(ctype)} ${prop},")
        fields.append(f"'{name}' => '{prop}'")
    return [
        "",
        f"/** The C struct {struct.name}. */",
        f"final readonly class {class_name(struct.name)}",
        "{",
        f"    public const CTYPE = '{struct.name}';",
        f"    public const FIELDS = [{', '.join(fields)}];",
        f"    public const SHAPE = [{', '.join(shape)}];",
        "",
        "    public function __construct(",
        *args,
        "    ) {",
        "    }",
        "}",
    ]


def php_name(cname: str) -> str:
    """Return the PHP method name of a C function name."""
    return camel(cname.removeprefix(PREFIX))


def param_decl(param: Param) -> tuple[str, str]:
    """Return the PHP type and the call expression of a plain parameter."""
    if param.ptr and param.base in ("double", "float"):
        size = ARRAY_SIZES.get(param.name)
        if size is None:
            return "array", f"${param.name}"
        return "array", f"Marshal::exact(${param.name}, {size}, '{param.name}')"
    if param.ptr:
        return class_name(param.base), f"${param.name}"
    if param.base.startswith("rm_"):
        return class_name(param.base), f"Marshal::byValue(${param.name})"
    return php_type(param.base), f"${param.name}"


def plain_method(func: Func) -> str:
    """Return the PHP method of a plain function with an output pointer."""
    narrow = "_f32" in func.name
    inputs = func.params[:-2]
    out = func.params[-2]
    skip = {p.name + "_len" for p in inputs}
    call = [f"count(${p.name[:-4]})" if p.name in skip else param_decl(p)[1] for p in inputs]
    out_type = "float" if not out.base.startswith("rm_") else class_name(out.base)
    out_arg = "'float'" if out_type == "float" else f"{out_type}::class"
    name = php_name(func.name)
    flag = "true" if narrow else "false"
    doc = func.doc[:1].upper() + func.doc[1:] if func.doc else name
    decl_text = ", ".join(f"{param_decl(p)[0]} ${p.name}" for p in inputs if p.name not in skip)
    return "\n".join(
        [
            f"    /** {doc} */",
            f"    public static function {name}({decl_text}): {out_type}",
            "    {",
            f"        return Marshal::call('{func.name}', {flag}, [{', '.join(call)}], {out_arg});",
            "    }",
            "",
        ]
    )


def propagate_method(func: Func, sizes: dict[str, tuple[int, int]]) -> str:
    """Return the PHP method of a `_propagate` function."""
    narrow = func.name.endswith("_f32")
    base = func.name.removesuffix("_f32")
    inputs, outputs = sizes[base]
    name = php_name(base) + ("F32" if narrow else "")
    flag = "true" if narrow else "false"
    doc = func.doc or "Propagate."
    sig = "array $value, array $stdDev, ?array $correlation = null"
    return "\n".join(
        [
            f"    /** {doc.split(', inputs')[0]} with a standard deviation. */",
            f"    public static function {name}({sig}): Propagated",
            "    {",
            (
                f"        return Marshal::propagate('{func.name}', {flag}, $value, $stdDev, "
                f"$correlation, {inputs}, {outputs});"
            ),
            "    }",
            "",
        ]
    )


def simple_method(func: Func) -> str:
    """Return the PHP method of a function with no output pointer (version, error_kind)."""
    name = php_name(func.name)
    args = ", ".join(f"int ${p.name}" for p in func.params)
    use = ", ".join(f"${p.name}" for p in func.params)
    body = f"return Loader::ffi()->{func.name}({use});"
    kind = "int" if func.ret == "int32_t" else "string"
    return "\n".join(
        [
            f"    /** Return {func.name.removeprefix(PREFIX).replace('_', ' ')}. */",
            f"    public static function {name}({args}): {kind}",
            "    {",
            f"        {body}",
            "    }",
            "",
        ]
    )


def sizes_of(funcs: list[Func]) -> dict[str, tuple[int, int]]:
    """Return (inputs, outputs) of each propagate function, from its header comment."""
    found = {}
    for func in funcs:
        match = re.search(r"(\d+) inputs, (\d+) outputs", func.doc)
        if func.name.endswith("_propagate") and match:
            found[func.name] = (int(match.group(1)), int(match.group(2)))
    return found


def is_propagate(func: Func) -> bool:
    """Tell if a function is a `_propagate` form."""
    return func.name.removesuffix("_f32").endswith("_propagate")


def conjunction_php(funcs: list[Func]) -> str:
    """Return the text of Conjunction.php."""
    sizes = sizes_of(funcs)
    body = []
    for func in funcs:
        if is_propagate(func):
            body.append(propagate_method(func, sizes))
        elif func.params and func.params[-1].base == "rm_conjunction_error_detail":
            body.append(plain_method(func))
        else:
            body.append(simple_method(func))
    head = [
        "<?php",
        "",
        f"// {NOTICE}",
        "",
        "declare(strict_types=1);",
        "",
        f"namespace {NS};",
        "",
        "/** One static method for each function of the C library. */",
        "final class Conjunction",
        "{",
    ]
    return "\n".join(head) + "\n" + "\n".join(body).rstrip("\n") + "\n}\n"


def rust_functions() -> list[str]:
    """Return handwritten public functions, excluding generated number forms."""
    return root_functions(ROOT)


def plain_words() -> dict[str, str]:
    """Return the plain words of each function of docs/pages/functions.md (key without `_`)."""
    text = (ROOT / "docs/pages/functions.md").read_text()
    parts = re.split(r"^(#{2,3}) (.*)$", text, flags=re.MULTILINE)
    words = {}
    for i in range(1, len(parts) - 2, 3):
        if parts[i] != "###":
            continue
        found = re.search(
            r"\*\*In plain words:\*\*[ \t]*\n?(.+?)(?:\n\s*\n|\Z)", parts[i + 2], re.DOTALL
        )
        if found:
            for token in re.findall(r"[A-Za-z_][A-Za-z0-9_]*", parts[i + 1]):
                words.setdefault(token.replace("_", "").lower(), found.group(1).strip())
    return words


def unit_of(function: str, param: Param) -> str:
    """Return the unit text of an input."""
    key = f"{function}:{param.name}"
    return FUNCTION_UNITS.get(key) or UNITS.get(param.name, "no unit")


def input_text(func: Func) -> str:
    """Return the inputs of a plain function with their units."""
    base = func.name.removeprefix(PREFIX)
    parts = []
    skip = {p.name + "_len" for p in func.params}
    for param in func.params[:-2]:
        if param.name in skip:
            continue
        if param.ptr and param.base in ("double", "float"):
            kind = "list of numbers"
        elif param.base.startswith("rm_"):
            kind = class_name(param.base)
        else:
            kind = "number"
        parts.append(f"`{param.name}`: {kind} ({unit_of(base, param)})")
    return "; ".join(parts) or "none"


def result_text(func: Func) -> str:
    """Return the result of a plain function with its unit."""
    out = func.params[-2]
    kind = class_name(out.base) if out.base.startswith("rm_") else "number"
    doc = func.doc.rstrip(".")
    return f"{kind}: {doc}"


def table(funcs: list[Func]) -> str:
    """Return the function table of the page, one line for each function."""
    names = {f.name for f in funcs}
    rows = [
        "| Function | Inputs and units | Result and unit | Other forms |",
        "| --- | --- | --- | --- |",
    ]
    for func in funcs:
        is_plain = (
            "_f32" not in func.name
            and not func.name.endswith("_u")
            and not is_propagate(func)
            and func.params
            and func.params[-1].base == "rm_conjunction_error_detail"
        )
        if not is_plain:
            continue
        forms = [f"`{php_name(func.name)}F32` (float)"]
        if func.name + "_u" in names:
            forms.append(
                f"`{php_name(func.name)}U` and `{php_name(func.name)}F32U` "
                "(inputs with a standard deviation)"
            )
        if func.name + "_propagate" in names:
            forms.append(
                f"`{php_name(func.name)}Propagate` and `{php_name(func.name)}PropagateF32` "
                "(lists in, standard deviation and note out)"
            )
        rows.append(
            f"| `{php_name(func.name)}` | {input_text(func)} | {result_text(func)} "
            f"| {'; '.join(forms)} |"
        )
    rows += [
        f"| `{php_name(f.name)}` | {', '.join(p.name for p in f.params)} | "
        f"{'text' if f.ret != 'int32_t' else 'number'} | none |"
        for f in funcs
        if not f.params or f.params[-1].base != "rm_conjunction_error_detail"
    ]
    plain = {f.name.removeprefix(PREFIX) for f in funcs}
    rows += [
        f"| `{camel(n)}` | the inputs of the single form | "
        "not in this package: call the single form in a loop | none |"
        for n in rust_functions()
        if n not in plain and n.endswith(("_batch", "_kernel"))
    ]
    return "\n".join(rows)


def sections(funcs: list[Func]) -> str:
    """Return the `###` sections of the page: the plain words of each Rust function."""
    words = plain_words()
    by_name = {f.name.removeprefix(PREFIX): f for f in funcs}
    out = []
    missing = []
    for name in rust_functions():
        func = by_name.get(name)
        if func is None:
            missing.append(name)
            continue
        text = words[name.replace("_", "")]
        out.append(f"### `{php_name(func.name)}`\n\n**In plain words:** {text}\n")
        out.extend((f"**Inputs:** {input_text(func)}\n", f"**Result:** {result_text(func)}\n"))
    out.append("Not in this language: " + ", ".join(missing) + ".\n")
    return "\n".join(out)


def replace_block(text: str, begin: str, end: str, block: str) -> str:
    """Return the text with the block between two marker lines replaced."""
    start = text.index(begin) + len(begin)
    stop = text.index(end)
    return text[:start] + "\n\n" + block.strip("\n") + "\n\n" + text[stop:]


def outputs() -> dict[Path, str]:
    """Return the new text of each generated file."""
    texts = read_headers()
    structs = parse_structs(texts)
    funcs = parse_funcs(texts)
    number_text = (INCLUDE / "ricemath_conjunction_numbers.h").read_text()
    number_funcs = parse_funcs([number_text])
    all_structs = parse_structs([*texts, number_text])
    all_funcs = [*funcs, *number_funcs]
    readme = ROOT / "php/README.md"
    page = readme.read_text()
    page = replace_block(page, BEGIN_TABLE, END_TABLE, table(funcs))
    page = replace_block(page, BEGIN_SECTIONS, END_SECTIONS, sections(funcs))
    absent = ROOT / "php/not-in-this-package.tsv"
    existing = [line for line in absent.read_text().splitlines()
                if not line.split("\t")[0].endswith(("_ratio", "_i64"))]
    missing = [f"{f.name}\tthe forms of this language come with its own task"
               for f in number_funcs]
    return {
        absent: "\n".join([*existing, *missing]) + "\n",
        ROOT / "php/src/declarations.h": declarations(all_structs, all_funcs),
        ROOT / "php/src/Types.php": types_php(structs),
        ROOT / "php/src/Conjunction.php": conjunction_php(funcs),
        readme: page,
    }


def main() -> int:
    """Write the generated files, or check them with --check."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="fail when a file is not current")
    args = parser.parse_args()
    stale = 0
    for path, text in outputs().items():
        if path.exists() and path.read_text() == text:
            continue
        if args.check:
            print(f"gen_php: {path.relative_to(ROOT)} is not current")
            stale = 1
        else:
            path.write_text(text)
    return stale


if __name__ == "__main__":
    sys.exit(main())
