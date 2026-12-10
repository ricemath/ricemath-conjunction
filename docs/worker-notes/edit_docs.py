p = 'docs/go.md'
s = open(p).read()
a = s.index('Use Go 1.24 or newer.')
b = s.index('Import it with:')
s = s[:a] + """Use Go 1.24 or newer. The module is `ricemath.com/conjunction`, package `conjunction`.
Install it from the module proxy:

```sh
go get ricemath.com/conjunction@latest
```

See [go/README.md](../go/README.md) for the package guide.

""" + s[b:]
s = s.replace("It is not published.\n", "The module path is `ricemath.com/conjunction`.\n")
open(p, 'w').write(s)
p = 'README.md'
s = open(p).read()
s = s.replace("Status: complete, not yet published. See [docs/go.md](docs/go.md).",
              "Install it with `go get ricemath.com/conjunction@latest`. See https://pkg.go.dev/ricemath.com/conjunction and [docs/go.md](docs/go.md).")
open(p, 'w').write(s)
