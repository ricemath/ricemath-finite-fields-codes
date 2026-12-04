Previously uncaught: 28; killed by this row: 6; equivalent: 22.

The locations below use the packet's source line numbers. Production code is unchanged.
The tests are in `tests/mutants_4_hamming_poly.rs`; expected results follow from
zero codewords, repetition-code ties, minimum distance, and input-check ordering.

| Killed location | Mutation | Regression and observable difference |
|---|---|---|
| hamming.rs:277 | `^` → `\|` | `extended_parity_error_is_removed` requires removal of an already-set overall parity bit, which OR leaves set. |
| irreducible.rs:210 | `+` → `*` | `search_checks_room_before_group_overflow` requires `BufferTooSmall` before GF(3) degree-64 group-order overflow when room is 64. |
| irreducible.rs:210 | `+` → `-` | The same test requires `BufferTooSmall` before group-order overflow when room is 63 or 64. |
| reed_muller.rs:272 | `*` → `/` | `majority_tie_is_a_decoding_failure` requires rejection of a half-one repetition word, which division accepts. |
| reed_solomon.rs:118:30 | `-` → `/` | `rs_dimension_one_generator_fits_exact_room` supplies exactly n coefficients for k=1, while division incorrectly demands n+1. |
| rs_decode.rs:232 | `\|\|` → `&&` | `rs_missing_locator_root_preserves_output` requires rejection before writing the caller buffer when the locator root is outside the coordinate subgroup. |

Equivalent mutations preserve public results and errors on validly checked inputs;
internal buffers retain their documented zero-tail invariant.

| Equivalent location | Mutation | Code fact establishing equivalence |
|---|---|---|
| hamming.rs:81:88 | `!=` → `==` | Each parity check includes an even number `2^(r-1)` of positions, so complementing all tested bits preserves its parity. |
| hamming.rs:165 | `!=` → `==` | The XOR of every position from 1 through `2^r-1` is zero for every allowed r, so complementing the support preserves the syndrome. |
| hamming.rs:233 | `\|` → `^` | The encoded word has no bit in the added overall-parity position. |
| hamming.rs:264 | `&` → `^` | XOR complements the low positions whose total XOR is zero, and the subsequent syndrome loop ignores the high parity position. |
| hamming.rs:267 | `!=` → `==` | Complementing all low-position tests preserves the syndrome because their position XOR is zero. |
| irreducible.rs:349 | `>` → `>=` | The enclosing `sign != 0` guard excludes the only value where these comparisons differ. |
| poly.rs:209:36 | `-` → `+` | The two extra high coefficients in the product loop are zero and are trimmed or ignored beyond scratch capacity. |
| poly.rs:209:36 | `-` → `/` | Division by one adds one zero high coefficient to the product loop, which is trimmed or ignored. |
| poly.rs:210 | `-` → `+` | Lowering the summation start only adds terms whose coefficient index in b is at least its length and hence zero. |
| poly.rs:210 | `-` → `/` | Using `b.len()` instead of `b.len()-1` adds only a term with zero coefficient `b[b.len()]`. |
| poly.rs:211 | `-` → `+` | Raising the upper summation index adds only terms from the zero tail of a. |
| poly.rs:211 | `-` → `/` | Raising the upper summation index by one adds only the zero coefficient at a's length. |
| reed_muller.rs:264:41 | `\|` → `^` | The base is disjoint from the monomial mask and sub is a subset of that mask. |
| reed_muller.rs:275 | `>` → `>=` | The preceding equality check already returns `DecodingFailure` on a tied vote. |
| reed_muller.rs:380:63 | `/` → `*` | Every transform chunk touching the active n scores is already visited, and extra disjoint chunks contain only zero padding. |
| reed_muller.rs:412:72 | `<` → `<=` | Each affine candidate codeword occurs once, so a later candidate cannot equal the saved best codeword. |
| reed_muller.rs:415:79 | `\|` → `^` | The shifted index has bit zero clear and constant is either zero or one. |
| reed_solomon.rs:118:34 | `+` → `*` | The weakened preliminary room check is followed by the exact generator-length check in `write_to`, with no intervening fallible operation on checked code parameters. |
| reed_solomon.rs:118:34 | `+` → `-` | The weakened preliminary room check is followed by the same exact room check in `write_to`. |
| reed_solomon.rs:172 | `<` → `<=` | The codeword degree is below n, so `c.coeff(n)` and the explicit zero branch agree. |
| rs_decode.rs:203:44 | `\|\|` → `&&` | A degree deficit is rejected by the later root-count check, while an excessive locator length is rejected by the later correction-bound check. |
| rs_decode.rs:226 | `+=` → `*=` | Gamma divides the locator, so after its degree and root-count checks the number of non-erased corrections is at most `length-erasures.len()`, making the error-count bound redundant. |

For the last two entries, the locator update keeps degree at most length;
Gamma's f distinct coordinate roots remain factors throughout the updates. A full
set of locator roots outside Gamma has nonzero Forney magnitudes (a zero magnitude
would cancel a factor and contradict the minimal modified-syndrome recurrence).
Thus the root check rejects a degree deficit, and `2*length > count+f` forces the
later correction-bound failure before `write_to`. This also preserves the caller
buffer on those failures. These claims concern the checked decoder path, not
arbitrary invented locator/length pairs.

The missing-root regression uses GF(7), n=3, k=1, alpha=2, word `[1,2,0]`.
The two syndromes are 5 and 2; their ratio is 6, outside `{1,2,4}`.
No coordinate root is found, and the original root-count check rejects before
`write_to`; the AND mutation writes the received word and cleared padding before
its final syndrome check reports the same failure. Buffer preservation here is
an observed regression check, not a general promise about every decoding failure.

Timeout audit (25 mutations): “no cap” means no independent iteration counter;
a mathematical decreasing quantity is not an iteration cap after mutation.

| Location | Mutation | Iteration limit and consequence |
|---|---|---|
| hamming.rs:88 | `<<=` → `>>=` | No cap: parity_position reaches zero and remains zero while the loop condition stays true. |
| irreducible.rs:95 | `&&` → `\|\|` | No cap: e can reach zero and remain zero while `e % q == 0` stays true. |
| irreducible.rs:96 | `/=` → `%=` | No cap: the first divisible e becomes zero and repeated remainders keep it zero. |
| irreducible.rs:224:21 | `<` → `==` | No cap on the surrounding candidate loop: the carry fails and the first coefficient can grow without reaching i=m. |
| irreducible.rs:224:21 | `<` → `>` | No cap on the surrounding candidate loop: the carry fails and the first coefficient can grow without reaching i=m. |
| irreducible.rs:224:39 | `==` → `!=` | No explicit counter, but at height zero the mutated carry enumerates at most `2^m` binary candidates and then reaches i=m; later heights exit immediately, so this remains finite but can be enormous. |
| irreducible.rs:226 | `+=` → `*=` | No cap: i starts at zero and multiplying it leaves the carry loop at zero. |
| irreducible.rs:231 | `+` → `*` | No cap: the zero starting coefficient never advances and the candidate repeats. |
| poly.rs:74 | `degree` → `Some(1)` | No cap in division: even a zero remainder keeps reporting degree one and subtraction can stop making progress. |
| poly.rs:99 | `trim` → `()` | No cap in division: a cancelled leading coefficient no longer lowers the stored degree. |
| poly.rs:99 | `>` → `<` | No cap in division: the unsigned length never satisfies `< 0`, so trimming never lowers the degree. |
| poly.rs:100 | `-=` → `+=` | No cap: zero-tail trimming increases length and can continue until integer overflow rather than terminate by decreasing length. |
| poly.rs:100 | `-=` → `/=` | No cap: a length-one zero polynomial repeatedly divides its length by one. |
| poly.rs:229 | `<` → `<=` | Division returns early at equal degrees; the uncapped Euclidean gcd loop can then alternate equal-degree remainders forever. |
| poly.rs:232 | `-` → `+` | No cap: subtracting at the wrong degree need not cancel the remainder's leading term. |
| poly.rs:236:45 | `+` → `*` | No cap: reading the wrong coefficient can prevent leading-term cancellation. |
| poly.rs:236:45 | `+` → `-` | No cap: the wrong coefficient can prevent cancellation, or subtraction can underflow. |
| poly.rs:237:25 | `+` → `*` | No cap: writing the wrong coefficient can leave the leading term unchanged. |
| poly.rs:237:25 | `+` → `-` | No cap: writing the wrong coefficient can leave the leading term unchanged, or subtraction can underflow. |
| poly.rs:286 | `==` → `!=` | The exponent loop has at most 64 iterations and correct nested divisions lower degree; changed residues can make a caller's search much longer. |
| reed_muller.rs:250 | `-=` → `/=` | No cap: start divided by one does not decrease when start=1. |
| reed_muller.rs:268:32 | `-` → `+` | No cap on subset enumeration: a singleton mask can cycle because `(sub+1)&mask` need not reach zero. |
| reed_muller.rs:268:32 | `-` → `/` | No cap: `(sub/1)&mask` leaves the initial nonzero sub unchanged. |
| reed_muller.rs:268:37 | `&` → `^` | No cap: sub can cycle without reaching zero. |
| reed_muller.rs:268:37 | `&` → `\|` | No cap: OR with a nonzero mask prevents sub from reaching zero. |

Verification:

- cargo-mutants 27.1.0, restricted by exact location/operator expressions to the
  packet's 28 mutants and running `--test mutants_4_hamming_poly`: **28 tested,
  6 caught, 22 missed**, with no timeout or unviable mutation; every survivor is
  listed in the equivalent table above.
- The seven new regression/property tests plus the common helper check pass in
  0.51 seconds together (0.58 seconds in the workspace gate).
- The full workspace and `--no-default-features` tests passed.
- The requested unrestricted command selects 636 mutations, rather than just the
  packet's 28; its first attempt was interrupted after the baseline, and its
  second attempt passed its baseline but reached an external 180-second limit,
  so neither establishes a
  complete six-file mutation census.
- `XDG_CACHE_HOME="$PWD/target/gate-cache" nice -n 10 tools/gate.sh`
  exited 0 and ended with **GATE GREEN**; the cache override avoids the sandbox
  read-only home cache, with no repository configuration change.
