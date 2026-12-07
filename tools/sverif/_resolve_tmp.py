import sys
path = sys.argv[1]
choices = sys.argv[2].split(",")
out = []
state = 0
i = 0
o = []
t = []
for line in open(path).read().splitlines(True):
    if line.startswith("<<<<<<< "):
        state = 1
        o = []
        t = []
        continue
    if line.startswith("=======") and state == 1:
        state = 2
        continue
    if line.startswith(">>>>>>> ") and state == 2:
        c = choices[i]
        i += 1
        out += o if c == "o" else t if c == "t" else o + t
        state = 0
        continue
    (o if state == 1 else t if state == 2 else out).append(line)
open(path, "w").write("".join(out))
