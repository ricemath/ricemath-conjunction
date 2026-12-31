"""Check the user pages (tools/check_pages.py [--self-test]); functions.md is the master."""

import re
import sys
import tempfile
from pathlib import Path

B = "https://github.com/ricemath/ricemath-conjunction/blob/main/"
ITEMS = (
    "Rust|README.md;Go|go/README.md;Python|python/README.md;"
    "JavaScript and TypeScript|wasm/js/README.md;"
    "C|docs/c-api.md;R|r/README.md;Perl|docs/perl.md;Java|java/README.md;Ada|docs/ada.md;"
    "Kotlin|kotlin/README.md;"
    "Fortran|fortran/README.md;COBOL|cobol/README.md;"
    "MATLAB and Octave|docs/matlab.md;C# and .NET|csharp/README.md;Excel|docs/excel.md;"
    "PHP|php/README.md;"
    "Swift|swift/README.md;Visual Basic|vb/README.md"
)
LANG_ITEMS = [(n, B + p) for n, p in (i.split("|") for i in ITEMS.split(";"))]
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
PREP = "<!-- package: in preparation -->"
_BAN = "factory-progress|dev-0|PLAN.md|mutants|lint standard|fixture|route O|route X"
BANNED = (*_BAN.split("|"), "not yet published", "names no overlap")
EXEMPT_NOTES = ("functions.md", "under-construction.md")
PAGES = [
    "README.md",
    "python/README.md",
    "java/README.md",
    "wasm/js/README.md",
    "go/README.md",
    "r/README.md",
    "fortran/README.md",
    "cobol/README.md",
    "csharp/README.md",
    "kotlin/README.md",
    "php/README.md",
    "swift/README.md",
    "vb/README.md",
]
FRAME_PAGES = ["docs/guide/numbers-with-an-uncertainty.md"]
NOTES = "\n## Technical notes"
M = re.MULTILINE


def norm(s: str) -> str:
    """Name key: no `_`, no case."""
    return s.replace("_", "").lower()


def root_functions(root: Path) -> list[str]:
    """Public function names re-exported at the crate root (lower-case names)."""
    text = (root / "src/lib.rs").read_text()
    groups = re.findall(r"^pub use \w+::(\{[^}]*\}|\w+);", text, M)
    names = [n.strip() for g in groups for n in g.strip("{}").split(",")]
    generated = {
        n
        for path in (root / "src/generated").glob("*.rs")
        for n in re.findall(r"^pub fn (\w+(?:_f32|_ratio))\(", path.read_text(), M)
    }
    return [n for n in names if n and n[0].islower() and n not in generated]


def sections(text: str) -> dict[str, str]:
    """Map each `###` header text to its body."""
    parts = re.split(r"^(#{2,3}) (.*)$", text, flags=M)
    idx = range(1, len(parts) - 2, 3)
    return {parts[i + 1]: parts[i + 2] for i in idx if parts[i] == "###"}


def plain(body: str) -> str | None:
    """Return the 'In plain words' paragraph of a section."""
    rx = r"\*\*In plain words:\*\*[ \t]*\n?(.+?)(?:\n\s*\n|\Z)"
    m = re.search(rx, body, re.DOTALL)
    return m.group(1).strip() if m else None


def key_of(header: str, fkeys: dict[str, str]) -> str | None:
    """Return the function key that a header names (a `New` prefix is allowed), or None."""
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
    if not (root / page).is_file():
        errs.append(f"{page}: missing file")
        return {}
    secs = sections((root / page).read_text())
    found = {k: plain(b) for h, b in secs.items() if (k := key_of(h, fkeys))}
    for k, n in fkeys.items():
        if k not in found:
            errs.append(f"{page}: no ### header for function {n}")
        elif not found[k]:
            errs.append(f"{page}: no 'In plain words' paragraph for function {n}")
    return {k: v for k, v in found.items() if v}


def check_frame(rel: str, text: str, errs: list[str]) -> None:
    """Languages line, footer, release notes and banned text of one user page."""
    errs += [
        f"{rel}: {w} is missing or changed"
        for w, t in (("Languages line", LANGUAGES), ("footer text", FOOTER))
        if t not in text
    ]
    if Path(rel).name not in EXEMPT_NOTES and "## Release notes" not in text:
        errs.append(f"{rel}: no '## Release notes' section")
    body = text.partition(NOTES)[0].lower()
    errs += [f"{rel}: banned text '{b}'" for b in BANNED if b.lower() in body]


def check_page(root: Path, rel: str, words: dict, fkeys: dict) -> list[str]:
    """All faults of one page that has the user-page line."""
    text = (root / rel).read_text()
    errs: list[str] = []
    if MARKER not in text:
        return errs
    check_frame(rel, text, errs)
    if Path(rel).name in EXEMPT_NOTES or PREP in text:
        return errs
    seen: set[str] = set()
    for head, sec in sections(text.partition(NOTES)[0]).items():
        k = key_of(head, fkeys)
        if k and k in words:
            seen.add(k)
            if words[k] not in sec:
                errs.append(f"{rel}: plain words of {fkeys[k]} differ")
    lines = re.findall(r"^Not in this language: (.*)$", text, M)
    skipped = {norm(t).strip(" .`") for ln in lines for t in ln.split(",")}
    msg = "is not documented and not in a 'Not in this language' line"
    errs += [
        f"{rel}: function {n} {msg}"
        for k, n in fkeys.items()
        if k not in seen | skipped
    ]
    return errs


def check(root: Path) -> list[str]:
    """All faults of the repository at `root`."""
    errs: list[str] = []
    fkeys = {norm(n): n for n in root_functions(root)}
    words = master(root, errs)
    rels = PAGES + [str(p.relative_to(root)) for p in sorted(root.glob("docs/*.md"))]
    rels += [str(p.relative_to(root)) for p in sorted(root.glob("docs/pages/*.md"))]
    for rel in rels:
        if (root / rel).is_file():
            errs += check_page(root, rel, words, fkeys)
    for rel in FRAME_PAGES:
        if (root / rel).is_file():
            check_frame(rel, (root / rel).read_text(), errs)
    return errs


def self_test() -> int:
    """Run each fault case in a temporary tree; return 1 on a wrong answer."""
    iw = "**In plain words:**"
    fm = f"# t\n\n### alpha_one\n\n{iw} Says one.\n\n### beta\n\n{iw} Says two.\n\n"
    tail = f"\n{LANGUAGES}\n\n{FOOTER}\n\n{MARKER}\n"
    head = f"# R\n\n### AlphaOne\n\n{iw} Says one.\n\n"
    beta = f"### beta\n\n{iw} Says two.\n\n"
    rn = "## Release notes\n\nok\n"
    good = head + beta + rn + tail
    left_out = head + "Not in this language: Beta\n\n" + rn + tail
    m0, g = fm + tail, good
    cases = [  # (name, master page, user page, fault expected, word in message)
        ("good", m0, g, False, ""),
        ("no section", fm.partition("### beta")[0] + tail, g, True, "beta"),
        ("changed words", m0, g.replace("Says two.", "Other."), True, "differ"),
        ("no footer", m0, g.replace(FOOTER, ""), True, "footer"),
        ("banned", m0, g.replace("ok", "see PLAN.md"), True, "banned"),
        ("left out", m0, left_out, False, ""),
        ("left out, not named", m0, head + rn + tail, True, "beta"),
        ("in preparation", m0, "# R\n\n" + rn + PREP + "\n" + tail, False, ""),
        ("no preparation line", m0, "# R\n\n" + rn + tail, True, "beta"),
        (
            "notes exempt",
            m0,
            head + beta + rn + NOTES + "\n\nPLAN.md\n" + tail,
            False,
            "",
        ),
    ]
    lib = "pub use a::alpha_one;\npub use b::{beta, Thing};\n"
    for name, fn, pg, fault, word in cases:
        with tempfile.TemporaryDirectory() as d:
            r = Path(d)
            for sub in ("src/generated", "docs/pages", "go"):
                (r / sub).mkdir(parents=True)
            forms = "pub use a::{alpha_one_f32, alpha_one_ratio};\n"
            (r / "src/lib.rs").write_text(lib + forms)
            (r / "src/generated/a.rs").write_text(
                "pub fn alpha_one_f32() {}\npub fn alpha_one_ratio() {}\n"
            )
            (r / "docs/pages/functions.md").write_text(fn)
            (r / "go/README.md").write_text(pg)
            errs = check(r)
            (r / "src/lib.rs").write_text(lib + forms + "pub use a::{manual_f32, manual_ratio};\n")
            if root_functions(r) != ["alpha_one", "beta", "manual_f32", "manual_ratio"]:
                print("self-test FAIL: handwritten forms must remain in scope")
                return 1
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
    print("\n".join(f"check_pages: {e}" for e in errs) or "check_pages ok")
    return 1 if errs else 0


if __name__ == "__main__":
    sys.exit(main())
