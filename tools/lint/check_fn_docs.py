"""Require public function rustdoc sections, using only the standard library.

Run from anywhere: python3 -I tools/lint/check_fn_docs.py [--self-test].
Scan src/**/*.rs for unrestricted pub functions (including methods and qualified
functions). Restricted visibility is crate-internal. Read adjacent /// comments,
allowing attributes between comments and the item. Ignore headings in code fences.
Result return types require Errors as well as Usage, Examples and See also.
"""

from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
REQUIRED = ("Usage", "Examples", "See also")
TOKEN = re.compile(
    r'///[^\n]*|//[^\n]*|/\*|r(?P<hashes>\#*)".*?"(?P=hashes)'
    r'|"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\])\'|->|\w+|[^\s]',
    re.DOTALL,
)


def tokens_of(text: str) -> list[tuple[str, int]]:
    """Tokenize Rust, retaining doc comments and byte offsets for diagnostics."""
    tokens = []
    offset = 0
    while match := TOKEN.search(text, offset):
        lexeme = match.group()
        offset = match.end()
        if lexeme == "/*":
            depth = 1
            while depth and (boundary := re.search(r"/\*|\*/", text[offset:])):
                depth += 1 if boundary.group() == "/*" else -1
                offset += boundary.end()
            if depth:
                break
        elif (
            lexeme.startswith("///") and not lexeme.startswith("////")
        ) or not lexeme.startswith("//"):
            tokens.append((lexeme, match.start()))
    return tokens


def docs_before(tokens: list[tuple[str, int]], index: int) -> str:
    """Collect outer line docs, skipping balanced attributes on the same item."""
    docs = []
    index -= 1
    while index >= 0:
        lexeme = tokens[index][0]
        if lexeme.startswith("///"):
            docs.append(lexeme[3:].strip())
            index -= 1
        elif lexeme == "]":
            depth = 1
            index -= 1
            while index >= 0 and depth:
                lexeme = tokens[index][0]
                depth += (lexeme == "]") - (lexeme == "[")
                index -= 1
            if index < 0 or tokens[index][0] != "#":
                break
            index -= 1
        else:
            break
    return "\n".join(reversed(docs))


def headings_of(docs: str) -> set[str]:
    """Return level-one headings outside Markdown fenced code blocks."""
    headings = set()
    fence = ""
    for line in docs.splitlines():
        if marker := re.match(r"(`{3,}|~{3,})", line):
            if not fence:
                fence = marker[0]
            elif marker[0][0] == fence[0] and len(marker[0]) >= len(fence):
                fence = ""
        elif not fence and (heading := re.fullmatch(r"#\s+(.+?)(?:\s+#+)?", line)):
            headings.add(heading[1])
    return headings


def returns_result(tokens: list[tuple[str, int]], index: int) -> bool:
    """Find a direct Result return, including a qualified path, outside parameters."""
    depth = 0
    while index < len(tokens):
        lexeme = tokens[index][0]
        if lexeme in {"{", ";"} and depth == 0:
            return False
        if lexeme == "->" and depth == 0:
            index += 1
            path = []
            while index < len(tokens) and tokens[index][0] not in {"<", "{", ";", "where"}:
                path.append(tokens[index][0])
                index += 1
            return "".join(path).split("::")[-1] == "Result"
        depth += (lexeme in {"(", "[", "<"}) - (lexeme in {")", "]", ">"})
        index += 1
    return False


def check_source(text: str, path: str) -> tuple[int, list[str]]:
    """Return the public function count and file:line diagnostics for one source."""
    tokens = tokens_of(text)
    count = 0
    errors = []
    for index, (lexeme, offset) in enumerate(tokens):
        if lexeme != "pub":
            continue
        cursor = index + 1
        while cursor < len(tokens) and tokens[cursor][0] in {"const", "async", "unsafe"}:
            cursor += 1
        if cursor < len(tokens) and tokens[cursor][0] == "extern":
            cursor += 1
            if cursor < len(tokens) and tokens[cursor][0].startswith('"'):
                cursor += 1
        if cursor >= len(tokens) or tokens[cursor][0] != "fn":
            continue
        count += 1
        required = (*REQUIRED, "Errors") if returns_result(tokens, cursor + 1) else REQUIRED
        headings = headings_of(docs_before(tokens, index))
        missing = [f"# {section}" for section in required if section not in headings]
        if missing:
            name = tokens[cursor + 1][0]
            line = text.count("\n", 0, offset) + 1
            errors.append(f"{path}:{line}: {name}: missing {', '.join(missing)}")
    return count, errors


def self_test() -> None:
    """Exercise missing sections, visibility, attributes, signatures and false matches."""
    docs = "\n".join(f"/// # {section}" for section in REQUIRED) + "\n"
    complete = docs + "/// # Errors\n"
    for section in (*REQUIRED, "Errors"):
        source = complete.replace(f"/// # {section}\n", "") + "pub fn f() -> Result<(), E> {}"
        count, errors = check_source(source, "src/sample.rs")
        assert count == 1
        assert len(errors) == 1
        assert errors[0].endswith(f"missing # {section}")
        assert errors[0].startswith("src/sample.rs:4: f:")
    for signature in (
        "pub fn f() {}",
        "pub const fn f() -> u8 { 0 }",
        'pub unsafe extern "C" fn f() {}',
        "pub async fn f<T>(\nx: T,\n) -> core::result::Result<T, E>\nwhere T: Copy {}",
        "pub fn f(callback: fn() -> Result<(), E>) {}",
    ):
        assert check_source(complete + "#[must_use]\n#[cfg(any(a, b))]\n" + signature, "x") == (
            1, []
        )
    assert check_source(docs + "pub fn f() {}", "x") == (1, [])
    assert check_source("pub fn bare() {}", "x")[1] == [
        "x:1: bare: missing # Usage, # Examples, # See also"
    ]
    assert check_source(
        '// pub fn fake() {}\n/* nested /* pub fn fake() {} */ */\n'
        'const S: &str = r##"pub fn fake() {}"##;\n'
        'const T: &str = "pub fn fake() {}";\n'
        "pub(crate) fn internal() {}\npub(super) fn internal2() {}\nfn private() {}",
        "x",
    ) == (0, [])
    assert check_source(docs + "pub fn first() {}\npub fn second() {}", "x")[1] == [
        "x:5: second: missing # Usage, # Examples, # See also"
    ]
    assert check_source(
        "/// ```rust\n/// # Usage\n/// # Examples\n/// # See also\n/// ```\npub fn f() {}",
        "x",
    )[1]
    print("check_fn_docs self-test: ok")


def main() -> int:
    """Check every source file or run the checker regression cases."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    if parser.parse_args().self_test:
        self_test()
        return 0
    count = 0
    errors = []
    for path in sorted((ROOT / "src").rglob("*.rs")):
        # Number-form documentation is generated from the checked plain functions.
        if path.is_relative_to(ROOT / "src/generated"):
            continue
        found, faults = check_source(path.read_text(encoding="utf-8"), str(path.relative_to(ROOT)))
        count += found
        errors.extend(faults)
    for error in errors:
        print(f"check_fn_docs: {error}", file=sys.stderr)
    if errors:
        return 1
    print(f"check_fn_docs: {count} public functions, all sections present")
    return 0


if __name__ == "__main__":
    sys.exit(main())
