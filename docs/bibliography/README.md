# Bibliography register

Every public function shows where its method comes from and how it works inside. The files:

- `works.toml`: one table for each work, such as `[alfano2005]` (first author and year). Keys: `kind`
  (paper, book, standard, report, dataset, web, code), `authors`, `title`, `year`; when they exist
  `container`, `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`; `checked` = where the
  data were checked and the date, or "no". A check of the publication data does not mean the work was read.
- `functions.toml`: one table for each public function, `["name"]` or `["Type::method"]`
  (`["Type::*"]` covers the plain accessors of a type). Keys: `kind`, `method` (`docs/methods/<module>.md#<heading>`),
  `refs` (list of `{work, locator, read, via, role}`), `note`, and for `derived` the key `derivation_full = true`
  when the section holds a full derivation from stated equations.
  - `read` is `direct`, `via` (then `via` is the key of the work that was read) or `none`.
  - `role` is `formula`, `algorithm`, `constants`, `range` or `see-also`.
  - `kind` is `published`, `textbook`, `derived`, `definition`, `algorithm`, `constants` or `same-as`
    (a bulk, `_u`, `_into`, `_propagate` or typed form; `of` is the plain function; no refs).
- `docs/methods/<module>.md`: a section for each function that is not `same-as`.
- `docs/missing-citations.txt`: `name<TAB>reason`, one line for each function that is not complete.
- `first-gaps.txt`: the names that were gaps at the start. It only gets shorter.
- `works.bib`, `docs/pages/bibliography.md`, the `# References` part of each rustdoc, the `Sources`
  line of each function in `docs/pages/functions.md` and one README line are made by `--write`.

A function is complete when it is `definition`, or `derived` with a full derivation in its section; or it has
a ref with a locator and `read` of `direct` or `via`; or it is `same-as` a complete function. Fitted
coefficients cannot be derived. A paid standard is not a source (owner decision of 2026-12-25); no function
of the checked modules named one as its only source.

`python3 -I tools/bibliography.py --write` makes the generated files; `--check` (in the gate) fails with the
name and what to write. The checked modules are the list `SCOPE` in `tools/bibliography.py`.
