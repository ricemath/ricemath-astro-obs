# Bibliography register

This folder says where the method of each public function comes from. `python3 -I tools/bibliography.py --check` tests the register (the gate runs it). `--write` makes `works.bib`, `docs/pages/bibliography.md`, the `# References` part of each function's rustdoc and the counts line of `README.md`.

## Files

- `works.toml`: one table for each work, for example `[brent1973]` (first author and year). Keys: `kind` (paper, book, standard, report, dataset, web, code), `authors` (list), `title`, `year`; when they exist `container`, `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`; `checked` = where the data were checked and the date, or "no". A check of the publication data proves the data, not that the work was read.
- `functions.toml`: one table for each public function, `["name"]` or `["Type::method"]`; `["Type::*"]` covers the plain accessors of a type. Keys: `kind`; `method` = `docs/methods/<module>.md#<heading>`; `refs` = list of `{work, locator, read, via, role}`; `note`.
  - `read` is `direct`, `via` (then `via` = the key of the work that was read) or `none`. `role` is formula, algorithm, constants, range or see-also.
  - `kind` is published (a correlation or standard), textbook, derived (this repository derives it), definition (a definition or simple helper), algorithm, constants, or same-as (a bulk, `_u`, `_into` or typed form; `of` = the plain function; no refs).
- `docs/methods/<module>.md`: a section for each function that is not same-as: what it calculates, the equation with symbols and units, the steps that the code does, the valid range and errors, and the derivation or the source.
- `docs/missing-citations.txt`: `name<TAB>reason`, one line for each function that is not complete. `first-gaps.txt`: the names at the start; it only gets shorter.

## Complete

A function is complete when it is definition or derived, with the definition or a full derivation from stated starting equations in its section (the section holds a bold **Definition** or **Derivation** label); or another kind with one ref that has a locator and `read` direct or via; or same-as a complete function. Fitted coefficients cannot be derived.

## Rules

- Write what the code does. Never invent a reference, page or equation. A work that nobody read has `read: none` and `locator: "missing"`.
- Use only public academic papers, government publications and open source works whose licence fits MIT OR Apache-2.0 (owner decision of 2026-12-25, see AGENTS.md). A function whose only named source is a paid standard stays in the gap list with the reason "only a paid standard; closed by the owner's decision of 2026-12-25". Today no function is in that case.
- Write "the formula is published in ...". A paper does not make a work public domain.
- `--check` fails, with the name and what to write, when: a public function has no entry and is not in the gap list; a complete function is in the gap list; a gap name is not in `first-gaps.txt`; a name does not exist in `src/`; a ref names no work; `via` or a heading is missing; a direct or via ref has no locator; a written file differs from what `--write` gives.
