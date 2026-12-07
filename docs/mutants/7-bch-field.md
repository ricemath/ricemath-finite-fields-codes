Not caught before this row: 35; killed by this row: 4; listed as equivalent: 31.

# Mutants of src/bch.rs, src/field.rs, src/sqfree.rs and src/factor.rs

Tool: cargo-mutants 27.1.0. Tests of this row: `tests/mutants_7_bch_field.rs`.

## Killed by this row

| Location | Mutation | Test |
|---|---|---|
| src/bch.rs:286 (bch_syndromes) | `^` to `\|` | `syndromes_are_linear_in_the_word` |
| src/bch.rs:375 (cyclic_encode) | `g < 2` boundary | `cyclic_encode_rejects_generators_below_degree_one` |
| src/factor.rs:222 (equal_degree_factorization) | `/` to `*` | `equal_degree_split_needs_exactly_degree_over_d_entries` |
| src/sqfree.rs:223 (distinct_degree_factorization) | loop bound | `distinct_degree_of_two_linear_factors_of_degree_two` |

The check run of this row (`--re` on these lines, `--timeout 30`) had reported 0 MISSED when the session ended; it had not finished, and several mutants hit the 30 s limit.

## Equivalent mutants

| Location | Mutation | Why no test can see it |
|---|---|---|
| src/bch.rs:107:43 (generator) | `\|` to `^` | Each term `c << i` sets bit `i` only, with `c` in {0, 1} after the product of binary minimal-polynomial factors, so the bits never overlap and OR equals XOR. |
| src/bch.rs:131:25 (check_code) | `-` to `/` | `n = 2^m - 1` is odd, so `(n / 1) / 2 = (n - 1) / 2`. |
| src/bch.rs:241:16 (bch_encode) | `^` to `\|` | `shifted = message << degree` has its low `degree` bits zero and `binary_rem(shifted, g)` has degree below `degree`, so the bits never overlap. |
| src/bch.rs:324:32 (qr_generators) | `\|` to `^` | `n >= 7`, so `1 << n` and `1` have disjoint bits. |
| src/bch.rs:333:32 (qr_generators) | `^` to `\|` | `squares` never has bit 0: `r * r % n != 0` for `1 <= r < n` with `n` prime. |
| src/bch.rs:333:60 (qr_generators) | `^` to `\|` | `nonsquares = ((1 << n) - 2) ^ squares` never has bit 0, since neither operand has it. |
| src/bch.rs:338:28 (qr_generators) | `-` to `/` | `n` is an odd prime, so `(n / 1) / 2 = (n - 1) / 2`. |
| src/bch.rs:375:59 (cyclic_encode) | `\|` to `^` | `n >= 2`, so `1 << n` and `1` have disjoint bits. |
| src/bch.rs:375:10 (cyclic_encode) | `<` to `<=` | The extra rejected value `g = 2` is `x`, which never divides `x^n + 1` (constant term 1), so the divisibility check already rejects it. |
| src/bch.rs:383:16 (cyclic_encode) | `^` to `\|` | As in bch_encode: the shifted message and the remainder have disjoint bits. |
| src/factor.rs:111:18 (trial) | `<` to `<=` | The only extra step is the Frobenius power after the last loop pass, and that value of `a` is never read. |
| src/factor.rs:111:14 (trial) | `+` to `*` | `i * 1 < d` is `i < d`: again only an extra, unread Frobenius power of `a` in the last pass. |
| src/factor.rs:111 (trial) | third mutant of the line (see the run of this row) | Over GF(p) with p odd the factors returned are the same; only the random split element changes, and the sorted output of `write` hides the order in which they are found. |
| src/factor.rs:118:64 (trial) | `-` to `/` | This branch runs only for an odd `p`, and `(p / 1) / 2 = (p - 1) / 2` for odd `p`. |
| src/factor.rs:158:47 (write) | `>` to `>=` | `split` stores only entries of length `d + 1 >= 2` and the empty entries have length 0, so no entry has length 1. |
| src/factor.rs:166:72 (write) | `>` to `>=` | Same fact as line 158: no stored entry has length 1. |
| src/factor.rs:222:35 (equal_degree_factorization) | `/` to `%` | `degree % d = 0` makes this room check always pass, and `write` then checks the room again with `count = degree / d` and returns the same `BufferTooSmall { name: "out", needed }`. |
| src/field.rs:145:34 (Fp::sub) | `%` to `+` | `a + p + p - b % p` and `a % p + p - b % p` are equal modulo `p`, both fit in `u64`, and `reduce` takes the result modulo `p`. |
| src/field.rs:414:10 (is_prime_u64) | `<` to `<=` | `4096` is even and returns at the trial division by 2, so it never reaches this line. |
| src/field.rs:414:10 (is_prime_u64) | `<` to `==` | The shortcut is only a speed-up: the strong probable-prime test to the bases of `BASES_U64` is correct for every odd `n` without a factor below 64. |
| src/field.rs:414:15 (is_prime_u64) | `*` to `+` | Same fact: numbers in `128..4096` then go to the deterministic strong test, which gives the same answer. |
| src/field.rs:414:15 (is_prime_u64) | `*` to `/` | Same fact: every `n` then goes to the deterministic strong test. |
| src/field.rs:459:13 (distinct_prime_factors) | `<` to `<=` | `next_trial` gives 2, 3 and `6 j +- 1` only, and `65536 = 6 * 10922 + 4` is never a trial value. |
| src/field.rs:459 (distinct_prime_factors) | two more mutants of the line (see the run of this row) | They change only which part of `n` goes to trial division and which to Pollard rho; the deduplicated, sorted prime set is the same. |
| src/field.rs:537:21 (rho_divisor) | `<` to `<=` | When `k == r` the inner loop runs `(r - k).min(128) = 0` times and the gcd is unchanged. |
| src/field.rs:539:32 (rho_divisor) | `-` to `+` | `(r - k).min(128) = (r + k).min(128)`: for `k = 0` both are `r`, and for `k >= 128` (`r` a power of 2 above `k`) both are at least 128. |
| src/field.rs:548:14 (rho_divisor) | `==` to `!=` | The backtrack then finds a divisor of `n` again or `n` itself, which makes the outer loop try the next `c`; any proper divisor gives the same final prime set. |
| src/sqfree.rs:95:47 (write_parts) | `>` to `>=` | `add_part` is called only with `z.len() > 1`, `g.len() > 1` or `degree > 0`, so no stored part has length 1. |
| src/sqfree.rs:99:72 (write_parts) | `>` to `>=` | Same fact as line 95. |
| src/sqfree.rs:145:19 (squarefree_factorization) | `>` to `>=` | For a constant `f` the pass finds `w = 1` and `c = 1` and breaks at line 161 with no part. |
| src/sqfree.rs:161:20 (squarefree_factorization) | `<` to `<=` | After the inner loop `c` is a product of `p`-th powers, so its length is 1 or at least `p + 1 >= 3`, never 2. |
| src/sqfree.rs:161:20 (squarefree_factorization) | `<` to `==` | Same fact; and for `c = 1` the next pass takes `root(1) = 1` and the outer loop stops with no part. |
| src/sqfree.rs:233:62 (distinct_degree_factorization) | `>` to `>=` | For degree 0 the rest is the constant 1; `add_part` stores it with length 1 and `write_parts` drops every entry of length 1. |

## TIMEOUT mutants (test run over 120 s): is there an iteration limit?

| Function (lines) | Loop | Limit |
|---|---|---|
| bch generator (75, 98) | `for e in 1..=2 * t` and the coset `loop` | The `for` loop is bounded. The coset `loop` stops only when `j` comes back to `e`; with `j = (2 * j) % n` changed (line 98) it can run with no limit. |
| bch check_code (115, 131) | callers' `binary_rem` and `generator` loops | `check_code` has a bounded `for` loop; a wrong `(n, g)` (line 115) or a too-large `t` (line 131) feeds `generator` and `binary_rem`, which have no iteration limit. |
| bch bch_generator (172) | `binary_rem` in the callers | `Ok(0)` or `Ok(1)` as a generator makes the `while` loop of `binary_rem` keep `a` nonzero: no limit. |
| bch binary_rem (294) | `while a != 0 && ...` | No iteration limit; it stops only when the degree of `a` falls, which a changed XOR or shift prevents. |
| factor trial (100, 111, 118) | via `split` | `trial` has bounded `for` loops; a wrong split element makes `split` retry. |
| factor split (139, 144) | `while count > 0` | No iteration limit: an entry that never splits is pushed back for ever. |
| factor equal_degree_factorization (219) | via `split` | A wrong group check passes a polynomial with factors of another degree to `split`, which never ends. |
| field Fp::reduce, sub, mul, pow, inv (97 to 245) | `pow_mod_u64`, `rho_divisor` | The arithmetic has no loop of its own; wrong field values make the rho and order loops in callers run with no limit. |
| field Fp::order (309, 310) | `while e % q == 0 && ...` | No iteration limit: with `/=` changed, `e` does not shrink. |
| field mul_mod_u64, pow_mod_u64 (376 to 391) | `while e > 0` | No iteration limit when the shift of `e` is changed (`<<=`); a wrong product feeds `rho_divisor`. |
| field is_prime_u64 (406 to 421) | `while d % 2 == 0` | No iteration limit when `d` does not shrink (line 420) or `d = 0` (line 417); a wrong answer feeds `rho_divisor` a prime. |
| field strong_probable_prime (428 to 438) | `for _ in 1..s` | Bounded; a wrong answer makes `distinct_prime_factors` call `rho_divisor` on a prime, which has no limit. |
| field distinct_prime_factors (463, 468) | `while rest % q == 0`, stack loop | `rest %= q` or `*=` keeps the inner loop alive: no limit. The stack loop is bounded by 64 entries. |
| field next_trial (499 to 503) | trial `while` | With a step that does not grow `q`, the trial loop has no limit. |
| field pop_stack (515) | `while let Some(m)` | `Some(0)` or `Some(1)` never ends the stack loop: no limit. |
| field rho_divisor (525 to 558) | `loop`, `while g == 1` | No iteration limit: the outer loop tries `c = 1, 2, ...` until a proper divisor appears. |
| field gcd_u64 (564, 566) | `while b != 0` | No limit when `b` does not shrink; `gcd` of 0 or 1 makes `rho_divisor` loop. |
| field narrow (573) | callers | `narrow` has no loop; wrong values feed loops in callers. |
| sqfree add_part (79) | callers | `add_part` has no loop. |
| sqfree squarefree_factorization (150) | `while w.len() > 1` | No iteration limit when `w` stops shrinking. |
| sqfree distinct_degree_factorization (215, 223, 224) | `while f.degree() >= 2 (d + 1)` | No iteration limit when the bound does not grow with `d` (for example `2 / (d + 1)`). |

The task does not allow changes to `src/` code, so no loop was changed in this row.
