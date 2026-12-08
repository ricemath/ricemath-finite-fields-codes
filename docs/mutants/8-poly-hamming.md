Not caught before this row: 21; killed by this row: 0; equivalent: 21.

The locations use the line and column numbers of the supplied list; they match the current source.
No production line is changed. `tests/mutants_8_poly_hamming.rs` checks the code facts that the
reasons below use (the all-ones Hamming word has syndrome 0, extended words have even weight,
the full-capacity product `(1 + ... + x^64)^2`, zero-error decoding of every BCH and Reed-Muller
codeword, and `n - k` erasures in Reed-Solomon decoding). The expected values are exact mathematics.

Verification: the cargo-mutants run needs an approval that this session did not have, so the
fallback of the task text was used. These five mutations were made by hand at the same time:
`bch_decode.rs:118`, `rs_decode.rs:226`, `poly.rs:209` (`-` to `+`), `reed_muller.rs:264` and
`hamming.rs:81`. Then `cargo test --offline -- --skip single_errors_and_distances` ran with 0
failures, and the source was restored. The other mutants are classified from the code facts below.

| Location | Mutation | Why it is equivalent |
|---|---|---|
| `bch_decode.rs:118:36`, `bch_decode` | `!=` to `==` | The syndrome array has 64 entries and at most `2t <= 62` are written, so the mutant always decodes; for zero syndromes the locator is `1` with length 0, no root is found, and the result is the same. |
| `ext.rs:505:63`, `norm` | `+` to `*` | `skip(k)` also eliminates pivot row `k` against itself after its copy and determinant factor are saved, and later pivots only use rows below `k`. |
| `ext.rs:538:65`, `min_poly` | `+` to `*` | The matrix gets 32 rows in place of 33, but every loop takes at most `m <= MAX_EXT_DEGREE = 32` rows. |
| `hamming.rs:81:88`, `encode` | `!=` to `==` | Each parity check covers `2^(r-1)` positions (an even count for `r >= 2`), so counting zero bits in place of one bits gives the same parity. |
| `hamming.rs:165:47`, `hamming_syndrome` | `!=` to `==` | The XOR of all positions `1..=2^r-1` is 0 for `r >= 2`, so the XOR over the zero positions equals the XOR over the one positions. |
| `hamming.rs:233:13`, `extended_hamming_encode` | `\|` to `^` | `encode` sets only bits below bit `2^r - 1`, so the two operands have no common bit. |
| `hamming.rs:264:20`, `extended_hamming_decode` | `&` to `^` | XOR with the mask complements the low `n` bits; the syndrome loop reads only those bits, and the XOR of all positions is 0. |
| `hamming.rs:267:46`, `extended_hamming_decode` | `!=` to `==` | Same fact as line 165: the XOR of all positions `1..=n` is 0, so the syndrome does not change. |
| `poly.rs:209:36`, `mul_buf` | `-` to `+` | The two extra degrees have empty sums (zero), and `Buf::set` ignores a zero above `len` and any index at or above `SCRATCH`. |
| `poly.rs:209:36`, `mul_buf` | `-` to `/` | The extra degree has an empty sum (zero), and `Buf::set` does not extend `len` for a zero. |
| `poly.rs:210:43`, `mul_buf` | `-` to `+` | The lower start adds only terms where `b.coeff(k - i)` is past the length of `b`, which `Buf::coeff` returns as 0. |
| `poly.rs:210:43`, `mul_buf` | `-` to `/` | The lower start adds only terms where `b.coeff(k - i)` is past the length of `b`, which is 0. |
| `poly.rs:211:32`, `mul_buf` | `-` to `+` | `k.min(..)` keeps `i <= k`, and the extra terms have `a.coeff(i)` past the length of `a`, which is 0. |
| `poly.rs:211:32`, `mul_buf` | `-` to `/` | `k.min(..)` keeps `i <= k`, and the extra term has `a.coeff(i)` past the length of `a`, which is 0. |
| `reed_muller.rs:264:41`, `rm_decode` | `\|` to `^` | `base & mask == 0` and `sub` is a subset of `mask`, so `base` and `sub` have no common bit. |
| `reed_muller.rs:275:25`, `rm_decode` | `>` to `>=` | The condition just before it already returns `DecodingFailure` when `ones * 2 == total`. |
| `reed_muller.rs:380:63`, `decode_transform` | `/` to `*` | Both callers set the unused scores to zero, so the extra chunks transform only zeros outside the power-of-two active prefix. |
| `reed_muller.rs:412:72`, `decode_transform` | `<` to `<=` | Distinct affine messages give distinct codewords for `m >= 1`, so a candidate never equals the codeword already selected. |
| `reed_muller.rs:415:79`, `decode_transform` | `\|` to `^` | The shifted message index has bit 0 clear and `constant` is 0 or 1. |
| `rs_decode.rs:203:44`, `rs_decode_erasures` | `\|\|` to `&&` | A locator of degree below `length` has fewer than `length` roots, and a locator longer than the radius cannot reach a codeword, so the root-count, radius and syndrome checks after it return the same `DecodingFailure`. |
| `rs_decode.rs:226:28`, `rs_decode_erasures` | `+=` to `*=` | When all `length` roots are found, the non-erasure errors are at most `length - f`, so `2 * length <= count + f` (line 203) already makes the radius check true. |

## Timeouts (20)

A loop guard that stops only because a value goes down is not an iteration limit. None of these
loops has an explicit iteration counter. No production code is changed in this row; the locations
where a mutant can make a loop run with no limit are listed in the answer of the row.

| Location | Mutation | Iteration limit |
|---|---|---|
| `ext.rs:622:30`, `order` | `&&` to `\|\|` | None: when `e` reaches 0 the divisibility test stays true and the loop does not stop. |
| `ext.rs:623:19`, `order` | `/=` to `%=` | None: `e % q` becomes 0 and then stays 0, so the loop condition stays true. |
| `hamming.rs:88:25`, `encode` | `<<=` to `>>=` | None: `parity_position` goes to 0 and `0 <= n` stays true. |
| `poly.rs:74:9`, `Buf::degree` | return `Some(1)` | None: the division and GCD loops never see their degree go down or reach zero. |
| `poly.rs:99:9`, `Buf::trim` | replace with `()` | None: leading zeros stay, so division and GCD loops do not reduce the degree. |
| `poly.rs:99:24`, `Buf::trim` | `>` to `<` | None: the unsigned test `len < 0` is never true, so trimming stops and the degree does not go down. |
| `poly.rs:100:22`, `Buf::trim` | `-=` to `+=` | None: `len` goes up while `coeff` returns 0 past the storage, so the trim loop does not stop. |
| `poly.rs:100:22`, `Buf::trim` | `-=` to `/=` | None: `len / 1` keeps `len`, so the trim loop repeats on the same zero. |
| `poly.rs:229:15`, `div_rem_buf` | `<` to `<=` | None: division stops early with a remainder of equal degree, so a GCD loop does not descend. |
| `poly.rs:232:24`, `div_rem_buf` | `-` to `+` | None: the wrong shift does not cancel the leading term, so the remainder degree stays. |
| `poly.rs:236:45`, `div_rem_buf` | `+` to `*` | None: the wrong coefficient is read, so the leading term is not cancelled. |
| `poly.rs:236:45`, `div_rem_buf` | `+` to `-` | None: the wrong coefficient is read (or the subtraction overflows), so the leading term is not cancelled. |
| `poly.rs:237:25`, `div_rem_buf` | `+` to `*` | None: the wrong coefficient is written, so the leading term stays. |
| `poly.rs:237:25`, `div_rem_buf` | `+` to `-` | None: the wrong coefficient is written (or the subtraction overflows), so the leading term stays. |
| `poly.rs:286:27`, `pow_mod_buf` | `==` to `!=` | Yes for this loop: at most 64 exponent bits; the callers that use the wrong result can still loop with no limit. |
| `reed_muller.rs:250:19`, `rm_decode` | `-=` to `/=` | None: `start / 1` keeps `start`, so the while loop state does not change. |
| `reed_muller.rs:268:32`, `rm_decode` | `-` to `+` | None: for mask 2 the subset state stays 2. |
| `reed_muller.rs:268:32`, `rm_decode` | `-` to `/` | None: division by 1 keeps a nonzero subset state. |
| `reed_muller.rs:268:37`, `rm_decode` | `&` to `^` | None: for mask 1 the subset state stays 1. |
| `reed_muller.rs:268:37`, `rm_decode` | `&` to `\|` | None: for mask 1 the subset state stays 1. |
