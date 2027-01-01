# Exact numbers use integer fractions; cited marks measurements, exact-ok marks limits or tables.
"""Reject rounded decimal literals in the explicitly listed Rust source files."""

from __future__ import annotations

import re
import sys
from fractions import Fraction
from pathlib import Path

TOKEN = re.compile(
    r"0[xX][0-9a-fA-F_]+[a-zA-Z0-9_]*"
    r"|0[oO][0-7_]+[a-zA-Z0-9_]*|0[bB][01_]+[a-zA-Z0-9_]*"
    r"|[0-9][0-9_]*(?:\.(?![.a-zA-Z_])[0-9_]*)?"
    r"(?:[eE][+-]?[0-9_]+)?(?:[a-zA-Z][a-zA-Z0-9_]*)?"
    r"|[a-zA-Z_]\w*"
)
CHAR = re.compile(r"'(?:[^'\\\n]|\\(?:[nrt0\\'\"]|x[0-9a-fA-F]{2}|u\{[0-9a-fA-F_]+\}))'")
RAW = re.compile(r'(?:br|cr|r)(#*)"')
MARK = re.compile(r"^(cited|exact-ok)(-begin)?:(.*)$")


def block_end(text: str, start: int) -> int:
    """Find the end of a Rust block comment, including nested comments."""
    depth, pos = 1, start + 2
    while pos < len(text) and depth:
        pair = text[pos : pos + 2]
        if pair == "/*":
            depth += 1
            pos += 2
        elif pair == "*/":
            depth -= 1
            pos += 2
        else:
            pos += 1
    return pos


def string_end(text: str, start: int) -> int:
    """Find a quoted string's end while respecting escaped quotes."""
    pos = start + 1
    while pos < len(text):
        if text[pos] == '"':
            return pos + 1
        pos += 2 if text[pos] == "\\" else 1
    return len(text)


def hidden_end(text: str, pos: int) -> int:
    """Return the end of a non-code span, or its start for ordinary code."""
    if text.startswith("/*", pos):
        return block_end(text, pos)
    if text[pos] == '"':
        return string_end(text, pos)
    char = CHAR.match(text, pos)
    if char:
        return char.end()
    raw = RAW.match(text, pos)
    if raw and (pos == 0 or not (text[pos - 1].isalnum() or text[pos - 1] == "_")):
        closing = '"' + raw[1]
        end = text.find(closing, raw.end())
        return len(text) if end < 0 else end + len(closing)
    return pos


def code_lines(text: str) -> tuple[list[str], dict[int, str]]:
    """Mask strings and comments while preserving line and token positions."""
    code, comments = list(text), {}
    pos, line = 0, 1
    while pos < len(text):
        end = hidden_end(text, pos)
        if text.startswith("//", pos):
            end = text.find("\n", pos)
            if end < 0:
                end = len(text)
            comments[line] = text[pos + 2 : end].strip()
        if end == pos:
            line += text[pos] == "\n"
            pos += 1
            continue
        for offset in range(pos, end):
            if text[offset] == "\n":
                line += 1
            else:
                code[offset] = " "
        pos = end
    return "".join(code).splitlines(), comments


def line_marks(comment: str, active: set[str]) -> tuple[bool, bool]:
    """Apply block marks and return line exemption and empty-reason status."""
    for kind in ("cited", "exact-ok"):
        if comment == kind + "-end":
            active.discard(kind)
    mark = MARK.fullmatch(comment)
    if not mark:
        return bool(active), False
    kind, begin, reason = mark.groups()
    if not reason.strip():
        return bool(active), True
    if begin:
        active.add(kind)
    return True, False


def inexact_literals(code: str) -> list[str]:
    """Find decimal tokens whose reduced denominators are not powers of two."""
    refused = []
    for token in TOKEN.finditer(code):
        literal = token[0]
        if not literal[0].isdigit() or literal.lower().startswith(("0x", "0o", "0b")):
            continue
        if (
            token.start()
            and code[token.start() - 1] == "."
            and not code[: token.start()].endswith("..")
        ):
            continue
        decimal = re.fullmatch(
            r"([0-9][0-9_]*(?:\.[0-9_]*)?(?:[eE][+-]?[0-9_]+)?)(f32|f64)?",
            literal,
        )
        if not decimal:
            continue
        value, suffix = decimal.groups()
        if not suffix and not any(char in value for char in ".eE"):
            continue
        denominator = Fraction(value.replace("_", "")).denominator
        if denominator & (denominator - 1):
            refused.append(literal)
    return refused


def check_text(text: str, name: str) -> list[str]:
    """Return diagnostics for unmarked inexact decimal literals in Rust text."""
    lines, comments = code_lines(text)
    errors: list[str] = []
    active: set[str] = set()
    for line, code in enumerate(lines, 1):
        if code.strip() == "#[cfg(test)]":
            break
        exempt, empty = line_marks(comments.get(line, ""), active)
        if empty:
            errors.append(f"{name}:{line}: mark requires text after the colon")
        if not exempt:
            errors.extend(
                f"{name}:{line}: literal {literal} is not exact; use a fraction or mark"
                for literal in inexact_literals(code)
            )
    return errors


def self_test() -> None:
    """Exercise every required passing and failing form without reading the scope."""
    passing = (
        "1.0 / 3.0",
        "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
        "0.1; // cited: Smith 1990",
        "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
        "1e-18; // exact-ok: stop limit",
        "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
        "7; 0xFF; 0b1; 0o7; 1_000;",
        "pair.0 + pair.1.0; 1..2; 1.max(2); 3u8;",
        '"0.1"; // 0.1\n/* 0.1 /* 0.1 */ 0.1 */ r#"0.3"#;',
        "3f64 + 2_f32 + 1_000.5",
        "1.0;\n#[cfg(test)]\n0.3",
        "fn f<'a>(x: &'a f64) {}",
        "3usize + 4isize + 5u128 + 6i64",
        "1. + 2.f64_method() + 0..=3",
        "'0'; b'1'; '\\n'; '\\x31'; '\\u{0031}';",
        '"escaped \\" 0.1"; br##"0.1 " 0.3"##; cr"0.2";',
        '/* // cited: fake */ 0.5; "// exact-ok-begin: fake";',
        'r#"\n#[cfg(test)]\n0.3"#; 0.5;',
        "// exact-ok-begin: formula pi\n0.3\n0.4\n// exact-ok-end",
        "/* nested\n/* #[cfg(test)] */\n*/ 0.5;",
    )
    failing = (
        "0.3333333333333333",
        "0.1_f64",
        "0.1f32",
        "1e-7",
        "2.5e-3",
        "3.1_41",
        "1_000.1",
        "1.1e0",
        "0.1; // cited:",
        "0.1; // exact-ok:",
        "// cited-begin:",
        "// cited-begin: source\n0.1\n// cited-end\n0.1",
        "0.1; // note: cited: x",
        "// exact-ok-begin:",
        "// cited: ",
        "// exact-ok: ",
        "// cited-begin: \t",
        "// exact-ok-begin: pi\n0.1\n// exact-ok-end\n0.2",
        "/* #[cfg(test)] */\n0.1",
        '"// cited: fake"; 0.1;',
        "/* // cited-begin: fake */ 0.1;",
        "0..0.1",
        "0..=0.2",
        "0.1..0.3",
        "1.0e-3f64",
        "2e-3_f32",
        "1e-500",
    )
    for text in passing:
        assert not check_text(text, "sample.rs"), text
    for text in failing:
        assert check_text(text, "sample.rs"), text
    assert check_text("\n0.3333333333333333", "sample.rs") == [
        "sample.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark",
    ]
    assert check_text("fn f() {\n let x = 0.3333333333333333;\n}", "sample.rs") == [
        "sample.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark",
    ]
    assert not check_text("fn f() {\n let x = 1.0 / 3.0;\n}", "sample.rs")
    print("check_exact_numbers self-test: ok")


def main() -> int:
    """Check the scope relative to the repository root, or run in-memory tests."""
    if sys.argv[1:] == ["--self-test"]:
        self_test()
        return 0
    if sys.argv[1:]:
        print("usage: check_exact_numbers.py [--self-test]", file=sys.stderr)
        return 1
    root = Path(__file__).resolve().parent.parent
    try:
        paths = (root / "tools/exact_scope.txt").read_text(encoding="utf-8").splitlines()
        errors = []
        for name in filter(str.strip, paths):
            path = root / name
            if not path.is_file():
                errors.append(f"{name}: not a file")
                continue
            errors.extend(check_text(path.read_text(encoding="utf-8"), name))
    except OSError as error:
        print(f"check_exact_numbers: {error}", file=sys.stderr)
        return 1
    if errors:
        print("\n".join(errors), file=sys.stderr)
        return 1
    print("check_exact_numbers: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
