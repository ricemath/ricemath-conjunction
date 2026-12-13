#!/usr/bin/env python3
"""Check the user pages of the repository (standard library only).

Usage: tools/check_pages.py [--self-test]
docs/pages/functions.md is the master text of the plain words. A page that has the
line `<!-- user-page -->` must follow the rules below.
"""
import re
import sys
import tempfile
from pathlib import Path

B = "https://github.com/ricemath/ricemath-conjunction/blob/main/"
U = B + "docs/pages/under-construction.md#"
LANG_ITEMS = [
    ("Rust", B + "README.md"), ("Go", B + "go/README.md"),
    ("Python", B + "python/README.md"),
    ("JavaScript and TypeScript", B + "wasm/js/README.md"),
    ("C", B + "docs/c-api.md"), ("R (under construction)", U + "r"),
    ("Perl", B + "docs/perl.md"), ("Java (under construction)", U + "java"),
    ("Ada (under construction)", U + "ada"),
    ("Kotlin (under construction)", U + "kotlin"),
    ("Fortran (under construction)", U + "fortran"),
    ("MATLAB and Octave", B + "docs/matlab.md"),
    ("C# and .NET (under construction)", U + "csharp"),
    ("Excel", B + "docs/excel.md"), ("PHP (under construction)", U + "php"),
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
BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture",
          "route O", "route X", "not yet published", "names no overlap"]
EXEMPT_NOTES = ("functions.md", "under-construction.md")
PAGES = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md"]
NOTES = "\n## Technical notes"


def norm(s):
    return s.replace("_", "").lower()


def root_functions(root):
    """Public function names re-exported at the crate root (lower-case names)."""
    text = (root / "src/lib.rs").read_text()
    names = []
    for m in re.finditer(r"^pub use \w+::(\{[^}]*\}|\w+);", text, re.M):
        names += [n.strip() for n in m.group(1).strip("{}").split(",")]
    return [n for n in names if n and n[0].islower()]


def sections(text):
    """Map each `###` header text to its body."""
    parts = re.split(r"^(#{2,3}) (.*)$", text, flags=re.M)
    out = {}
    for i in range(1, len(parts) - 2, 3):
        if parts[i] == "###":
            out[parts[i + 1]] = parts[i + 2]
    return out


def plain(body):
    m = re.search(r"\*\*In plain words:\*\*[ \t]*\n?(.+?)(?:\n\s*\n|\Z)", body, re.S)
    return m.group(1).strip() if m else None


def key_of(header, fkeys):
    for tok in re.findall(r"[A-Za-z_][A-Za-z0-9_]*", header):
        k = norm(tok)
        for cand in (k, k[3:] if k.startswith("new") else None):
            if cand in fkeys:
                return cand
    return None


def master(root, errs):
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


def check_page(root, rel, words, fkeys, errs):
    text = (root / rel).read_text()
    if MARKER not in text:
        return
    if LANGUAGES not in text:
        errs.append(f"{rel}: Languages line is missing or changed")
    if FOOTER not in text:
        errs.append(f"{rel}: footer text is missing or changed")
    exempt = Path(rel).name in EXEMPT_NOTES
    if not exempt and "## Release notes" not in text:
        errs.append(f"{rel}: no '## Release notes' section")
    body = text.split(NOTES)[0]
    for b in BANNED:
        if b.lower() in body.lower():
            errs.append(f"{rel}: banned text '{b}'")
    if exempt:
        return
    seen = set()
    for head, sec in sections(body).items():
        k = key_of(head, fkeys)
        if k and k in words:
            seen.add(k)
            if words[k] not in sec:
                errs.append(f"{rel}: plain words of {fkeys[k]} differ from functions.md")
    skipped = set()
    for m in re.finditer(r"^Not in this language: (.*)$", text, re.M):
        skipped |= {norm(t).strip(" .`") for t in m.group(1).split(",")}
    for k, n in fkeys.items():
        if k not in seen and k not in skipped:
            errs.append(f"{rel}: function {n} is not documented and not in a "
                        "'Not in this language' line")


def check(root):
    errs = []
    fkeys = {norm(n): n for n in root_functions(root)}
    words = master(root, errs)
    rels = list(PAGES)
    for d in ("docs", "docs/pages"):
        rels += sorted(str(p.relative_to(root)) for p in (root / d).glob("*.md"))
    for rel in rels:
        if (root / rel).is_file():
            check_page(root, rel, words, fkeys, errs)
    return errs


def self_test():
    master_md = ("# t\n\n## G\n\n### alpha_one\n\n**In plain words:** Says one.\n\n"
                 "**Result:** x\n\n### beta\n\n**In plain words:** Says two.\n\n")
    tail = f"\n{LANGUAGES}\n\n{FOOTER}\n\n{MARKER}\n"
    lib = "pub use a::alpha_one;\npub use b::{beta, Thing};\n"
    head = "# R\n\n### AlphaOne\n\n**In plain words:** Says one.\n\n"
    beta = "### beta\n\n**In plain words:** Says two.\n\n"
    rn = "## Release notes\n\nok\n"
    cases = [  # (name, master page, user page, expected error count, word in message)
        ("good", master_md + tail, head + beta + rn + tail, 0, ""),
        ("missing function section", master_md.split("### beta")[0] + tail,
         head + beta + rn + tail, 1, "beta"),
        ("changed plain words", master_md + tail,
         (head + beta + rn + tail).replace("Says two.", "Other."), 1, "differ"),
        ("missing footer", master_md + tail, (head + beta + rn + tail).replace(FOOTER, ""),
         1, "footer"),
        ("banned text", master_md + tail, head + beta + "## Release notes\n\nPLAN.md\n" + tail,
         1, "banned"),
        ("function left out", master_md + tail,
         head + "Not in this language: Beta\n\n" + rn + tail, 0, ""),
        ("function left out, not named", master_md + tail, head + rn + tail, 1, "beta"),
        ("technical notes exempt", master_md + tail,
         head + beta + rn + "\n## Technical notes\n\nPLAN.md\n" + tail, 0, ""),
    ]
    for name, fn, pg, want, word in cases:
        with tempfile.TemporaryDirectory() as d:
            r = Path(d)
            for sub in ("src", "docs/pages", "go"):
                (r / sub).mkdir(parents=True)
            (r / "src/lib.rs").write_text(lib)
            (r / "docs/pages/functions.md").write_text(fn)
            (r / "go/README.md").write_text(pg)
            errs = check(r)
        if len(errs) != want or any(word not in e or "README" not in e for e in errs):
            print(f"self-test FAIL: {name}: {errs}")
            return 1
    print("check_pages self-test ok")
    return 0


def main():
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
