Mutants not caught before this row: 10; killed by this row: 5; listed as equivalent: 5 (plus 3 more equivalent forms of the same lines that the first run did not report).

| Location | Mutation | Reason (equivalent mutants) |
|---|---|---|
| src/bch_decode.rs:118 (bch_decode) | `!=` to `==` in `s != 0` | The syndrome array has 64 entries and only the first 2t are written, so `any(s == 0)` is always true: the locator step always runs, and on an all-zero syndrome it finds no error. |
| src/ext.rs:505 (ExtField::norm) | `k + 1` to `k * 1` in `skip(k + 1)` | The extra row k that is then changed is never read again after the determinant factor has been taken. |
| src/ext.rs:538 (ExtField::min_poly) | `MAX_EXT_DEGREE + 1` to `MAX_EXT_DEGREE * 1` (second dimension) | The column index `j` is above 31 only when m = 32, and a failed `get_mut` there is skipped; no field of degree below 32 can see the difference. |
| src/field.rs:145 (Fp::sub) | `u64::from(a) % p` to `u64::from(a) + p` | `reduce` takes the remainder of the whole sum, and the sum stays below 2^64, so the result is the same. |
| src/field.rs:459 (distinct_prime_factors) | `q < (1 << 16)` to `q <= (1 << 16)`; `q * q` to `q + q` or `q / q` | q is never 65536 (next_trial skips even numbers), and a longer trial division only finds more of the same distinct primes that the rho step would find. |
| src/rs_decode.rs:203 (rs_decode_erasures) | `\|\|` to `&&` | The later checks `roots != length`, `2 * errors + erasures > count` and the final syndrome test reject the same words; `tests/mutants_10_poly_hamming.rs` compares the decoder with a search over all codewords. |
| src/rs_decode.rs:226 (rs_decode_erasures) | `errors += 1` to `errors *= 1`-style `*=` | Same reason as line 203: a word with more errors than the radius gives a result with a nonzero syndrome or a wrong root count. |

Killed by `tests/mutants_12_field_ext.rs`: plotkin_bound (line 271), the `Display` of `Error` (line 49), and the `min_poly` room check; the other ones are listed above.

## TIMEOUT mutants (84)

These loops all have a bound that stops them, so a changed line cannot make a loop run without a limit:
the `while` loops of `mul_mod_u64`, `pow_mod_u64`, `is_prime_u64`, `strong_probable_prime`, `rho_divisor` and
`gcd_u64` run on a shrinking operand or a halving exponent (at most 64 steps); `distinct_prime_factors` and
`next_trial` stop at `q < 2^16` or when the stack is empty. The mutants that make them run for more than 120
seconds (for example `/=` to `%=`, `>` to `>=`) produce a very long search of the rho loop, which has no
iteration limit when its step function is changed; this row does not change the code. Location to look at:
src/field.rs lines 525 to 558 (rho_divisor), where the cycle search has no count limit.
