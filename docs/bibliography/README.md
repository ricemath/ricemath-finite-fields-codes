# Bibliography register

Every public function shows where its method comes from and how it works inside. The register is
checked by `python3 -I tools/bibliography.py --check` (a step of `tools/gate.sh`). The command
`python3 -I tools/bibliography.py --write` writes the files that come from it; do not edit those by hand.

## Files

- `works.toml`: one table per work, keyed by first author and year (`[brent1973]`). Keys: `kind`
  (paper, book, standard, report, dataset, web, code), `authors` (list), `title`, `year`, and when they
  exist `container`, `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`. `checked` says where
  the data were checked and the date, or "no".
- `functions.toml`: one table per public function, `["name"]` or `["Type::method"]`; `["Type::*"]` covers
  the plain `const` accessors of a type. Keys: `kind`, `method` (`docs/methods/<module>.md#<heading>`),
  `refs` (list of `{work, locator, read, via, role}`) and `note`.
  - `read` is `direct`, `via` (then `via` is the key of the work that was read) or `none`.
  - `role` is formula, algorithm, constants, range or see-also.
  - `kind` is published, textbook, derived, definition, algorithm, constants or same-as (a bulk, `_u`,
    `_into` or typed form; `of` names the plain function and there are no refs).
- `../methods/<module>.md`: one section per function that is not same-as: what it calculates, the
  equation, the steps the code does, the valid range and errors, and the derivation or source.
- `../missing-citations.txt`: `name<TAB>reason` for each function that is not complete.
- `first-gaps.txt`: the names at the start. It only gets shorter.
- `works.bib` and `../pages/bibliography.md`: written files.

## Complete

A function is complete when it is `definition` or `derived` with a method section that holds the
definition or a full derivation from stated starting equations; or another kind with one ref that has a
locator and `read` direct or via; or `same-as` a complete function. Fitted coefficients cannot be derived.
A work that nobody read has `read = "none"` and `locator = "missing"`; its function stays in the gap list.

## Sources rule

Use only public academic papers, government publications and open source works whose licence fits
MIT OR Apache-2.0 (see `AGENTS.md`). Write "the formula is published in ...", never that a paper makes a
work public domain.

## Check

`--check` fails, with the name and what to write, when: a public function has no entry and is not in the
gap list; a complete function is in the gap list; a gap name is not in `first-gaps.txt`; a name does not
exist in `src/`; a ref names no work; `via` or a heading is missing; a direct or via ref has no locator; a
written file differs from what `--write` gives; or a spec citation of a work says `read` more than the
register does. A spec citation of a publication carries `work: <key>`.
