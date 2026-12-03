"""Check of lint standard v1 (standard library only).

Run from anywhere: python3 -I tools/lint/check_lints.py [--self-test]

R1 the root Cargo.toml holds the two [workspace.lints.*] tables exactly; every workspace
   Cargo.toml has `[lints]` `workspace = true` and no `[lints.*]` table; src/lib.rs has
   `#![forbid(unsafe_code)]`.
R2 tools/lint/clippy.toml, ruff.toml, clang-tidy.yaml and .cargo/config.toml equal the texts of
   the standard (blank and `#` lines ignored); the compilerOptions of tools/lint/tsconfig.lint.json
   are equal (JSON).
R3 no `allow(` lint attribute (also in cfg_attr) in .rs files; each `expect(` attribute has
   `reason = "`; no noqa comment in .py files.
R4 per file, the lint names in `#[expect(..)]` and `#![expect(..)]` (before `reason`) plus each
   NOLINT, NOLINTNEXTLINE, cppcheck-suppress and `//nolint:` marker, counted, equal
   tools/lint/baseline.txt (`<path> <count>` lines).
R5 tools/lint/ruff-baseline.toml holds only `extend = "ruff.toml"` and
   `[lint.extend-per-file-ignores]`; when ruff is on PATH, the (file, code) pairs of
   `ruff check --config tools/lint/ruff.toml` over the .py files of tools/ and tests/ equal its
   pairs; the ok line counts them with the baseline.txt total.
R6 --self-test: a temporary copy (no target/) passes, and fails after each of: `#[allow(dead_code)]`
   in src/lib.rs; pedantic set to "warn"; an unlisted `#[expect(clippy::unwrap_used, ...)]` in src.

Each fault prints `check_lints: <path>: <fault>` and the exit status is 1. Else the last line is
`lint standard v1: ok, <N> baseline exceptions`.
"""

from __future__ import annotations

import argparse
import asyncio
import json
import re
import shutil
import sys
import tempfile
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SKIP = {"target", ".git", "node_modules", "__pycache__"}
G = {"level": "deny", "priority": -1}
RUST = [
    ("rust_2018_idioms", G),
    ("missing_docs", "deny"),
    ("missing_debug_implementations", "deny"),
    ("unreachable_pub", "deny"),
    ("trivial_casts", "deny"),
    ("trivial_numeric_casts", "deny"),
    ("unused_qualifications", "deny"),
    ("unsafe_op_in_unsafe_fn", "deny"),
]
CLIPPY = [
    ("all", G),
    ("pedantic", G),
    ("many_single_char_names", "allow"),
    ("allow_attributes", "deny"),
    ("allow_attributes_without_reason", "deny"),
    ("cognitive_complexity", "deny"),
    ("dbg_macro", "deny"),
    ("expect_used", "deny"),
    ("float_cmp_const", "deny"),
    ("indexing_slicing", "deny"),
    ("lossy_float_literal", "deny"),
    ("multiple_unsafe_ops_per_block", "deny"),
    ("panic", "deny"),
    ("print_stderr", "deny"),
    ("print_stdout", "deny"),
    ("std_instead_of_core", "deny"),
    ("todo", "deny"),
    ("undocumented_unsafe_blocks", "deny"),
    ("unimplemented", "deny"),
    ("unreachable", "deny"),
    ("unwrap_used", "deny"),
]
TEXTS = {
    ".cargo/config.toml": """
[env]
CLIPPY_CONF_DIR = { value = "tools/lint", relative = true }
""",
    "tools/lint/clippy.toml": """
cognitive-complexity-threshold = 20
too-many-lines-threshold = 80
too-many-arguments-threshold = 8
allow-unwrap-in-tests = true
allow-expect-in-tests = true
allow-panic-in-tests = true
allow-indexing-slicing-in-tests = true
allow-print-in-tests = true
""",
    "tools/lint/ruff.toml": (
        """
line-length = 100

[lint]
select = ["ALL"]
ignore = ["D203", "D213", "COM812", "ISC001", "N802", "N803", "N806", "PLR2004", "CPY001", """
        """"INP001", "S101", "T201"]
"""
    ),
    "tools/lint/clang-tidy.yaml": (
        "\n"
        "Checks: '-*,bugprone-*,cert-*,clang-analyzer-*,performance-*,portability-*,reada"
        "bility-*,-bugprone-easily-swappable-parameters,-readability-identifier-length,-r"
        "eadability-magic-numbers,-readability-math-missing-parentheses,-readability-uppe"
        "rcase-literal-suffix,-cert-err33-c,-clang-analyzer-security.insecureAPI.Deprecat"
        "edOrUnsafeBufferHandling'"
        """
WarningsAsErrors: '*'
HeaderFilterRegex: 'capi/'
CheckOptions:
  readability-function-cognitive-complexity.Threshold: 20
  readability-function-size.LineThreshold: 80
"""
    ),
}
TS_OPTIONS = {
    "strict": True,
    "allowJs": True,
    "checkJs": True,
    "noEmit": True,
    "noUnusedLocals": True,
    "noUnusedParameters": True,
    "noImplicitReturns": True,
    "noFallthroughCasesInSwitch": True,
    "exactOptionalPropertyTypes": True,
    "noImplicitOverride": True,
    "target": "es2022",
    "lib": ["es2022", "dom"],
    "module": "nodenext",
    "moduleResolution": "nodenext",
    "types": [],
}
ATTRIBUTE = re.compile(r"#!?\s*\[((?:[^\[\]]|\[[^\[\]]*\])*)\]", re.DOTALL)
ALLOW = re.compile(r"\ballow\s*\(")
EXPECT = re.compile(r"\bexpect\s*\(")
LINT_NAME = re.compile(r"[A-Za-z_][\w]*(?:::[A-Za-z_][\w]*)*")
MARKER = re.compile(r"NOLINTNEXTLINE|NOLINT|cppcheck-suppress|//\s*nolint:")
SUFFIXES = {".rs", ".c", ".h", ".cpp", ".go", ".js", ".mjs", ".ts"}


def walk(root: Path) -> list[Path]:
    """Return every file below root, without the folders of SKIP."""
    out: list[Path] = []
    for path in sorted(root.iterdir()):
        if path.name in SKIP or path.is_symlink():
            continue
        if path.is_dir():
            out.extend(walk(path))
        elif path.is_file():
            out.append(path)
    return out


def lines_of(text: str) -> list[str]:
    """Return the lines that are not blank and not `#` comments, stripped."""
    return [s.strip() for s in text.splitlines() if s.strip() and not s.strip().startswith("#")]


def check_cargo(root: Path, fault: list[str]) -> None:
    """Rule R1."""
    cargo = tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8"))
    workspace = cargo.get("workspace")
    if not isinstance(workspace, dict):
        fault.append("check_lints: Cargo.toml: no [workspace] table")
        return
    lints = workspace.get("lints", {})
    for group, want in (("rust", RUST), ("clippy", CLIPPY)):
        have = list(lints.get(group, {}).items())
        if have != want:
            fault.append(f"check_lints: Cargo.toml: [workspace.lints.{group}] differs from v1")
    manifests = [root / "Cargo.toml"]
    for member in workspace.get("members", []):
        manifests.extend(sorted(root.glob(f"{member}/Cargo.toml")))
    for path in manifests:
        data = tomllib.loads(path.read_text(encoding="utf-8"))
        if data.get("package") is not None and data.get("lints") != {"workspace": True}:
            rel = path.relative_to(root).as_posix()
            fault.append(f"check_lints: {rel}: needs [lints] workspace = true and no [lints.*]")
    lib = root / "src" / "lib.rs"
    if "#![forbid(unsafe_code)]" not in lib.read_text(encoding="utf-8"):
        fault.append("check_lints: src/lib.rs: no #![forbid(unsafe_code)]")


def check_texts(root: Path, fault: list[str]) -> None:
    """Rule R2."""
    for rel, want in TEXTS.items():
        path = root / rel
        if not path.is_file() or lines_of(path.read_text(encoding="utf-8")) != lines_of(want):
            fault.append(f"check_lints: {rel}: differs from the text of lint standard v1")
    rel = "tools/lint/tsconfig.lint.json"
    path = root / rel
    try:
        options = json.loads(path.read_text(encoding="utf-8")).get("compilerOptions")
    except (OSError, ValueError):
        options = None
    if options != TS_OPTIONS:
        fault.append(f"check_lints: {rel}: compilerOptions differ from lint standard v1")


def rust_exceptions(rel: str, text: str, fault: list[str]) -> int:
    """Rule R3 for one .rs file; returns the number of lint names in its expect attributes."""
    count = 0
    for body in ATTRIBUTE.findall(text):
        if ALLOW.search(body):
            fault.append(f"check_lints: {rel}: an allow( lint attribute")
        for match in EXPECT.finditer(body):
            inner = body[match.end() :]
            if 'reason = "' not in inner:
                fault.append(f"check_lints: {rel}: an expect( attribute without reason")
                continue
            names = inner.split("reason", 1)[0]
            count += len(LINT_NAME.findall(names))
    return count


def check_sources(root: Path, fault: list[str]) -> int:
    """Rules R3 and R4; returns the total of the baseline."""
    counts: dict[str, int] = {}
    for path in walk(root):
        rel = path.relative_to(root).as_posix()
        if path.suffix == ".py":
            text = path.read_text(encoding="utf-8")
            if re.search(r"#\s*noqa\b", text):
                fault.append(f"check_lints: {rel}: a noqa comment")
            continue
        if path.suffix not in SUFFIXES:
            continue
        text = path.read_text(encoding="utf-8")
        n = len(MARKER.findall(text))
        if path.suffix == ".rs":
            n += rust_exceptions(rel, text, fault)
        if n:
            counts[rel] = n
    return compare_baseline(root, counts, fault)


def compare_baseline(root: Path, counts: dict[str, int], fault: list[str]) -> int:
    """Rule R4: compare the counts with tools/lint/baseline.txt; returns its total."""
    base: dict[str, int] = {}
    total = 0
    for line in lines_of((root / "tools/lint/baseline.txt").read_text(encoding="utf-8")):
        parts = line.split()
        if len(parts) != 2 or not parts[1].isdigit() or parts[0] in base:
            fault.append(f"check_lints: tools/lint/baseline.txt: bad line {line!r}")
            continue
        base[parts[0]] = int(parts[1])
        total += int(parts[1])
    for rel in sorted(set(counts) | set(base)):
        if counts.get(rel, 0) != base.get(rel, 0):
            have, listed = counts.get(rel, 0), base.get(rel, 0)
            fault.append(f"check_lints: {rel}: {have} lint exceptions, baseline.txt says {listed}")
    return total


async def run_ruff(ruff: str, root: Path) -> tuple[str, str]:
    """Run ruff on tools and tests with the lint standard; return its stdout and stderr."""
    proc = await asyncio.create_subprocess_exec(
        ruff,
        "check",
        "--config",
        "tools/lint/ruff.toml",
        "--output-format",
        "json",
        "tools",
        "tests",
        cwd=root,
        stdout=asyncio.subprocess.PIPE,
        stderr=asyncio.subprocess.PIPE,
    )
    out, err = await proc.communicate()
    return out.decode("utf-8", "replace"), err.decode("utf-8", "replace")


def check_ruff(root: Path, fault: list[str]) -> int:
    """Rule R5; returns the number of listed (file, code) pairs."""
    rel = "tools/lint/ruff-baseline.toml"
    data = tomllib.loads((root / rel).read_text(encoding="utf-8"))
    lint = data.get("lint")
    if (
        set(data) != {"extend", "lint"}
        or data.get("extend") != "ruff.toml"
        or not isinstance(lint, dict)
        or set(lint) != {"extend-per-file-ignores"}
    ):
        fault.append(f"check_lints: {rel}: holds more than extend and extend-per-file-ignores")
        return 0
    listed = {(f, c) for f, codes in lint["extend-per-file-ignores"].items() for c in codes}
    ruff = shutil.which("ruff")
    if ruff is None:
        return len(listed)
    files = [
        p.relative_to(root).as_posix()
        for p in walk(root)
        if p.suffix == ".py" and p.relative_to(root).parts[0] in {"tools", "tests"}
    ]
    if not files:
        return len(listed)
    out, err = asyncio.run(run_ruff(ruff, root))
    try:
        found = {
            (Path(item["filename"]).resolve().relative_to(root.resolve()).as_posix(), item["code"])
            for item in json.loads(out)
        }
    except (ValueError, KeyError, TypeError):
        fault.append(f"check_lints: {rel}: ruff gave no JSON: {err.strip()}")
        return len(listed)
    if found != listed:
        extra = sorted(found - listed)
        gone = sorted(listed - found)
        fault.append(f"check_lints: {rel}: ruff pairs differ: not listed {extra}, listed {gone}")
    return len(listed)


def check(root: Path) -> tuple[list[str], int]:
    """Run R1 to R5 on the tree at root; returns the faults and the baseline total."""
    fault: list[str] = []
    try:
        check_cargo(root, fault)
        check_texts(root, fault)
        total = check_sources(root, fault)
        total += check_ruff(root, fault)
    except (OSError, ValueError, KeyError, TypeError, tomllib.TOMLDecodeError) as err:
        fault.append(f"check_lints: tree: {err}")
        total = 0
    return fault, total


def self_test() -> list[str]:
    """Rule R6: the copy passes, and each of the three changes makes it fail."""
    probe = "\nfn lint_probe() {}\n"
    changes = [
        ("src/lib.rs", lambda t: t + "\n#[allow(dead_code)]" + probe),
        (
            "Cargo.toml",
            lambda t: t.replace(
                'pedantic = { level = "deny", priority = -1 }',
                'pedantic = "warn"',
            ),
        ),
        ("src/lib.rs", lambda t: t + '\n#[expect(clippy::unwrap_used, reason = "x")]' + probe),
    ]
    with tempfile.TemporaryDirectory(prefix="check-lints-") as tmp:
        copy = Path(tmp) / "repo"
        shutil.copytree(ROOT, copy, ignore=shutil.ignore_patterns(*SKIP))
        fault, _ = check(copy)
        if fault:
            return [f"{f} (self-test copy)" for f in fault]
        for rel, change in changes:
            path = copy / rel
            text = path.read_text(encoding="utf-8")
            path.write_text(change(text), encoding="utf-8")
            if not check(copy)[0]:
                return [f"check_lints: {rel}: self-test: the copy passed after a forbidden change"]
            path.write_text(text, encoding="utf-8")
    return []


def main() -> int:
    """Run the check (or the self-test) and print the result."""
    parser = argparse.ArgumentParser(description="lint standard v1 check")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        fault = self_test()
        total = check(ROOT)[1]
    else:
        fault, total = check(ROOT)
    for f in fault:
        print(f)
    if fault:
        return 1
    mode = "self-test, " if args.self_test else ""
    print(f"lint standard v1: ok, {mode}{total} baseline exceptions")
    return 0


if __name__ == "__main__":
    sys.exit(main())
