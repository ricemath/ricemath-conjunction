"""Write csharp/README.md from docs/pages/functions.md, csharp/tools/readme_head.md and the C# signatures.

Run from the repository root: python3 -I csharp/tools/gen_readme.py
"""
import re

LABELS = ("In plain words", "Inputs", "Result", "It fails when", "Errors")
src = open('csharp/src/Conjunction.g.cs').read() + open('csharp/src/Hand.cs').read()
sigs = {}
for m in re.finditer(r"public static (?:unsafe )?(\S+) (\w+)\(([^)]*)\)", src):
    ret, name, args = m.groups()
    if 'F32' in ret or 'float' in ret or 'F32' in args or 'float' in args:
        continue
    sigs[name] = f"{ret} {name}({args})"
fn = open('docs/pages/functions.md').read()
java = open('java/README.md').read()
lang = re.search(r"^\*\*Languages:\*\*.*$", java, re.M).group(0)
old = "[C# and .NET (under construction)](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/pages/under-construction.md#csharp)"
new = "[C# and .NET](https://github.com/ricemath/ricemath-conjunction/blob/main/csharp/README.md)"
lang = lang.replace(old, new)
footer = java[java.index("---\n**[justanyone"):]
head = open('csharp/tools/readme_head.md').read().replace("@@LANGUAGES@@", lang)
tailtext = open('csharp/tools/readme_tail.md').read()


def norm(s):
    return s.replace('_', '').lower()


parts = re.split(r"^### (.*)$", fn, flags=re.M)
out = []
for i in range(1, len(parts), 2):
    h, body = parts[i], parts[i + 1].split("\n## ")[0]
    cands = [n for n in sigs if norm(n) == norm(h)]
    if not cands:
        continue
    keep = []
    for b in re.split(r"\n(?=\*\*[^*]+:\*\*)", body):
        m = re.match(r"\s*\*\*([^*:]+):\*\*", b)
        if m and m.group(1) in LABELS:
            keep.append(b.strip())
    c = cands[0]
    out.append(f"### {c}\n\n{keep[0]}\n\n```csharp\n{sigs[c]}\n```\n\n" + "\n\n".join(keep[1:]) + "\n")

open('csharp/README.md', 'w').write(head + "\n".join(out) + "\n" + tailtext + "\n" + footer)
