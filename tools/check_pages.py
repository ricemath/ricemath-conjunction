"""Check the user pages (tools/check_pages.py [--self-test]); functions.md is the master."""

import re
import sys
import tempfile
from pathlib import Path

B = "https://github.com/ricemath/ricemath-conjunction/blob/main/"
U = B + "docs/pages/under-construction.md#"
LANG_ITEMS = [
    ("Rust", B + "README.md"),
    ("Go", B + "go/README.md"),
    ("Python", B + "python/README.md"),
    ("JavaScript and TypeScript", B + "wasm/js/README.md"),
    ("C", B + "docs/c-api.md"),
    ("R (under construction)", U + "r"),
    ("Perl", B + "docs/perl.md"),
    ("Java (under construction)", U + "java"),
    ("Ada (under construction)", U + "ada"),
    ("Kotlin (under construction)", U + "kotlin"),
    ("Fortran (under construction)", U + "fortran"),
    ("MATLAB and Octave", B + "docs/matlab.md"),
    ("C# and .NET (under construction)", U + "csharp"),
    ("Excel", B + "docs/excel.md"),
    ("PHP (under construction)", U + "php"),
    ("Swift (under construction)", U + "swift"),
    ("Visual Basic (under construction)", U + "vb"),
]
LANGUAGES = "**Languages:** " + " | ".join(f"[{n}]({u})" for n, u in LANG_ITEMS)
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the "
    f"[MIT licence]({B}LICENSE-MIT) or the [Apache Licence 2.0]({B}LICENSE-APACHE), "
    "at your option."
)
MARKER = "<!-- user-page -->"
BANNED = [
    "factory-progress",
    "dev-0",
    "PLAN.md",
    "mutants",
    "lint standard",
    "fixture",
    "route O",
    "route X",
    "not yet published",
    "names no overlap",
]
EXEMPT_NOTES = ("functions.md", "under-construction.md")
PAGES = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md"]
NOTES = "\n## Technical notes"
M = re.MULTILINE


def norm(s: str) -> str:
    """Name key: no `_`, no case."""
    return s.replace("_", "").lower()


def root_functions(root: Path) -> list[str]:
    """Public function names re-exported at the crate root (lower-case names)."""
    text = (root / "src/lib.rs").read_text()
    names: list[str] = []
    for m in re.finditer(r"^pub use \w+::(\{[^}]*\}|\w+);", text, M):
        names += [n.strip() for n in m.group(1).strip("{}").split(",")]
    return [n for n in names if n and n[0].islower()]


def sections(text: str) -> dict[str, str]:
    """Map each `###` header text to its body."""
    parts = re.split(r"^(#{2,3}) (.*)$", text, flags=M)
    return {parts[i + 1]: parts[i + 2] for i in range(1, len(parts) - 2, 3) if parts[i] == "###"}


def plain(body: str) -> str | None:
    """The 'In plain words' paragraph of a section."""
    m = re.search(r"\*\*In plain words:\*\*[ \t]*\n?(.+?)(?:\n\s*\n|\Z)", body, re.DOTALL)
    return m.group(1).strip() if m else None


def key_of(header: str, fkeys: dict[str, str]) -> str | None:
    """The function key that a header names (a `New` prefix is allowed), or None."""
    for tok in re.findall(r"[A-Za-z_][A-Za-z0-9_]*", header):
        k = norm(tok)
        for cand in (k, k.removeprefix("new")):
            if cand in fkeys:
                return cand
    return None


def master(root: Path, errs: list[str]) -> dict[str, str]:
    """Check functions.md; return the plain words of each function key."""
    page = "docs/pages/functions.md"
    fkeys = {norm(n): n for n in root_functions(root)}
    try:
        secs = sections((root / page).read_text())
    except OSError:
        errs.append(f"{page}: missing file")
        return {}
    found = {}
    for head, body in secs.items():
        k = key_of(head, fkeys)
        if k:
            found[k] = plain(body)
    for k, n in fkeys.items():
        if k not in found:
            errs.append(f"{page}: no ### header for function {n}")
        elif not found[k]:
            errs.append(f"{page}: no 'In plain words' paragraph for function {n}")
    return {k: v for k, v in found.items() if v}


def check_frame(rel: str, text: str, errs: list[str]) -> None:
    """Languages line, footer, release notes and banned text of one user page."""
    if LANGUAGES not in text:
        errs.append(f"{rel}: Languages line is missing or changed")
    if FOOTER not in text:
        errs.append(f"{rel}: footer text is missing or changed")
    if Path(rel).name not in EXEMPT_NOTES and "## Release notes" not in text:
        errs.append(f"{rel}: no '## Release notes' section")
    body = text.split(NOTES, maxsplit=1)[0].lower()
    errs += [f"{rel}: banned text '{b}'" for b in BANNED if b.lower() in body]


def check_page(root: Path, rel: str, words: dict[str, str], fkeys: dict[str, str]) -> list[str]:
    """All faults of one page that has the user-page line."""
    text = (root / rel).read_text()
    errs: list[str] = []
    if MARKER not in text:
        return errs
    check_frame(rel, text, errs)
    if Path(rel).name in EXEMPT_NOTES:
        return errs
    seen = set()
    for head, sec in sections(text.split(NOTES, maxsplit=1)[0]).items():
        k = key_of(head, fkeys)
        if k and k in words:
            seen.add(k)
            if words[k] not in sec:
                errs.append(f"{rel}: plain words of {fkeys[k]} differ from functions.md")
    skipped: set[str] = set()
    for m in re.finditer(r"^Not in this language: (.*)$", text, M):
        skipped |= {norm(t).strip(" .`") for t in m.group(1).split(",")}
    msg = "is not documented and not in a 'Not in this language' line"
    errs += [f"{rel}: function {n} {msg}" for k, n in fkeys.items() if k not in seen | skipped]
    return errs


def check(root: Path) -> list[str]:
    """All faults of the repository at `root`."""
    errs: list[str] = []
    fkeys = {norm(n): n for n in root_functions(root)}
    words = master(root, errs)
    rels = list(PAGES)
    for d in ("docs", "docs/pages"):
        rels += sorted(str(p.relative_to(root)) for p in (root / d).glob("*.md"))
    for rel in rels:
        if (root / rel).is_file():
            errs += check_page(root, rel, words, fkeys)
    return errs


def self_test() -> int:
    """Run each fault case in a temporary tree; return 1 on a wrong answer."""
    fm = "# t\n\n### alpha_one\n\n**In plain words:** Says one.\n\n### beta\n\n"
    fm += "**In plain words:** Says two.\n\n"
    tail = f"\n{LANGUAGES}\n\n{FOOTER}\n\n{MARKER}\n"
    head = "# R\n\n### AlphaOne\n\n**In plain words:** Says one.\n\n"
    beta = "### beta\n\n**In plain words:** Says two.\n\n"
    rn = "## Release notes\n\nok\n"
    good = head + beta + rn + tail
    left_out = head + "Not in this language: Beta\n\n" + rn + tail
    cases = [  # (name, master page, user page, fault expected, word in message)
        ("good", fm + tail, good, False, ""),
        ("missing function section", fm.split("### beta")[0] + tail, good, True, "beta"),
        ("changed plain words", fm + tail, good.replace("Says two.", "Other."), True, "differ"),
        ("missing footer", fm + tail, good.replace(FOOTER, ""), True, "footer"),
        ("banned text", fm + tail, good.replace("ok", "see PLAN.md"), True, "banned"),
        ("function left out", fm + tail, left_out, False, ""),
        ("left out, not named", fm + tail, head + rn + tail, True, "beta"),
        ("notes exempt", fm + tail, head + beta + rn + NOTES + "\n\nPLAN.md\n" + tail, False, ""),
    ]
    for name, fn, pg, fault, word in cases:
        with tempfile.TemporaryDirectory() as d:
            r = Path(d)
            for sub in ("src", "docs/pages", "go"):
                (r / sub).mkdir(parents=True)
            (r / "src/lib.rs").write_text("pub use a::alpha_one;\npub use b::{beta, Thing};\n")
            (r / "docs/pages/functions.md").write_text(fn)
            (r / "go/README.md").write_text(pg)
            errs = check(r)
        if bool(errs) != fault or word not in " ".join(errs):
            print(f"self-test FAIL: {name}: {errs}")
            return 1
    print("check_pages self-test ok")
    return 0


def main() -> int:
    """Run the self-test or check this repository."""
    if "--self-test" in sys.argv:
        return self_test()
    errs = check(Path(__file__).resolve().parent.parent)
    for e in errs:
        print("check_pages:", e)
    if not errs:
        print("check_pages ok")
    return 1 if errs else 0


if __name__ == "__main__":
    sys.exit(main())
