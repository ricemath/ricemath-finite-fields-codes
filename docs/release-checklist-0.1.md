# Release 0.1.0 checklist

Release preparation is local. `publish = false` remains set. The owner performs the publication
steps below after reviewing the scope decisions; no publication, tag, or push was run in this row.

## Owner steps

Run these from the repository root, in order. Expected output describes success; Cargo may also
print registry, metadata, or packaging warnings. Review warnings before proceeding.

| Step | Command | Expected output / review |
|---|---|---|
| Check licences and provenance | `cat LICENSE-MIT LICENSE-APACHE NOTICE PROVENANCE.md` | MIT and Apache-2.0 texts, third-party notice, and the provenance statement; confirm the licence and source restrictions. |
| Check declared licence | `cargo metadata --offline --no-deps --format-version 1` | Package `ricemath-finite-fields-codes` at `0.1.0`, licence `MIT OR Apache-2.0`, no dependencies, and publication disabled. |
| Review the package list | `cargo package --list --allow-dirty --offline` | Paths include fixtures, test helpers, validation report, examples, and this checklist; compare with the verified inventory below. |
| Enable publication | Edit `Cargo.toml` to remove `publish = false`; then run `git diff -- Cargo.toml` | The diff removes the publication guard; version remains `0.1.0`. This is an owner action. |
| Record the approved release | `git add Cargo.toml Cargo.lock` then `git commit -m 'Release 0.1.0'` | A commit containing the reviewed publication change; first ensure all release files are committed so Cargo sees a clean tree. |
| Validate the publish archive | `cargo publish --dry-run` | Packaging and verification succeed, with an upload aborted because of the dry run. This may need registry network access. |
| Publish when approved | `cargo publish` | Upload and registry confirmation for `ricemath-finite-fields-codes 0.1.0`. Owner only. |
| Tag the release commit | `git tag -a v0.1.0 -m 'Release 0.1.0'` then `git show --no-patch v0.1.0` | Tag `v0.1.0` points at the approved release commit. |
| Push the approved release | `git push` then `git push origin v0.1.0` | The configured branch and the new `v0.1.0` tag reach the owner's remote. |

## Decisions still open for the owner

These are scope decisions from `PLAN.md`, not expanded by this release preparation.

1. Cut 1: prime `p < 2^32`, polynomial degree at most 64, fixed stack buffers, extension modulus
   degree at most 32. Confirm that these size limits suit the first release.
2. Cut 2: Reed-Solomon over prime fields only, with `n` dividing `p - 1`; GF(2^m) Reed-Solomon
   remains later work on top of `ext`.
3. Cut 3: BCH is binary, primitive, narrow-sense, length at most 63; Hamming and Reed-Muller
   remain binary with words in `u64`.
4. Cut 4: bounded-distance decoders, returning a correction within the radius or `DecodingFailure`;
   list decoding and erasures remain out of scope.
5. Cut 5: weight distributions enumerate at most `2^24` messages; no Gray-code or dual-side speedups.
6. Cut 6: first irreducible/primitive searches use design point C7's fixed order; no Conway tables.
7. Cut 7: later work includes the excluded D8 items, GF(2^m) Reed-Solomon, erasures, Goppa, Golay,
   quadratic-residue constructors, linear-programming bounds, LDPC, convolutional codes, Python,
   C ABI, other languages, and the platform matrix.

The D8 subset includes dense GF(p) polynomials, schoolbook products, Euclidean gcd, square-free,
distinct-degree and Cantor-Zassenhaus factoring, without bigint. It excludes Z/Q polynomials,
Zassenhaus/Hensel lifting, fast multiplication, resultant APIs, sparse or larger polynomials,
Berlekamp matrices, and extension-field coefficients. Expanding it needs D1 or a new owner decision.
The owner should confirm this subset before publishing.

The overlap check is still open: review `reed-solomon`, `reed-solomon-erasure`, `galois_2p8`,
`gf256`, and `ff`, while respecting the source denylist in `AGENTS.md`. No network comparison was
performed here. The seed's statement about the toolkit's distinct scope is not a verified market
survey. MSRV 1.85, the optional microcontroller target, performance, and a CI workflow remain
owner checks as described in `PLAN.md`.

## Verification in this row

The Rust test `tests::version_is_set` in `src/lib.rs` proves the following criteria in both modes:

- Given the release documents, when the README rows are compared with the validation report,
  then all 69 fixture functions have matching value and error counts.
- Given the package metadata, when the version fields are inspected, then they are `0.1.0` and
  the publication guard is still present.
- Given this checklist, when the required owner commands and recorded package result are read,
  then the owner steps and package verification result are present.

- `nice -n 10 cargo package --list --allow-dirty --offline`: exit 0.
  Last stdout line: `tools/oracle/gen_fixtures.py`.
  Package inventory: PASS. All 7 files currently under `tests/fixtures/`, `docs/`,
  `tests/common/`, and `examples/` are listed, including `tests/fixtures/values.tsv`,
  `tests/fixtures/MANIFEST`, `docs/validation-report.json`, and this checklist.
  No fixture or documentation file needed by a test or example is missing.
- `nice -n 10 tools/gate.sh`: exit 0. Last line: `GATE GREEN`.
  Default and no_std tests, doctests, report replay, lint, documentation, and the
  `thumbv7em-none-eabihf` build all passed.
- The focused version test first failed on `0.0.0`, before release metadata was updated.
