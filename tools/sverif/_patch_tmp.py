T = {}
for line in open("tools/sverif/_r_t.md"):
    if line.startswith("| D"):
        T[line.split(" |")[0]] = line.rstrip("\n")
p = "docs/sverif/report.md"
rows = open(p).read().split("\n")
take = ("| D2.10", "| D2.11", "| D2.12", "| D3.19", "| D4.12", "| D4.13", "| D4.14")
old = "Fresh generator coverage is limited to the five normal functions and nine Pc APIs;"
new = ("Fresh generator coverage is limited to the five normal functions, nine Pc APIs "
       "and the RTN/ellipsoid extensions;")
for i, row in enumerate(rows):
    key = row.split(" |")[0]
    if key in take:
        rows[i] = T[key]
    elif row.startswith("| D2.") and old in row:
        rows[i] = row.replace(old, new)
    elif row.startswith("| Rust core verification"):
        rows[i] = row.replace("F4 shape-property contradiction",
                              "F4 shape-property contradiction; F5 tangent-root mismatch")
open(p, "w").write("\n".join(rows))
for i, row in enumerate(rows):
    if row.startswith(("F1 ", "The generator was run")):
        print(i, row)
