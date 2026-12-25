# Reed-Solomon codes over GF(2^m)

Row `FFCODES-REED-SOLOMON-OVER-GF-2-M-RS`. Rust module `src/rs_gf2m.rs`, tests `tests/rs_gf2m.rs`,
rows `tests/data/rs_gf2m.tsv` (made by `tools/oracle/gen_rs_gf2m.py`), spec `docs/expansion/rs_gf2m.spec.yaml` (not in `spec/`: every file there joins the per-binding verification of `tests/sverif.rs`, which the language tasks extend).
The names are in the module `ricemath_finite_fields_codes::rs_gf2m`, not at the crate root, so
that the other languages (later tasks) add them when they are ready.

## Signatures (u16 symbols; `Gf2m` is `Copy`)

```text
Gf2m::new(m: usize, polynomial: u32) -> Result<Gf2m, Error>
Gf2m::{m, polynomial, order}(self) -> usize | u32 | usize
Gf2m::add(self, a: u16, b: u16) -> Result<u16, Error>
Gf2m::mul(self, a: u16, b: u16) -> Result<u16, Error>
Gf2m::pow(self, a: u16, e: u64) -> Result<u16, Error>
Gf2m::inv(self, a: u16) -> Result<u16, Error>
Gf2m::fill_tables(self, exp: &mut [u16], log: &mut [u16]) -> Result<(), Error>
Gf2m::mul_tables(self, exp: &[u16], log: &[u16], a: u16, b: u16) -> Result<u16, Error>
rs2m_generator(field: Gf2m, parity: usize, first_root: usize, out: &mut [u16]) -> Result<usize, Error>
rs2m_encode(field, n, k, first_root, message: &[u16], out: &mut [u16], scratch: &mut [u16]) -> Result<(), Error>
rs2m_syndromes(field, n, k, first_root, word: &[u16], out: &mut [u16]) -> Result<(), Error>
rs2m_decode(field, n, k, first_root, word: &[u16], erasures: &[usize], out: &mut [u16], scratch: &mut [u16]) -> Result<usize, Error>
rs2m_encode_bytes / rs2m_syndromes_bytes / rs2m_decode_bytes: the same with u8 word symbols (m = 8 only)
```

Order of symbols: `word[i]` is the coefficient of `x^i`; the highest power is the last entry. A
systematic word has the `n - k` parity symbols first, then the message. `g(x) = prod_{i<parity}
(x - a^(first_root + i))`, `a = x`; `S_i = word(a^(first_root + i))`. Scratch sizes: encoder
`2 (n - k) + 1`, decoder `8 (n - k + 1)` entries. `out` is written only when decoding succeeds; a
failure is `Error::DecodingFailure` and `word` is never changed.

## Accuracy

The crate is exact: there is no float type and no tolerance. The measured agreement with the
independent oracle is bit for bit: all 1 600 generated rows (field products, inverses, powers,
primitivity, generators, encoding, syndromes, decoding with errors and erasures, and exhaustive
codeword search for the failure rows) match. Exhaustive: for `m = 4`, `n = 15`, `k = 11`, every
pattern of 1 and 2 errors for `first_root` 0 and 1. For `m = 8` random mixes of `v` errors and
`e` erasures up to `2v + e = parity` decode to the sent word, and beyond it the result is either a
failure or a code word.

## Left out, with the reason

- `_u`, `_propagate` and `_f32` versions: the crate has no float type and no uncertainties, so no
  first-order rule exists for an exact finite-field function.
- `libm`: not used; the crate has no dependency (AGENTS.md section 1.4).
- Root export (`pub use`) and the C, Python, Go, Java, C#, wasm, MATLAB, Excel, COBOL, Fortran, Ada
  and Perl versions: the task says to leave `capi/` and the language folders to the next tasks.
  Their pages list the functions as not in this language until then.
- Table-based encode and decode: `fill_tables` and `mul_tables` give a faster product, but the
  codec itself uses the table-free product so that it needs no caller memory beyond `scratch`.
- Duplicate-free check of `erasures` costs `O(f^2)`; `f` is at most `n - k`.

## Languages that have the functions now

- Rust: all functions.
- C (`capi/`, header `ricemath_finitefieldscodes.h`): all 13 functions, named `gf2m_*` and `rs2m_*`. The field is the pair `m`, `polynomial`. Tests: `capi/tests/rs2m_replay.rs` replays `tests/data/rs_gf2m.tsv` and tests invalid input.
- Go (`go/rs_gf2m.go`, tests `go/rs_gf2m_test.go`) and Ada (`ada/src/ricemath_finite_fields_codes-rs_gf2m.ads`, tests `ada/tests/src/rs_gf2m_tests.adb`): all 13 functions as native ports; the scratch arguments are dropped, as both languages allocate. Both replay `tests/data/rs_gf2m.tsv` and test invalid input.
- WebAssembly and JavaScript (`wasm/`, call numbers 60 to 72, names `gf2mAdd` to `rs2mDecodeBytes`): all 13 functions; no `scratch` argument. Tests: `wasm/tests/rs_gf2m.mjs` replays `tests/data/rs_gf2m.tsv` and tests invalid input.
- The Excel add-in: not yet (it needs 13 cell functions with their metadata, page sections and tests).
- C#, Java, Python, Perl, MATLAB and Octave, R, Fortran, COBOL and the Excel XLL: not yet. Their pages list the functions as not in this language until a later task adds them.
