"""Bibliography register: every public function shows its sources and its method.

`--write` makes the generated files; `--check` fails when the register and the code disagree.
Standard library only (`tomllib`). Run as `python3 -I tools/bibliography.py --check [--root DIR]`.
The form of the files is in docs/bibliography/README.md.
"""

import re
import sys
import tomllib
from pathlib import Path

# Modules whose public functions the register covers today. A later row adds more modules.
SCOPE = ["alfano", "approach", "batch", "chan", "encounter", "foster", "gauss2",
         "monte_carlo", "normal", "screen", "square", "uncertain"]
READ_RANK = {"none": 0, "via": 1, "direct": 2}
KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
WORK_KINDS = {"paper", "book", "standard", "report", "dataset", "web", "code"}
BEGIN, END = "<!-- bibliography:start -->", "<!-- bibliography:end -->"
Table = dict[str, dict]
Found = dict[str, tuple[Path, int]]


def slug(h: str) -> str:
    """Return the anchor of a heading, as GitHub makes it."""
    return re.sub(r"[^\w\- ]", "", h.lower()).replace(" ", "-")


def load(root: Path, rel: str) -> Table:
    """Read a TOML file of the register; a missing file is empty."""
    p = root / rel
    return tomllib.loads(p.read_text(encoding="utf-8")) if p.exists() else {}


def names(root: Path, rel: str) -> list[str]:
    """Return the first column of a tab list."""
    p = root / rel
    if not p.exists():
        return []
    return [ln.split("\t")[0].strip() for ln in p.read_text(encoding="utf-8").splitlines()
            if ln.strip() and not ln.startswith("#")]


def scan(root: Path) -> Found:
    """Return {name: (path, line index)} for the public functions of SCOPE."""
    out: Found = {}
    for mod in SCOPE:
        path = root / "src" / f"{mod}.rs"
        if not path.exists():
            continue
        typ = None
        for i, ln in enumerate(path.read_text(encoding="utf-8").split("\n")):
            m = re.match(r"impl(?:<[^>]*>)?\s+(\w+)", ln)
            if m and " for " not in ln:
                typ = m.group(1)
            elif re.match(r"\S", ln) and not ln.startswith(("}", "//", "#", "impl")):
                typ = None
            m = re.match(r"pub fn (\w+)", ln)
            if m:
                out[m.group(1)] = (path, i)
            m = re.match(r"    pub fn (\w+)", ln)
            if m and typ:
                out[f"{typ}::{m.group(1)}"] = (path, i)
    return out


def heading_state(root: Path, method: str) -> bool | None:
    """Return None when the method file is missing, else whether the heading exists."""
    f, _, anchor = method.partition("#")
    p = root / f
    if not p.exists():
        return None
    text = p.read_text(encoding="utf-8")
    found = re.finditer(r"^#{2,4} (.+)$", text, re.MULTILINE)
    return anchor in [slug(m.group(1).strip()) for m in found]


def lookup(funcs: Table, name: str) -> dict | None:
    """Return the entry of a name; `Type::*` covers the plain accessors of a type."""
    if name in funcs:
        return funcs[name]
    if "::" in name:
        return funcs.get(name.split("::", maxsplit=1)[0] + "::*")
    return None


def complete(funcs: Table, name: str, seen: tuple = ()) -> bool:
    """Tell if a function has its source and its method, by the rules of the README."""
    e = lookup(funcs, name)
    if e is None or name in seen:
        return False
    k = e.get("kind")
    if k == "same-as":
        return complete(funcs, e.get("of", ""), (*seen, name))
    if k == "definition":
        return True
    if k == "derived":
        return bool(e.get("derivation_full"))
    return any(r.get("read") in ("direct", "via")
               and r.get("locator", "missing") not in ("", "missing") for r in e.get("refs", []))


def work_text(w: dict) -> str:
    """Return one line that names a work."""
    parts = [", ".join(w.get("authors", [])), f"({w.get('year', 'year unknown')})",
             w.get("title", "")]
    parts += [f"{k} {w[k]}" for k in
              ("container", "volume", "issue", "pages", "publisher", "edition") if k in w]
    if "doi" in w:
        parts.append(f"doi:{w['doi']}")
    return ". ".join(p for p in parts if p)


def read_words(r: dict) -> str:
    """Say the read state of a ref in plain words."""
    return {"none": "no text of this work was read", "direct": "read directly",
            "via": f"read through {r.get('via', '?')}"}[r.get("read", "none")]


def ref_lines(funcs: Table, works: Table, name: str) -> list[str]:
    """Return the lines of the `# References` part of one function."""
    e = lookup(funcs, name) or {}
    if e.get("kind") == "same-as":
        return [f"Same method as `{e['of']}`; see its entry."]
    out = [f"Method: `{e['method']}`."]
    if not e.get("refs"):
        out.append("No outside source is named for this method.")
    for r in e.get("refs", []):
        w = works.get(r["work"], {})
        out.append(f"Source {r['work']} ({r.get('role', 'formula')}): {work_text(w)}. "
                   f"Locator: {r.get('locator', 'missing')}. Read: {read_words(r)}.")
    return out


def gen_rustdoc(funcs: Table, works: Table, found: Found) -> dict[Path, str]:
    """Return {path: new text} with the `# References` part of each documented function."""
    texts: dict[Path, list[str]] = {}
    for name, (path, i) in sorted(found.items(), key=lambda kv: -kv[1][1]):
        if lookup(funcs, name) is None:
            continue
        lines = texts.get(path) or path.read_text(encoding="utf-8").split("\n")
        ind = lines[i][: len(lines[i]) - len(lines[i].lstrip(" "))]
        j = i
        while j > 0 and lines[j - 1].strip().startswith("#["):
            j -= 1
        k = j
        while k > 0 and lines[k - 1].strip().startswith("///"):
            k -= 1
        block = lines[k:j]
        for n, ln in enumerate(block):
            if ln.strip() == "/// # References":
                block = block[:n - 1] if n and block[n - 1].strip() == "///" else block[:n]
                break
        new = [f"{ind}///", f"{ind}/// # References", f"{ind}///"]
        new += [f"{ind}/// {t}" for t in ref_lines(funcs, works, name)]
        lines[k:j] = block + new
        texts[path] = lines
    return {p: "\n".join(v) for p, v in texts.items()}


def gen_bib(works: Table) -> str:
    """Return the BibTeX text of the works."""
    out = []
    for key, w in sorted(works.items()):
        out += [f"@misc{{{key},", f"  author = {{{' and '.join(w.get('authors', []))}}},",
                f"  title = {{{w.get('title', '')}}},", f"  year = {{{w.get('year', '')}}},"]
        out += [f"  {k} = {{{w[k]}}}," for k in
                ("container", "volume", "issue", "pages", "publisher", "edition", "doi", "url")
                if k in w]
        out.append("}\n")
    return "\n".join(out)


def gen_page(funcs: Table, works: Table, counts: tuple[int, int]) -> str:
    """Return the text of docs/pages/bibliography.md."""
    lines = ["# Bibliography", "",
             (f"{counts[0]} of {counts[1]} public functions of the checked modules are complete. "
              "A function that is not complete stays in `docs/missing-citations.txt`."), ""]
    for key, w in sorted(works.items()):
        lines += [f"## {key}", "", work_text(w) + ".", f"Checked: {w.get('checked', 'no')}.", ""]
        users = [(n, r) for n, e in sorted(funcs.items()) for r in e.get("refs", [])
                 if r.get("work") == key]
        if not users:
            lines += ["No function uses this work.", ""]
        lines += [f"- `{n}`: {r.get('role', 'formula')}; locator {r.get('locator', 'missing')}; "
                  f"{read_words(r)}." for n, r in users]
        lines.append("")
    return "\n".join(lines)


def gen_functions_md(root: Path, funcs: Table) -> str | None:
    """Return functions.md with one `Sources` line for each registered function."""
    p = root / "docs/pages/functions.md"
    if not p.exists():
        return None
    parts = re.split(r"(?m)^(### .+)$", p.read_text(encoding="utf-8"))
    out = [parts[0]]
    for i in range(1, len(parts), 2):
        h, body = parts[i], parts[i + 1]
        name = h[4:].strip()
        body = re.sub(r"(?m)^\*\*Sources:\*\*.*\n?", "", body).rstrip("\n")
        e = funcs.get(name)
        if e:
            if e["kind"] == "same-as":
                s = f"Same method as `{e['of']}`."
            else:
                state = {"none": "not read"}
                srcs = ", ".join(f"{r['work']} ({state.get(r.get('read'), 'read')})"
                                 for r in e.get("refs", [])) or "none named"
                s = f"{srcs}; method in `{e['method']}`."
            body += f"\n\n**Sources:** {s}"
        out += [h, body + "\n\n"]
    return "".join(out)


def gen_readme(root: Path, counts: tuple[int, int]) -> str | None:
    """Return README.md with the line of true counts between two markers."""
    p = root / "README.md"
    if not p.exists():
        return None
    t = p.read_text(encoding="utf-8")
    line = (f"{BEGIN}\nSources: {counts[0]} of {counts[1]} public functions of the checked "
            f"modules have a complete source and method; see the "
            f"[bibliography](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/pages/bibliography.md).\n{END}")
    if BEGIN in t:
        return re.sub(re.escape(BEGIN) + ".*?" + re.escape(END), lambda _: line, t,
                      flags=re.DOTALL)
    i = t.find("\n---\n**[justanyone.com]")
    if i < 0:
        return t.rstrip("\n") + "\n\n" + line + "\n"
    return t[: i + 1] + line + "\n" + t[i:]


def entry_problems(root: Path, funcs: Table, works: Table, found: Found) -> list[str]:
    """Return the faults of the entries of functions.toml and works.toml."""
    errs = []
    for n, e in funcs.items():
        if n.endswith("::*"):
            continue
        if n not in found:
            errs.append(f"{n}: not a public function in src/; remove the entry")
        elif e.get("kind") not in KINDS:
            errs.append(f"{n}: kind must be one of {sorted(KINDS)}")
        elif e["kind"] == "same-as":
            if e.get("of") not in funcs:
                errs.append(f"{n}: same-as needs `of` = an entry of the plain function")
        else:
            errs += method_problems(root, n, e)
            errs += [x for r in e.get("refs", []) for x in ref_problems(works, n, r)]
    errs += [f"{k}: work needs kind, authors and title" for k, w in works.items()
             if w.get("kind") not in WORK_KINDS or not w.get("title") or "authors" not in w]
    return errs


def method_problems(root: Path, n: str, e: dict) -> list[str]:
    """Return the faults of the method key of one entry."""
    state = heading_state(root, e["method"]) if "method" in e else None
    if state is None:
        return [f"{n}: method file is missing; write docs/methods/<module>.md"]
    if not state:
        return [f"{n}: heading of `{e['method']}` is missing; write the section"]
    return []


def ref_problems(works: Table, n: str, r: dict) -> list[str]:
    """Return the faults of one ref."""
    if r.get("work") not in works:
        return [f"{n}: ref names no work `{r.get('work')}`; add it to works.toml"]
    errs = []
    if r.get("read") not in READ_RANK:
        errs.append(f"{n}: read must be direct, via or none")
    if r.get("role") not in ROLES:
        errs.append(f"{n}: role must be one of {sorted(ROLES)}")
    if r.get("read") == "via" and r.get("via") not in works:
        errs.append(f"{n}: via is missing; name the work that was read")
    if r.get("read") in ("direct", "via") and r.get("locator", "missing") in ("", "missing"):
        errs.append(f"{n}: a direct or via ref needs a locator (page, section or equation)")
    return errs


def gap_problems(root: Path, funcs: Table, found: Found) -> list[str]:
    """Return the faults between the entries, the gap list and the first gap list."""
    gaps = names(root, "docs/missing-citations.txt")
    first = names(root, "docs/bibliography/first-gaps.txt")
    errs = []
    for n in found:
        e = lookup(funcs, n)
        if e is None and n not in gaps:
            errs.append(f"{n}: public function has no entry; add it to "
                        "docs/bibliography/functions.toml")
        elif e is not None and complete(funcs, n) and n in gaps:
            errs.append(f"{n}: complete function is in docs/missing-citations.txt; "
                        "remove the line")
        elif e is not None and not complete(funcs, n) and n not in gaps:
            errs.append(f"{n}: not complete; add `{n}<TAB>reason` to docs/missing-citations.txt")
    for n in gaps:
        if n not in found:
            errs.append(f"{n}: gap name does not exist in src/")
        if n not in first:
            errs.append(f"{n}: gap name is not in docs/bibliography/first-gaps.txt; "
                        "the list only gets shorter")
    return errs


def spec_problems(root: Path, funcs: Table, works: Table) -> list[str]:
    """Return the faults of spec citations that name a work."""
    rank: dict[str, int] = {}
    for e in funcs.values():
        for r in e.get("refs", []):
            rank[r.get("work")] = max(rank.get(r.get("work"), 0), READ_RANK.get(r.get("read"), 0))
    errs = []
    specs = sorted((root / "spec").glob("*.yaml")) if (root / "spec").exists() else []
    for p in specs:
        for blk in re.split(r"(?m)^\s+- source:", p.read_text(encoding="utf-8"))[1:]:
            w = re.search(r"(?m)^\s+work:\s*(\S+)", blk)
            r = re.search(r"(?m)^\s+read:\s*(\S+)", blk)
            if w and w.group(1) not in works:
                errs.append(f"{p.name}: spec citation names no work `{w.group(1)}`")
            elif w and r and READ_RANK.get(r.group(1), 0) > rank.get(w.group(1), 0):
                errs.append(f"{p.name}: read `{r.group(1)}` is more than the register says "
                            f"for {w.group(1)}")
    return errs


def wanted(root: Path, funcs: Table, works: Table, found: Found) -> dict[Path, str]:
    """Return the text that `--write` gives for each generated file."""
    total = sum(1 for n in found if lookup(funcs, n) is not None)
    done = sum(1 for n in found if complete(funcs, n))
    want = {root / "docs/bibliography/works.bib": gen_bib(works),
            root / "docs/pages/bibliography.md": gen_page(funcs, works, (done, total))}
    want.update(gen_rustdoc(funcs, works, found))
    for rel, t in (("docs/pages/functions.md", gen_functions_md(root, funcs)),
                   ("README.md", gen_readme(root, (done, total)))):
        if t is not None:
            want[root / rel] = t
    return want


def main(argv: list[str]) -> int:
    """Run `--check` or `--write`; return the exit code."""
    root = Path(__file__).resolve().parent.parent
    if "--root" in argv:
        root = Path(argv[argv.index("--root") + 1])
    works = load(root, "docs/bibliography/works.toml")
    funcs = load(root, "docs/bibliography/functions.toml")
    found = scan(root)
    errs = entry_problems(root, funcs, works, found) + gap_problems(root, funcs, found)
    errs += spec_problems(root, funcs, works)
    if errs:
        for e in errs:
            print("bibliography: " + e)
        return 1
    want = wanted(root, funcs, works, found)
    if "--write" in argv:
        for p, t in want.items():
            p.parent.mkdir(parents=True, exist_ok=True)
            p.write_text(t.rstrip("\n") + "\n", encoding="utf-8")
        print(f"bibliography: wrote {len(want)} files")
        return 0
    bad = [p for p, t in want.items()
           if not p.exists() or p.read_text(encoding="utf-8").rstrip("\n") != t.rstrip("\n")]
    for p in bad:
        print(f"bibliography: {p.relative_to(root)} differs from the output of --write; "
              "run --write")
    if not bad:
        print("bibliography: ok")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
