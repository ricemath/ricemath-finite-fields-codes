# PLAN: ricemath-finite-fields-codes

Status: 0.1.0 ready for the owner's publish. All rows below are done; nothing is published.
Row keys are written by their tails (the service adds the project prefix `FFCODES-`). Plan source: the owner's
`ricemathplan` directory (domains/disc-discrete-esoteric.md row DISC-4; 08-owner-decisions.md;
14-citations-and-validation.md; 29-lint-standard-and-refactory.md) and `ricemath-plan/docs/deferred.md`
(item D8).

## Scope of release 0.1: a first slice of plan row DISC-4

Plan row DISC-4: "GF(p^m) arithmetic with any modulus, polynomial factoring over GF(p) (deferred D8
subset), linear codes: Hamming, BCH, Reed-Solomon, Reed-Muller, weight enumerators, MacWilliams
identity, code bounds". Release 0.1 takes all of these, in fixed small sizes:

- `field` (seed): GF(p) for a prime `p < 2^32`: `+ - * /`, power, inverse, multiplicative order,
  least primitive root, a deterministic prime test.
- `poly` (seed): dense polynomials over GF(p) of degree up to `MAX_DEGREE = 64`: sum, difference,
  scaling, product, division with remainder, monic gcd, value, derivative, product and power modulo
  a polynomial.
- `ext`: GF(p^m) = GF(p)[x]/(f) for any monic modulus of degree 1 to 32: arithmetic, inverse, power,
  Frobenius, trace and norm.
- `irreducible`: Rabin's irreducibility test, the order of `x`, the primitive test, the first
  irreducible and the first primitive polynomial of a degree.
- `sqfree`, `factor`: square-free, distinct-degree and equal-degree (Cantor-Zassenhaus)
  factorization; the complete factorization into monic irreducibles.
- `hamming`: binary Hamming and extended Hamming codes, `r = 2..=6`.
- `reed_muller`: binary Reed-Muller codes `RM(r, m)`, `m <= 6`, with Reed's majority decoder.
- `weights`: the weight distribution of a linear code over GF(p), Krawtchouk values, the MacWilliams
  identity.
- `bounds`: sphere volume, Singleton, Hamming, Gilbert-Varshamov, binary Plotkin, Griesmer.
- `reed_solomon`, `rs_decode`: Reed-Solomon codes over GF(p) (`n | p - 1`, `n <= 64`): generator,
  systematic encoder, syndromes, Berlekamp-Massey/Chien/Forney decoder.
- `bch`, `bch_decode`: binary primitive narrow-sense BCH codes, `n = 2^m - 1`, `m = 2..=6`.

### The D8 subset (plan row DISC-4 names "deferred D8 subset")

D8 in `ricemath-plan/docs/deferred.md` is "polynomial arithmetic over Z, Q, finite fields: fast
multiplication, factoring (Berlekamp, Cantor-Zassenhaus, Zassenhaus), GCD, resultants", marked "Needs
D1" (fast bigint). The owner decisions of that file (2026-10-19) hold for it: licence `MIT OR
Apache-2.0`; written from papers and textbooks; no LGPL or GPL source read, translated or run (FLINT,
NTL, PARI/GP, GMP and the others); no LGPL oracle output; the provenance statement in `PROVENANCE.md`.
Release 0.1 stays inside D8 and does not need D1:

- In: dense polynomials over GF(p) only, `p < 2^32`, degree at most 64, coefficients in `u32` and
  products in `u64` (no bigint); schoolbook product; Euclid's gcd; square-free, distinct-degree and
  Cantor-Zassenhaus factoring. Exponents such as `p^d` are never formed: powers go through repeated
  Frobenius steps (`pow_mod` with `e = p`).
- Out (later, with D1 or a new owner decision): polynomials over Z and Q, Zassenhaus/Hensel lifting,
  fast (Karatsuba, FFT) multiplication, resultants and subresultants as API, sparse polynomials, large
  degrees, Berlekamp's matrix method, extension-field coefficients of polynomials. The owner's
  decision D8 in 08-owner-decisions.md (outward posts) is not touched: nothing is posted or
  published.

### Why the crate is still worth it (overlap note of DISC-4: "check `reed-solomon` crates")

1. Rust has Reed-Solomon crates for GF(2^8) storage and network use; none of them (as far as the seed
   session knows; there was no network to check) is a coding-theory toolkit with BCH, Reed-Muller,
   weight enumerators, MacWilliams and bounds next to GF(p) polynomial factoring.
2. `no_std`, no allocation, no dependency at all: it runs on a microcontroller and in WebAssembly.
3. Every value is exact and every function has fixtures from two routes (definitions in Python
   integers and an independent search or sympy), with provenance; a published validation report.
4. The same specs and fixtures carry the C ABI, TypeScript and Go ports later (D19, D20).
5. The check of the existing crates (`reed-solomon`, `reed-solomon-erasure`, `galois_2p8`, `gf256`,
   `ff`) is open for the owner: the seed session had no network.

Owner rules: licence `MIT OR Apache-2.0`, copyright holder Kevin J. Rice; `no_std` with the default
feature `std`; no allocation; no unsafe code; `publish = false` until the owner publishes; no
dependency (an exact integer crate needs no libm), no dev-dependency, no other ricemath crate.

Cuts of this slice (2026-12-01), each a decision the owner can change:

1. `p < 2^32` and degree at most 64 (fixed stack buffers of `2 MAX_LEN` coefficients). GF(p^m) moduli
   of degree at most 32.
2. Reed-Solomon codes over prime fields only (`n | p - 1`); GF(2^m) Reed-Solomon (the storage case)
   is later, on top of `ext`.
3. BCH codes binary, primitive, narrow-sense only, `n <= 63`; Hamming and Reed-Muller binary only,
   words in a `u64`.
4. Decoders are bounded-distance decoders: they return the codeword within the correction radius or
   `DecodingFailure`; no list decoding. Erasure decoding is present in the tree:
   `src/rs_decode.rs::rs_decode_erasures` (Reed-Solomon errors and erasures over prime fields).
5. `weight_distribution` enumerates `p^k <= 2^24` messages; no Gray-code or dual-side speed-ups.
6. `first_irreducible` and `first_primitive` search in a fixed order (design point C7); no Conway
   polynomials (that table is data with its own terms).
7. Later, not in 0.1: the D8 items listed above; Goppa, Golay and
   quadratic-residue code constructors; the linear-programming bound; LDPC and convolutional codes;
   the platform matrix. Present in the tree (added after this cut was first written): Reed-Solomon over GF(2^m)
   (`src/rs_gf2m.rs`), erasure
   decoding (`src/rs_decode.rs::rs_decode_erasures`), the C ABI (`capi/`) and the Python binding
   (`python/`), and the other language ports that the rows below name.

## Design points

| # | Point |
|---|---|
| C1 | Exact integers only. No float, no tolerance, no `libm`, no dependency. Element `u32`, product `u64`; binary words and counts `u64`; bounds `u128`; Krawtchouk values `i128`. Every overflow is checked and gives `Error::Overflow`. |
| C2 | Fixed small sizes, caller buffers: `MAX_DEGREE = 64`, `MAX_LEN = 65`; `Factor` (a monic polynomial in `[u32; MAX_LEN]` with a count) for factor lists; `BinaryDecoded` for the binary decoders. Outputs go to caller slices; a function returns the used length and zeros the rest of the slice; a short slice is `BufferTooSmall` with the needed length. Internal scratch is the stack type `poly::Buf` (`2 MAX_LEN` coefficients). |
| C3 | `Fp` is a checked prime modulus (`Fp::new`). Element arguments of `Fp` methods are any `u32` (reduced first). Polynomial arguments are slices, lowest degree first, trailing zeros allowed; coefficients must be below `p` (else `InvalidInput`). |
| C4 | `Error` (one `#[non_exhaustive]` enum, `Display`, `core::error::Error`): `InvalidInput { name, reason }` (checked first, in the order of the signature unless the module doc says otherwise), `BufferTooSmall { name, needed }`, `NoInverse`, `NoValue { reason }`, `Overflow { reason }`, `DecodingFailure`. |
| C5 | Free functions per module, called by module path; the report row adds the root re-exports, so no function row edits `src/lib.rs`. `ext` has the type `ExtField` with methods. |
| C6 | Factor lists are canonical: monic factors sorted by degree, then by the integer `sum c_i p^i` of the lower coefficients. So the result does not depend on random or trial choices of the method. |
| C7 | Search order of `first_irreducible` / `first_primitive`: by the height (largest lower coefficient), then by the integer of the lower coefficients. For `p = 2` this is the plain integer order. A plain integer order would scan all `p` constants first (for example `x^4 + c` is never irreducible when `p = 3 mod 4`). |
| C8 | Codes: bit `i` of a binary word is coordinate `i`; symbol `i` of a Reed-Solomon word is the coefficient of `x^i`; encoders are systematic (parity in the low positions) except Hamming (parity at the power-of-two positions) and Reed-Muller (evaluation code). The module docs fix every convention. |
| C9 | The equal-degree split takes its trial polynomials from one splitmix64 sequence (seed 0). A sequence of small trial polynomials (`x`, `x + 1`, ...) did not split the degree-12 part of `x^64 + x + 1` over GF(2) in a minute in the oracle: the structured traces of small polynomials agree on all factors. |

## Fixture format: exact values (changed from the float crates)

The float crates (roots, qinfo, special) have two files (`values.tsv`, `values_f32.tsv`) with an oracle
value `o`, a `scale`, a factor `k` and a route X value `x`, and a test checks
`|y - o| <= k eps scale`. This crate has none of that:

- One file `tests/fixtures/values.tsv`; there is no f32 twin (no float type).
- Columns: `function` (`module::name`), `case`, `args` (`name=value` pairs in signature order, `;`
  between them; a list is `[a,b,...]`, lowest degree first for a polynomial), `error` (`-` or the
  error text), `out` (the result as `name=value` pairs; a factor list is `[coefficients]^count` joined
  by `|`), `routes` (the routes that gave this value, for example `O,S,X`).
- A test compares the text of its result with `out` by equality (`tests/common/mod.rs`, `replay`). No
  tolerance, no scale, no factor `k`, no float mirror (`mirror.py` does not exist here).
- The generator stops when two routes differ, and when a value row has fewer than two routes. Error
  rows (input checks, `Overflow`, `DecodingFailure`) may have route O only.
- Routes: O = `tools/oracle/formulas.py` (definitions and textbook methods in exact Python integers);
  S = `tools/oracle/brute.py` (search, linear systems, generating functions, the codeword before the
  errors; it does not import `formulas.py`); X = sympy 1.14.0 (`galoistools`, `ntheory`). P =
  properties in the test files.

Fixture rows: 3755 (3359 value rows, 396 error rows), all 69 functions of the plan.

## Sources and validation routes

No source text was read in the seed session, and nothing was downloaded: the code and the oracle are
written from the mathematics (definitions, Euclid, Rabin's test, Yun's square-free method, the
distinct-degree method, Cantor-Zassenhaus, Berlekamp-Massey, Chien, Forney, Reed's majority logic,
Krawtchouk/MacWilliams, the bound formulas). Each spec cites the books and papers with `read: none` and no
locator. No code of another library (sympy included) was read; sympy was called for values only.

| Route | What | Where |
|---|---|---|
| O | The definitions and the textbook method in Python integers | `tools/oracle/formulas.py`, the `out` column |
| S | A second way: brute-force search (irreducibility by trial division, factoring by trial division, nearest codeword, the order of `x` by stepping), linear algebra (Reed-Solomon parity from a Vandermonde system, minimal polynomials from linear dependencies), generating functions (Krawtchouk, MacWilliams substitution), Kronecker substitution (products), Newton power sums (trace), the Sylvester resultant (norm), the codeword before the errors (decoders) | `tools/oracle/brute.py`; the `routes` column |
| X | sympy 1.14.0: `isprime`, `mod_inverse`, `n_order`, `primitive_root`, `factorint`, `gf_*` of `galoistools` (`gf_mul`, `gf_div`, `gf_gcd`, `gf_pow_mod`, `gf_gcdex`, `gf_irreducible_p`, `gf_sqf_list`, `gf_ddf_zassenhaus`, `gf_factor`) | the generator; the `routes` column |
| P | Properties in the test files: field laws, `a = q b + r`, gcd divides, product rule, Rabin facts, factor products rebuild `f`, codewords have zero syndromes, minimum distances by search on small codes, MacWilliams twice is the identity, perfect codes meet the Hamming bound | the test files |

Route mix of the value rows: O,S 1757; O,S,X 497; O,X 1105. Error rows: 227 with route O only, 169 with two routes or more.

Hard cases in the fixtures: `p = 2`, `p = 4294967291` (the largest prime below `2^32`), `p = 2^31 - 1`;
elements and exponents at `u32::MAX` and `u64::MAX`; strong pseudoprimes (`3215031751`, `25326001`)
and Carmichael numbers; polynomials of degree 64 and products of degree 128; zero polynomials and
trailing zeros; p-th powers in characteristic p (`x^64 + 1 = (x + 1)^64` over GF(2), `f(x^3)` over
GF(3)); `x^64 + x + 1` over GF(2) (a structured split); Artin-Schreier polynomials `x^p - x - 1`;
irreducible but not primitive (`x^4 + x^3 + x^2 + x + 1`); a reducible GF(p^m) modulus (zero divisors,
`NoInverse`); GF(2^32) and GF((2^31 - 1)^4); `p^m - 1` above `u64` (`Overflow`); the extended Golay
`[24, 12, 8]` and ternary Golay `[11, 6, 5]` codes; MacWilliams results above `u64`; Krawtchouk
values above `i128`; Reed-Solomon codes with `n = 64` over GF(257) and GF(65537); decoder inputs
with 0, 1, `t`, `t + 1` and `n - k` errors; Plotkin's four cases and `NoValue`.

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator or `tests/common/`. A value is exact, so a row
either meets it or has a fault. If a row finds a fixture value that it believes is wrong (the module
doc and the definition disagree with the row), the author does not change the fixture and writes in
the commit message: the function, the fixture rows (arguments), the value the code gives, and the
step of the method that differs. The owner then decides on a new generator run.

## Rows

| Row (key tail) | Content | Depends on | Status |
|---|---|---|---|
| seed | Shared API, `field`, `poly`, oracle, fixtures, stubs, specs, lint, gate | - | done |
| EXT-FIELD-GF-P-M-ARITHMETIC | `ext`: `ExtField` and its methods | - | done |
| IRREDUCIBLE-AND-PRIMITIVE-TESTS | `irreducible` | - | done |
| SQUARE-FREE-AND-DISTINCT-DEGREE | `sqfree` | - | done |
| HAMMING-CODES | `hamming` | - | done |
| REED-MULLER-CODES | `reed_muller` | - | done |
| WEIGHT-DISTRIBUTION-AND-MACWILLIAMS | `weights` | - | done |
| CODE-SIZE-BOUNDS | `bounds` | - | done |
| REED-SOLOMON-ENCODE-AND-SYNDROMES | `reed_solomon` | - | done |
| BINARY-BCH-GENERATOR-AND-ENCODE | `bch` | - | done |
| FACTOR-EQUAL-DEGREE-AND-FULL | `factor` | square-free row | done |
| REED-SOLOMON-DECODE | `rs_decode` | Reed-Solomon row | done |
| BINARY-BCH-DECODE | `bch_decode` | BCH row | done |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `examples/validation_report.rs`, `docs/validation-report.json`, gate step | all rows above | done |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row | done |
| C-LIBRARY-1 to -9 | C library: 60 functions, error details, header, tests and checked document example | Rust core | done |
| WASM-1 to -5 | WebAssembly: module, JavaScript wrapper, types check and fixture replay, `docs/wasm.md`, checked Node example | C library | done |
| FFCODES-PYTHON-1 to -4 | Python: ctypes package, fixture replay with equal bits, thread test, `docs/python.md`, checked example | C library | done |

Each function row edits only its own module file and spec file and creates its own test file, so the
nine rows without a dependency run in parallel on disjoint files.

## Remaining owner checks and measurement limits

- All function modules are implemented; the tests replay all 69 fixture functions.
  `tests/replay_guard.rs` proves that the replay helper rejects wrong results.
- The check of the existing Reed-Solomon and finite-field crates is open for the owner (no network).
- Speed is not measured. The searches (`first_primitive` for a large `p`, the enumeration of
  `weight_distribution`) take time that grows fast with `p` and `k`; the fixtures stay small.
- The no_std build for `thumbv7em-none-eabihf` runs in the gate when the target is installed on the
  build box; `cargo test --no-default-features` runs the no_std mode on the host.
- The MSRV (1.85) is declared; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step.
- The ruff baseline (`tools/lint/ruff-baseline.toml`) lists the (file, code) pairs of the generator
  scripts and one of `tools/check_specs.py`; the refactory shrinks it.
- The generator takes about 25 seconds (system python 3.14.4 with sympy 1.14.0; the oracle venv has
  no sympy).
