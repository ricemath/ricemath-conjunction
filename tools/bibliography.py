#!/usr/bin/env python3
"""Bibliography register: every public function shows its sources and its method.

`--write` makes the generated files; `--check` fails when the register and the code disagree.
Standard library only (`tomllib`). Run as `python3 -I tools/bibliography.py --check [--root DIR]`.
The form of the files is in docs/bibliography/README.md.
"""
import pathlib
import re
import sys
import tomllib

# Modules whose public functions the register covers today. A later row adds more modules.
SCOPE = ["alfano", "approach", "batch", "chan", "encounter", "foster", "gauss2",
         "monte_carlo", "normal", "screen", "square", "uncertain"]
READ_RANK = {"none": 0, "via": 1, "direct": 2}
KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
WORK_KINDS = {"paper", "book", "standard", "report", "dataset", "web", "code"}
BEGIN, END = "<!-- bibliography:start -->", "<!-- bibliography:end -->"


def slug(h):
    return re.sub(r"[^\w\- ]", "", h.lower()).replace(" ", "-")


def load(root, rel):
    p = root / rel
    return tomllib.loads(p.read_text(encoding="utf-8")) if p.exists() else {}


def names(root, rel):
    p = root / rel
    return [ln.split("\t")[0].strip() for ln in p.read_text(encoding="utf-8").splitlines()
            if ln.strip() and not ln.startswith("#")] if p.exists() else []


def scan(root):
    """Return {name: (module, path, line_index)} for the public functions of SCOPE."""
    out = {}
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
                out[m.group(1)] = (mod, path, i)
            m = re.match(r"    pub fn (\w+)", ln)
            if m and typ:
                out[f"{typ}::{m.group(1)}"] = (mod, path, i)
    return out


def headings(root, method):
    f, _, anchor = method.partition("#")
    p = root / f
    if not p.exists():
        return None
    hs = [slug(m.group(1).strip()) for m in re.finditer(r"^#{2,4} (.+)$", p.read_text(encoding="utf-8"), re.M)]
    return anchor in hs


def lookup(funcs, name):
    if name in funcs:
        return funcs[name]
    if "::" in name:
        return funcs.get(name.split("::")[0] + "::*")
    return None


def complete(funcs, works, name, seen=()):
    e = lookup(funcs, name)
    if e is None or name in seen:
        return False
    k = e.get("kind")
    if k == "same-as":
        return complete(funcs, works, e.get("of", ""), seen + (name,))
    if k == "definition":
        return True
    if k == "derived":
        return bool(e.get("derivation_full"))
    refs = e.get("refs", [])
    return any(r.get("read") in ("direct", "via") and r.get("locator", "missing") not in ("", "missing")
               for r in refs)


def work_text(w):
    parts = [", ".join(w.get("authors", [])), f"({w.get('year', 'year unknown')})", w.get("title", "")]
    for k in ("container", "volume", "issue", "pages", "publisher", "edition"):
        if k in w:
            parts.append(f"{k} {w[k]}")
    if "doi" in w:
        parts.append(f"doi:{w['doi']}")
    return ". ".join(p for p in parts if p)


def read_words(r):
    return {"none": "no text of this work was read", "direct": "read directly",
            "via": f"read through {r.get('via', '?')}"}[r.get("read", "none")]


def ref_lines(funcs, works, name):
    e = lookup(funcs, name)
    out = []
    if e["kind"] == "same-as":
        out.append(f"Same method as `{e['of']}`; see its entry.")
        return out
    out.append(f"Method: `{e['method']}`.")
    if not e.get("refs"):
        out.append("No outside source is named for this method.")
    for r in e.get("refs", []):
        w = works.get(r["work"], {})
        out.append(f"Source {r['work']} ({r.get('role', 'formula')}): {work_text(w)}. "
                   f"Locator: {r.get('locator', 'missing')}. Read: {read_words(r)}.")
    return out


def gen_rustdoc(root, funcs, works, found):
    """Return {path: new text} with the `# References` part of each documented function."""
    texts = {}
    for name, (mod, path, i) in sorted(found.items(), key=lambda kv: -kv[1][2]):
        if lookup(funcs, name) is None:
            continue
        L = texts.get(path) or path.read_text(encoding="utf-8").split("\n")
        ind = re.match(r" *", L[i]).group(0)
        j = i
        while j > 0 and L[j - 1].strip().startswith("#["):
            j -= 1
        k = j
        while k > 0 and L[k - 1].strip().startswith("///"):
            k -= 1
        block = L[k:j]
        for n, ln in enumerate(block):
            if ln.strip() == "/// # References":
                block = block[:n - 1] if n and block[n - 1].strip() == "///" else block[:n]
                break
        new = [f"{ind}///", f"{ind}/// # References", f"{ind}///"]
        new += [f"{ind}/// {t}" for t in ref_lines(funcs, works, name)]
        L[k:j] = block + new
        texts[path] = L
    return {p: "\n".join(L) for p, L in texts.items()}


def gen_bib(works):
    out = []
    for key, w in sorted(works.items()):
        out.append(f"@misc{{{key},")
        out.append(f"  author = {{{' and '.join(w.get('authors', []))}}},")
        out.append(f"  title = {{{w.get('title', '')}}},")
        out.append(f"  year = {{{w.get('year', '')}}},")
        for k in ("container", "volume", "issue", "pages", "publisher", "edition", "doi", "url"):
            if k in w:
                out.append(f"  {k} = {{{w[k]}}},")
        out.append("}\n")
    return "\n".join(out)


def gen_page(funcs, works, counts):
    L = ["# Bibliography", "",
         f"{counts[0]} of {counts[1]} public functions of the checked modules are complete. "
         "A function that is not complete stays in `docs/missing-citations.txt`.", ""]
    for key, w in sorted(works.items()):
        L += [f"## {key}", "", work_text(w) + ".", f"Checked: {w.get('checked', 'no')}.", ""]
        users = [(n, r) for n, e in sorted(funcs.items()) for r in e.get("refs", []) if r.get("work") == key]
        if not users:
            L += ["No function uses this work.", ""]
        for n, r in users:
            L.append(f"- `{n}`: {r.get('role', 'formula')}; locator {r.get('locator', 'missing')}; "
                     f"{read_words(r)}.")
        L.append("")
    return "\n".join(L)


def gen_functions_md(root, funcs, works):
    p = root / "docs/pages/functions.md"
    if not p.exists():
        return None
    parts = re.split(r"(?m)^(### .+)$", p.read_text(encoding="utf-8"))
    out = [parts[0]]
    for i in range(1, len(parts), 2):
        h, body = parts[i], parts[i + 1]
        name = h[4:].strip()
        body = re.sub(r"(?m)^\*\*Sources:\*\*.*\n?", "", body).rstrip("\n")
        if name in funcs:
            e = funcs[name]
            if e["kind"] == "same-as":
                s = f"Same method as `{e['of']}`."
            else:
                srcs = ", ".join(f"{r['work']} ({'read' if r.get('read') != 'none' else 'not read'})"
                                 for r in e.get("refs", [])) or "none named"
                s = f"{srcs}; method in `{e['method']}`."
            body += f"\n\n**Sources:** {s}"
        out += [h, body + "\n\n"]
    return "".join(out)


def gen_readme(root, counts):
    p = root / "README.md"
    if not p.exists():
        return None
    t = p.read_text(encoding="utf-8")
    line = (f"{BEGIN}\nSources: {counts[0]} of {counts[1]} public functions of the checked modules "
            f"have a complete source and method; see the [bibliography](docs/pages/bibliography.md).\n{END}")
    if BEGIN in t:
        return re.sub(re.escape(BEGIN) + ".*?" + re.escape(END), lambda m: line, t, flags=re.S)
    return t.rstrip("\n") + "\n\n" + line + "\n"


def problems(root):
    errs = []
    works = load(root, "docs/bibliography/works.toml")
    funcs = load(root, "docs/bibliography/functions.toml")
    gaps = names(root, "docs/missing-citations.txt")
    first = names(root, "docs/bibliography/first-gaps.txt")
    found = scan(root)
    for n in found:
        if lookup(funcs, n) is None and n not in gaps:
            errs.append(f"{n}: public function has no entry; add it to docs/bibliography/functions.toml")
    for n, e in funcs.items():
        if n.endswith("::*"):
            continue
        if n not in found:
            errs.append(f"{n}: not a public function in src/; remove the entry")
            continue
        if e.get("kind") not in KINDS:
            errs.append(f"{n}: kind must be one of {sorted(KINDS)}")
            continue
        if e["kind"] == "same-as":
            if e.get("of") not in funcs:
                errs.append(f"{n}: same-as needs `of` = an entry of the plain function")
            continue
        if "method" not in e or headings(root, e["method"]) is None:
            errs.append(f"{n}: method file is missing; write docs/methods/<module>.md")
        elif not headings(root, e["method"]):
            errs.append(f"{n}: heading of `{e['method']}` is missing; write the section")
        for r in e.get("refs", []):
            if r.get("work") not in works:
                errs.append(f"{n}: ref names no work `{r.get('work')}`; add it to works.toml")
                continue
            if r.get("read") not in READ_RANK:
                errs.append(f"{n}: read must be direct, via or none")
            if r.get("role") not in ROLES:
                errs.append(f"{n}: role must be one of {sorted(ROLES)}")
            if r.get("read") == "via" and r.get("via") not in works:
                errs.append(f"{n}: via is missing; name the work that was read")
            if r.get("read") in ("direct", "via") and r.get("locator", "missing") in ("", "missing"):
                errs.append(f"{n}: a direct or via ref needs a locator (page, section or equation)")
    for k, w in works.items():
        if w.get("kind") not in WORK_KINDS or not w.get("title") or "authors" not in w:
            errs.append(f"{k}: work needs kind, authors and title")
    for n in found:
        e = lookup(funcs, n)
        if e is not None and complete(funcs, works, n) and n in gaps:
            errs.append(f"{n}: complete function is in docs/missing-citations.txt; remove the line")
        if e is not None and not complete(funcs, works, n) and n not in gaps:
            errs.append(f"{n}: not complete; add `{n}<TAB>reason` to docs/missing-citations.txt")
    for n in gaps:
        if n not in found:
            errs.append(f"{n}: gap name does not exist in src/")
        if n not in first:
            errs.append(f"{n}: gap name is not in docs/bibliography/first-gaps.txt; the list only gets shorter")
    errs += spec_problems(root, funcs, works)
    if errs:
        return errs
    total = sum(1 for n in found if lookup(funcs, n) is not None)
    done = sum(1 for n in found if complete(funcs, works, n))
    want = {}
    want[root / "docs/bibliography/works.bib"] = gen_bib(works)
    want[root / "docs/pages/bibliography.md"] = gen_page(funcs, works, (done, total))
    want.update(gen_rustdoc(root, funcs, works, found))
    for rel, fn in (("docs/pages/functions.md", lambda: gen_functions_md(root, funcs, works)),
                    ("README.md", lambda: gen_readme(root, (done, total)))):
        t = fn()
        if t is not None:
            want[root / rel] = t
    return [], want


def spec_problems(root, funcs, works):
    rank = {}
    for e in funcs.values():
        for r in e.get("refs", []):
            rank[r.get("work")] = max(rank.get(r.get("work"), 0), READ_RANK.get(r.get("read"), 0))
    errs = []
    for p in sorted((root / "spec").glob("*.yaml")) if (root / "spec").exists() else []:
        for blk in re.split(r"(?m)^\s+- source:", p.read_text(encoding="utf-8"))[1:]:
            w = re.search(r"(?m)^\s+work:\s*(\S+)", blk)
            r = re.search(r"(?m)^\s+read:\s*(\S+)", blk)
            if w and w.group(1) not in works:
                errs.append(f"{p.name}: spec citation names no work `{w.group(1)}`")
            elif w and r and READ_RANK.get(r.group(1), 0) > rank.get(w.group(1), 0):
                errs.append(f"{p.name}: read `{r.group(1)}` is more than the register says for {w.group(1)}")
    return errs


def main(argv):
    root = pathlib.Path(__file__).resolve().parent.parent
    if "--root" in argv:
        root = pathlib.Path(argv[argv.index("--root") + 1])
    res = problems(root)
    if isinstance(res, list):
        for e in res:
            print("bibliography: " + e)
        return 1
    errs, want = res
    if "--write" in argv:
        for p, t in want.items():
            p.parent.mkdir(parents=True, exist_ok=True)
            p.write_text(t if t.endswith("\n") else t + "\n", encoding="utf-8")
        print(f"bibliography: wrote {len(want)} files")
        return 0
    bad = [p for p, t in want.items()
           if not p.exists() or p.read_text(encoding="utf-8").rstrip("\n") != t.rstrip("\n")]
    for p in bad:
        print(f"bibliography: {p.relative_to(root)} differs from the output of --write; run --write")
    if bad:
        return 1
    print("bibliography: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
