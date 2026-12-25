"""Generate MATLAB wrappers and typed MEX adapters from the public C header."""

import argparse
import difflib
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DEST = ROOT / "matlab/generated"
PREFIX = "rm_conjunction_"
COPYRIGHT = "% Copyright (c) 2026 Kevin J. Rice\n"

def adapter(name: str, inputs: list[str], output: str,
            structs: dict[str, list[tuple[str, str]]], *, suffix: str) -> str:
    """Build one precision-specific adapter without layout casts."""
    cast = "(float)" if suffix else ""
    fields = structs.get(output, [("value", "")])
    statements, arguments, offset = [], [], 0
    for index, param in enumerate(inputs):
        kind = param.replace("const ", "").replace("*", "").rsplit(" ", 1)[0]
        if kind in structs:
            values = []
            for _, length in structs[kind]:
                parts = [f"{cast}a[{offset + j}]" for j in range(int(length or 1))]
                offset += len(parts)
                values.append("{" + ", ".join(parts) + "}" if length else parts[0])
            statements.append(f"    {kind}{suffix} v{index} = {{" + ", ".join(values) + "};")
            arguments.append(f"&v{index}")
        else:
            arguments.append(f"{cast}a[{offset}]")
            offset += 1
    result_type = output + suffix if output in structs else ("float" if suffix else "double")
    statements.append(f"    {result_type} out = {{0}};")
    arguments.extend(["&out", "detail"])
    statements.append(f"    int32_t code = {PREFIX}{name}{suffix}({', '.join(arguments)});")
    offset = 0
    for field, length in fields:
        for index in range(int(length or 1)):
            value = f"out.{field}" if output in structs else "out"
            value += f"[{index}]" if length else ""
            statements.append(f"    b[{offset}] = {'(double)' if suffix else ''}{value};")
            offset += 1
    signature = f"static int32_t call_{name}{suffix}(const double *a, double *b, "
    return (signature + "rm_conjunction_error_detail *detail)\n{\n" +
            "\n".join(statements) + "\n    return code;\n}\n")

def flat_names(members: list[tuple[str, str]], prefix: str) -> list[str]:
    """Return one name per number of a C struct (or one scalar), arrays numbered from 1."""
    names = []
    for field, length in members:
        base = "_".join(part for part in (prefix, field) if part)
        names += [f"{base}{i + 1}" for i in range(int(length))] if length else [base]
    return names

def propagate_rows(structs: dict[str, list[tuple[str, str]]]) -> dict[str, str]:
    """Return one table row per propagation call of the uncertain C header."""
    header = (ROOT / "capi/include/ricemath_conjunction_uncertain.h").read_text()
    plain = (ROOT / "capi/include/ricemath_conjunction.h").read_text()
    outputs, derived = {}, {}
    for name, signature in re.findall(r"int32_t rm_conjunction_(\w+)\(([^;]+)\);", plain):
        params = signature.split(", ")
        if len(params) < 2:
            continue
        kind = params[-2].rsplit(" ", 1)[0].rstrip(" *")
        outputs[name] = flat_names(structs.get(kind, [("value", "")]), "")
        labels = []
        for param in params[:-2]:
            ikind, arg = param.replace("const ", "").replace("*", "").rsplit(" ", 1)
            labels += flat_names(structs.get(ikind, [("", "")]), arg)
        derived[name] = labels
    rows = {}
    pattern = (r"/\* [^\n]*?, inputs? ([\w ]+)\. (\d+) inputs?, (\d+) outputs?\. \*/\n"
               r"int32_t rm_conjunction_(\w+)_propagate\(")
    for comment, inputs, count, name in re.findall(pattern, header):
        # State, covariance and vector inputs: the names come from the C types.
        labels = comment if len(comment.split()) == int(inputs) else " ".join(derived[name])
        assert len(labels.split()) == int(inputs), name
        assert len(outputs[name]) == int(count), name
        rows[name] = (f'    {{"{name}", {inputs}, {count}, rm_conjunction_{name}_propagate, '
                      f'rm_conjunction_{name}_propagate_f32, "{labels}", '
                      f'"{" ".join(outputs[name])}"}},')
    return rows

def generate() -> tuple[dict[str, str], list[str]]:
    """Return generated relative paths and contents, with bound function names."""
    header = (ROOT / "capi/include/ricemath_conjunction.h").read_text()
    structs = {}
    for body, name in re.findall(r"typedef struct \{ ([^}]+) \} (\w+);", header):
        if "double" in body:
            structs[name] = re.findall(r"double (\w+)(?:\[(\d+)\])?;", body)
    files, adapters, rows, names = {}, [], [], []
    propagate = propagate_rows(structs)
    declarations = re.findall(r"/\* ([^*]+) \*/\nint32_t rm_conjunction_(\w+)\(([^;]+)\);", header)
    for description, name, signature in declarations:
        params = signature.split(", ")
        inputs, output = params[:-2], params[-2].rsplit(" ", 1)[0].rstrip(" *")
        fields = structs.get(output, [("value", "")])
        counts, help_inputs = [], []
        for param in inputs:
            kind, arg = param.replace("const ", "").replace("*", "").rsplit(" ", 1)
            members = structs.get(kind, [(arg, "")])
            counts.append(sum(int(n or 1) for _, n in members))
            layout = ", ".join(f"{f}[{n}]" if n else f for f, n in members)
            help_inputs.append(f"%   {arg}: real array; packed leading rows [{layout}].")
        adapters.extend(adapter(name, inputs, output, structs, suffix=s) for s in ("", "_f32"))
        field_names = ", ".join(f'"{field}"' for field, _ in fields)
        lengths = ", ".join(length or "1" for _, length in fields)
        rows.append(f'    {{"{name}", {sum(counts)}, call_{name}, call_{name}_f32, '
            f"{{{field_names}}}, {{{lengths}}}, {len(fields)}, {int(output in structs)}}},")
        names.append(name)
        usage = ", ".join(p.replace("*", "").rsplit(" ", 1)[1] for p in inputs)
        measured = ("%   Measured: a scalar struct with fields value and std_dev may replace any\n"
                    "%   number; the result is a struct with value, std_dev and gradient.\n"
                    if name in propagate else "")
        files[f"+ricemath/+conjunction/{name}.m"] = (
            f"function varargout = {name}(varargin)\n% {name.upper()} {description.strip()}\n"
            f"%   result = ricemath.conjunction.{name}({usage})\n" + "\n".join(help_inputs)
            + "\n%   Units: lengths L, times t, velocity L/t, covariance L^2; angles radians.\n"
            "%   Output: real array or struct with C field names; single inputs give single.\n"
            "%   [result, err] returns C failures as details, or err = [] on success.\n"
            "%   Errors: ricemath:conjunction:<C kind name>; bad shapes are invalid_input.\n"
            + measured + COPYRIGHT + "    [varargout{1:max(1, nargout)}] = "
            f"ricemath_conjunction_call('{name}', "
            f"[{', '.join(map(str, counts))}], varargin{{:}});\nend\n"
        )
    names.append("pc_monte_carlo")
    rows.append('    {"pc_monte_carlo", 0, NULL, NULL, {"hits", "samples", "pc", "lo", "hi"}, '
                '{1, 1, 1, 1, 1}, 5, 1},')
    files["+ricemath/+conjunction/pc_monte_carlo.m"] = (
        "function varargout = pc_monte_carlo(varargin)\n"
        "% PC_MONTE_CARLO Collision probability from caller-supplied draws.\n"
        "%   Relative state L and L/t; covariance: 36 row-major entries ordered\n"
        "%   rx ry rz vx vy vz, blocks L^2, L^2/t and L^2/t^2. Radius uses L.\n"
        "%   Normals: dimensionless standard normals, six per sample; alpha in (0,1).\n"
        "%   Result: integer hits, samples; dimensionless pc, lo and hi.\n"
        "%   Coverage needs independent draws. No RNG or covariance jitter.\n"
        "%   Errors: invalid_input names relative, covariance, r, normals or alpha;\n"
        "%   no_value means unrepresentable arithmetic; bad shapes are invalid_input.\n"
        + COPYRIGHT + "    [varargout{1:max(1, nargout)}] = ricemath_conjunction_call( ...\n"
        "        'pc_monte_carlo', [6, 36, 1, -1, 1], varargin{:});\nend\n"
    )
    files["+ricemath/+conjunction/version.m"] = ("function result = version()\n"
        "% VERSION Return the C library version string.\n"
        + COPYRIGHT + "    result = ricemath_conjunction_mex('version');\nend\n")
    files["ricemath_conjunction_mex_table.h"] = (
        "/* Generated by tools/matlab/gen_mex.py; do not edit. */\n" + "\n".join(adapters) +
        "\nstatic const Binding bindings[] = {\n" + "\n".join(rows) + "\n};\n"
        "\nstatic const Propagation propagations[] = {\n" +
        "\n".join(propagate.values()) + "\n};\n")
    files["miss_hit.cfg"] = "enable: false\n"
    return files, names

def main() -> int:
    """Write generated files, check exact contents, or list bound names."""
    parser = argparse.ArgumentParser(description=__doc__)
    group = parser.add_mutually_exclusive_group()
    group.add_argument("--check", action="store_true")
    group.add_argument("--list", action="store_true")
    args = parser.parse_args()
    files, names = generate()
    if args.list:
        print("\n".join(names))
        return 0
    stale = {str(p.relative_to(DEST)) for p in DEST.rglob("*") if p.is_file()} - files.keys()
    failed = bool(stale)
    for name in sorted(files.keys() | stale):
        path = DEST / name
        actual = path.read_text() if path.exists() else ""
        expected = files.get(name, "")
        if args.check:
            failed |= actual != expected
            if actual != expected or name in stale:
                diff = difflib.unified_diff(actual.splitlines(keepends=True),
                    expected.splitlines(keepends=True), fromfile=name, tofile=name + " (generated)")
                print("".join(diff))
                print(f"generated file differs: {name}")
        else:
            if name in stale:
                parser.error(f"stale generated file: {name}; remove it explicitly")
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(expected)
    return int(failed) if args.check else 0

if __name__ == "__main__":
    raise SystemExit(main())
