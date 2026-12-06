Previously not caught: 23; killed by this row: 2; equivalent: 21.

The locations below use the supplied source line and column numbers; production code is unchanged.
`tests/mutants_6_poly_hamming.rs::generator_reports_full_required_capacity` checks
all capacities below five for the GF(7) length-six, dimension-two generator.
The required degree is four, so every short-buffer error must name five coefficients;
the two mutations of the early capacity check report a smaller requirement.
The other tests check exact polynomial endpoints, the 64-bit extended Hamming boundary,
and majority/transform ties without changing fixtures.

| Location | Mutation | Classification and code fact |
|---|---|---|
| `ext.rs:505:63`, `norm` | `+` to `*` | Equivalent: including pivot row `k` only clears that row after its determinant factor and row copy have been saved, and subsequent pivots use rows strictly below it. |
| `ext.rs:538:65`, `min_poly` | `+` to `*` | Equivalent: reducing the outer matrix from 33 rows to 32 removes an unused zero row, since all matrix operations take at most `m <= 32` rows. |
| `hamming.rs:81:88`, `encode` | `!=` to `==` | Equivalent: complementing the tested word bits toggles each parity sum an even `2^(r-1)` times, since `r >= 2`. |
| `hamming.rs:165:47`, `hamming_syndrome` | `!=` to `==` | Equivalent: XOR of every position from 1 through `2^r-1` is zero for `r >= 2`, so complementing the selected positions preserves the syndrome. |
| `hamming.rs:233:13`, `extended_hamming_encode` | `\|` to `^` | Equivalent: `encode` only sets bits below the appended overall parity bit, so the operands are disjoint. |
| `hamming.rs:264:20`, `extended_hamming_decode` | `&` to `^` | Equivalent: XOR with the low-bit mask complements the lower word and the XOR of all lower positions is zero, while bits above that mask are never inspected for the syndrome. |
| `hamming.rs:267:46`, `extended_hamming_decode` | `!=` to `==` | Equivalent: complementing the selected lower positions preserves their XOR because the XOR of all positions is zero. |
| `poly.rs:209:36`, `mul_buf` | `-` to `+` | Equivalent: the two extra output degrees have empty summation ranges and setting their coefficients to zero does not extend `Buf`. |
| `poly.rs:209:36`, `mul_buf` | `-` to `/` | Equivalent: the one extra output degree has an empty summation range and setting its coefficient to zero does not extend `Buf`. |
| `poly.rs:210:43`, `mul_buf` | `-` to `+` | Equivalent: lowering the summation start adds only terms with `b.coeff(k-i) == 0` beyond the length of `b`. |
| `poly.rs:210:43`, `mul_buf` | `-` to `/` | Equivalent: lowering the summation start adds only a term with `b.coeff(k-i) == 0` beyond the length of `b`. |
| `poly.rs:211:32`, `mul_buf` | `-` to `+` | Equivalent: raising the summation end adds only terms with `a.coeff(i) == 0` beyond the length of `a`, and `i <= k` still prevents subtraction underflow. |
| `poly.rs:211:32`, `mul_buf` | `-` to `/` | Equivalent: raising the summation end adds only a term with `a.coeff(i) == 0` beyond the length of `a`, and `i <= k` still prevents subtraction underflow. |
| `reed_muller.rs:264:41`, `rm_decode` | `\|` to `^` | Equivalent: `base & mask == 0` and `sub` is a subset of `mask`, so `base` and `sub` have disjoint bits. |
| `reed_muller.rs:275:25`, `rm_decode` | `>` to `>=` | Equivalent: equality has already returned `DecodingFailure` in the immediately preceding condition. |
| `reed_muller.rs:380:63`, `decode_transform` | `/` to `*` | Equivalent: both callers zero the unused scores and chunks partition the power-of-two active prefix, so extra chunks only transform zeros outside that prefix. |
| `reed_muller.rs:412:72`, `decode_transform` | `<` to `<=` | Equivalent: distinct affine messages give distinct codewords for `m >= 1`, so a candidate cannot equal a previously selected codeword. |
| `reed_muller.rs:415:79`, `decode_transform` | `\|` to `^` | Equivalent: the shifted message index has its low bit clear and `constant` is zero or one. |
| `reed_solomon.rs:118:34`, `rs_generator` | `+` to `*` | Killed: an empty output reports `needed: 4` instead of the required `needed: 5`. |
| `reed_solomon.rs:118:34`, `rs_generator` | `+` to `-` | Killed: an empty output reports `needed: 3` instead of the required `needed: 5`. |
| `reed_solomon.rs:172:22`, `rs_encode` | `<` to `<=` | Equivalent: the encoded polynomial has degree below `n`, so `c.coeff(n)` is already zero. |
| `rs_decode.rs:203:44`, `rs_decode_erasures` | `\|\|` to `&&` | Equivalent: degree below locator length cannot supply `length` roots, and an excessive locator length cannot describe a word inside the stated radius, so the later root/radius/syndrome checks reject it before writing output. |
| `rs_decode.rs:226:28`, `rs_decode_erasures` | `+=` to `*=` | Equivalent: with `f` erasures the locator contains their `f` distinct roots, hence successful root counting gives `errors <= length-f` and the earlier `2*length <= count+f` already implies the final radius check. |

Timeout audit (all 20 supplied mutations): a decreasing mathematical measure is
separate from an explicit iteration cap. A panic on arithmetic overflow is also
not an iteration cap. No production change is made here.

| Location | Mutation | Iteration limit and effect |
|---|---|---|
| `ext.rs:622:30`, `order` | `&&` to `\|\|` | No explicit cap: once `e` reaches zero, the divisibility condition stays true and the loop can repeat forever. |
| `ext.rs:623:19`, `order` | `/=` to `%=` | No explicit cap: reduction to zero leaves the divisibility and power-of-zero tests true for the identity element. |
| `hamming.rs:88:25`, `encode` | `<<=` to `>>=` | No explicit cap: the parity position reaches zero and remains zero while `0 <= n` stays true. |
| `poly.rs:74:9`, `Buf::degree` | return `Some(1)` | No explicit cap in consuming division/GCD loops: the fictitious degree prevents their usual descent or zero termination. |
| `poly.rs:99:9`, `Buf::trim` | replace with `()` | No explicit cap in consuming division/GCD loops: untrimmed leading zeros can prevent degree descent. |
| `poly.rs:99:24`, `Buf::trim` | `>` to `<` | No explicit cap in consuming division/GCD loops: the unsigned comparison disables trimming and can prevent degree descent. |
| `poly.rs:100:22`, `Buf::trim` | `-=` to `+=` | No explicit cap: increasing the length can continue past storage capacity since out-of-range coefficients read as zero. |
| `poly.rs:100:22`, `Buf::trim` | `-=` to `/=` | No explicit cap: dividing by one leaves the length unchanged when the last coefficient is zero. |
| `poly.rs:229:15`, `div_rem_buf` | `<` to `<=` | No explicit cap in division or consuming GCD loops: premature division termination can preserve a nonzero equal-degree remainder and prevent Euclidean descent. |
| `poly.rs:232:24`, `div_rem_buf` | `-` to `+` | No explicit cap: the wrong shift can leave the leading remainder term uncancelled. |
| `poly.rs:236:45`, `div_rem_buf` | `+` to `*` | No explicit cap: reading the wrong remainder coordinate can prevent leading-term cancellation. |
| `poly.rs:236:45`, `div_rem_buf` | `+` to `-` | No explicit cap: wrong coordinates can prevent cancellation or cause arithmetic underflow. |
| `poly.rs:237:25`, `div_rem_buf` | `+` to `*` | No explicit cap: writing the wrong remainder coordinate can leave its leading term unchanged. |
| `poly.rs:237:25`, `div_rem_buf` | `+` to `-` | No explicit cap: wrong coordinates can prevent cancellation or cause arithmetic underflow. |
| `poly.rs:286:27`, `pow_mod_buf` | `==` to `!=` | Bounded locally: the exponent loop has at most 64 iterations and unmutated division reduces degree, but this does not bound callers consuming the wrong result. |
| `reed_muller.rs:250:19`, `rm_decode` | `-=` to `/=` | No explicit cap: dividing `start` by one leaves the while-loop state unchanged. |
| `reed_muller.rs:268:32`, `rm_decode` | `-` to `+` | No explicit cap: for mask 2 the subset state can remain 2 forever. |
| `reed_muller.rs:268:32`, `rm_decode` | `-` to `/` | No explicit cap: division by one preserves a nonzero subset state. |
| `reed_muller.rs:268:37`, `rm_decode` | `&` to `^` | No explicit cap: for mask 1 the subset state remains 1 forever. |
| `reed_muller.rs:268:37`, `rm_decode` | `&` to `\|` | No explicit cap: for mask 1 the subset state remains 1 forever. |

Verification used cargo-mutants 27.1.0 with two workers. Selecting the 43 supplied
mutations and running the affected module tests plus the existing and new mutation
regressions produced 21 original survivors, both generator mutations caught,
19 timeouts, and the formerly timed-out `pow_mod_buf` mutation caught.
The existing long `single_errors_and_distances` test was skipped for this scan;
the repository gate runs it. All new tests together passed in 0.50 seconds.

The tool also emitted the following two struct-field deletions despite the function
filter, bringing this scan to 45 mutations. Both initially appeared missed because
this module-only run omitted the existing factor regression suite; a separate run
with `tests/mutants_2_factor_poly.rs` caught both.

| Location | Mutation | Reason and verification |
|---|---|---|
| `factor.rs:77:9`, `entry` | delete `len` | This is not equivalent because defaulting the factor length to zero corrupts its polynomial metadata, which the existing factor-metadata regression observes. |
| `factor.rs:78:9`, `entry` | delete `multiplicity` | This is not equivalent because defaulting multiplicity to zero loses the factor exponent, which the existing factor-metadata regression observes. |

The full unfiltered 583-mutation run was attempted but not completed within the
session budget: initial scratch storage failed, and complete-suite rebuilds were
too slow. The completed scan covers every mutation supplied in the task, rather
than claiming a new exhaustive mutation inventory for these modules.

The repository gate passed every check before its final XLL Wine harness, including
standard/no_std Rust tests and all binding replays. The final harness could not
start: `wineserver` tried to create its server directory under the read-only
`/run/user/1000/wine`. Redirecting the writable cache fixed an earlier Go-lint
cache failure, but setting a writable `XDG_RUNTIME_DIR` did not redirect Wine.
The standalone harness reproduced the same failure, so `GATE GREEN` was not
obtained in this environment; no gate check or production code was weakened.
