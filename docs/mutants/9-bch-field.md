Not caught before this row: 36; killed by this row: 1; listed as equivalent: 35.

# Mutants of src/bch.rs, src/field.rs, src/sqfree.rs and src/factor.rs (row 9)

Tool: cargo-mutants 27.1.0. Tests of this row: `tests/mutants_9_bch_field.rs`.

## Killed by this row

| Location | Mutation | Test |
|---|---|---|
| src/bch.rs:286:44 (bch_syndromes) | `^` to `\|` | `syndromes_of_a_word_whose_horner_step_meets_an_odd_value` (word `x^3 + 1` over GF(8): the Horner step at bit 0 adds 1 to the odd value `alpha^3`) |

The test `subtraction_reduces_operands_at_or_above_the_modulus` also kills `src/field.rs:145:34` `%` to `/` and
`src/field.rs:145:57` `%` to `/` (operands at or above `p`). Both were checked by a change by hand. The
mutant of line 145 that was not caught is `%` to `+` (see below), so the count above does not include them.

## Check run of this row

The baseline test run of the crate takes 28 s. The check run of this row used `--re` on the 36 lines
and `--timeout 30`. That limit is too short for this crate, so most mutants on these lines are reported
as TIMEOUT. Of 123 mutants on these lines it reported 64 caught, 57 TIMEOUT and 2 MISSED:
`src/sqfree.rs:223:45` `+` to `*` and `src/sqfree.rs:233:62` `>` to `>=`. Both are in the table of
equivalent mutants below. Each mutant killed by this row was also checked by a change by hand: the test fails with the
change and passes without it. A full run with the default timeout takes longer than the session of this row.

## Equivalent mutants

| Location | Mutation | Why no test can see it |
|---|---|---|
| src/bch.rs:107:43 (generator) | `\|` to `^` | Each term `c << i` sets only bit `i`, and `c` is 0 or 1, so the bits never overlap and OR equals XOR. |
| src/bch.rs:131:25 (check_code) | `-` to `/` | `n = 2^m - 1` is odd, so `(n / 1) / 2 = (n - 1) / 2`. |
| src/bch.rs:241:16 (bch_encode) | `^` to `\|` | `message << degree` has its low `degree` bits zero, and the remainder modulo `g` has degree below `degree`, so the bits never overlap. |
| src/bch.rs:324:32 (qr_generators) | `\|` to `^` | `n >= 7`, so `1 << n` and `1` have no bit in common. |
| src/bch.rs:333:32 (qr_generators) | `^` to `\|` | `squares` never has bit 0, because `r * r % n != 0` for `1 <= r < n` and `n` prime. |
| src/bch.rs:333:60 (qr_generators) | `^` to `\|` | Neither `(1 << n) - 2` nor `squares` has bit 0, and `squares` is a subset of the bits of `(1 << n) - 2`. |
| src/bch.rs:338:28 (qr_generators) | `-` to `/` | `n` is an odd prime, so `(n / 1) / 2 = (n - 1) / 2`. |
| src/bch.rs:375:10 (cyclic_encode) | `<` to `<=` | The one more value it rejects, `g = 2` (the polynomial `x`), never divides `x^n + 1`, so the divisibility check already rejects it with the same error. |
| src/bch.rs:375:59 (cyclic_encode) | `\|` to `^` | `n >= 2`, so `1 << n` and `1` have no bit in common. |
| src/bch.rs:383:16 (cyclic_encode) | `^` to `\|` | As in bch_encode: the shifted message and the remainder have no bit in common. |
| src/factor.rs:111:18 (trial) | `<` to `<=` | The only change is one more Frobenius power of `a` after the last pass of the loop, and that value is never read. |
| src/factor.rs:111:14 (trial) | `+` to `*` | `i * 1 < d` is `i < d`: again only one more unread Frobenius power of `a` in the last pass. |
| src/factor.rs:118:64 (trial) | `-` to `/` | This branch runs only for an odd `p`, and `(p / 1) / 2 = (p - 1) / 2` for odd `p`. |
| src/factor.rs:158:47 (write) | `>` to `>=` | `split` stores only entries of length `d + 1 >= 2`, and empty entries have length 0, so no entry has length 1. |
| src/factor.rs:166:72 (write) | `>` to `>=` | Same fact as line 158: no stored entry has length 1. |
| src/factor.rs:222:35 (equal_degree_factorization) | `/` to `%` | The room check then always passes, and `write` checks the room again and returns the same `BufferTooSmall` error. |
| src/field.rs:145:34 (Fp::sub) | `%` to `+` | `a + p + p - b % p` and `a % p + p - b % p` are equal modulo `p`, both fit in `u64`, and `reduce` takes the result modulo `p`. |
| src/field.rs:414:10 (is_prime_u64) | `<` to `<=` | `4096` is even and returns at the trial division by 2, so it never reaches this line. |
| src/field.rs:414:10 (is_prime_u64) | `<` to `==` | The shortcut only saves time: the strong probable-prime test to the bases of `BASES_U64` is correct for every odd `n` with no factor below 64. |
| src/field.rs:414:15 (is_prime_u64) | `*` to `+` | Same fact: numbers in `128..4096` then go to the deterministic strong test, which gives the same answer. |
| src/field.rs:414:15 (is_prime_u64) | `*` to `/` | Same fact: every `n` then goes to the deterministic strong test. |
| src/field.rs:459:13 (distinct_prime_factors) | `<` to `<=` | `next_trial` gives 2, 3 and `6 j +- 1` only, and `65536 = 6 * 10922 + 4` is never a trial value. |
| src/field.rs:459 (distinct_prime_factors) | two more mutants of the line (the input list gives the line only) | They change only which part of `n` goes to trial division and which part goes to Pollard rho; the sorted set of distinct primes is the same. |
| src/field.rs:537:21 (rho_divisor) | `<` to `<=` | When `k == r` the inner loop runs `(r - k).min(128) = 0` times and the gcd does not change. |
| src/field.rs:539:32 (rho_divisor) | `-` to `+` | `r` is a power of 2 and `k` a multiple of 128 below `r`: for `k = 0` both give `r.min(128)`, and for `k >= 128` both are at least 128. |
| src/field.rs:548:14 (rho_divisor) | `==` to `!=` | The backtrack then finds a divisor of `n` again or `n` itself, which makes the outer loop try the next `c`; any proper divisor gives the same final prime set. |
| src/sqfree.rs:95:47 (write_parts) | `>` to `>=` | `add_part` is called only with a polynomial of length above 1, so no stored part has length 1. |
| src/sqfree.rs:99:72 (write_parts) | `>` to `>=` | Same fact as line 95. |
| src/sqfree.rs:145:19 (squarefree_factorization) | `>` to `>=` | For a constant `f` the pass finds `w = 1` and `c = 1` and breaks at line 161 with no part. |
| src/sqfree.rs:161:20 (squarefree_factorization) | `<` to `<=` | After the inner loop `c` is a product of `p`-th powers, so its length is 1 or at least `p + 1 >= 3`, never 2. |
| src/sqfree.rs:161:20 (squarefree_factorization) | `<` to `==` | Same fact; and for `c = 1` the next pass takes `root(1) = 1` and the outer loop stops with no part. |
| src/sqfree.rs:215:16 (distinct_degree_factorization) | `>` to `>=` | For a constant `f` the derivative is 0 and `gcd(f, 0)` is the monic constant 1 of length 1, so the square-free check passes as before. |
| src/sqfree.rs:223:45 (distinct_degree_factorization) | `+` to `*` | The bound `2 d` instead of `2 (d + 1)` adds one pass only when the rest has degree `2 d` or `2 d + 1` with no factor of degree up to `d`, so the rest is irreducible and the extra pass finds it (degree 2) or finds nothing; the parts are the same. |
| src/sqfree.rs:233:62 (distinct_degree_factorization) | `>` to `>=` | For degree 0 the rest is the constant 1; `add_part` stores it with length 1 and `write_parts` drops each entry of length 1. |

## TIMEOUT mutants (test run over 120 s): is there an iteration limit?

No code is changed by this row. The loops that a changed line can make run with no limit are named in
the column "Limit".

| Function (lines) | Loop | Limit |
|---|---|---|
| bch generator (75, 98) | `for e in 1..=2 * t` and the coset `loop` (line 89) | The `for` loop is bounded. The coset `loop` stops only when `j` comes back to `e`; with `j = (2 * j) % n` changed (line 98) it can run with no limit. |
| bch check_code (115, 131) | `for order in 1..=n`, then `generator` and `binary_rem` | `check_code` has only a bounded `for` loop; a wrong `m` (line 115) or a too-large `t` (line 131) goes to `generator` and `binary_rem`, which have no iteration limit. |
| bch bch_generator (172) | `binary_rem` in the callers | `Ok(0)` or `Ok(1)` as a generator keeps `a` nonzero in the `while` loop of `binary_rem`: no limit. |
| bch binary_rem (294) | `while a != 0 && ...` | No iteration limit; it stops only when the degree of `a` falls, which a changed XOR or shift prevents. |
| factor trial (100, 111, 118) | via `split` | `trial` has bounded `for` loops; a wrong split element makes `split` try again with no limit. |
| factor split (139, 144) | `while count > 0` (line 136) | No iteration limit: an entry that never splits is pushed back for ever. |
| factor equal_degree_factorization (219) | via `split` | A wrong group check gives `split` a polynomial with factors of another degree, and `split` never ends. |
| field Fp::reduce, sub, mul, pow, inv (97 to 245) | `pow_mod_u64`, `rho_divisor`, `Fp::order` | These functions have no loop of their own except `pow`; wrong field values make the loops of the callers run with no limit. |
| field Fp::order (309, 310) | `while e % q == 0 && ...` | No iteration limit: with `/=` changed, `e` does not get smaller. |
| field mul_mod_u64, pow_mod_u64 (376 to 391) | `while e > 0` (line 386) | No iteration limit when the shift of `e` is changed; a wrong product goes to `rho_divisor`. |
| field is_prime_u64 (406 to 421) | `while d % 2 == 0` (line 419) | No iteration limit when `d` does not get smaller or `d = 0`; a wrong answer gives `rho_divisor` a prime. |
| field strong_probable_prime (428 to 438) | `for _ in 1..s` | Bounded; a wrong answer makes `distinct_prime_factors` call `rho_divisor` on a prime, which has no limit. |
| field distinct_prime_factors (463, 468) | `while rest % q == 0` (line 462), stack loop (line 472) | A changed division keeps the inner loop alive: no limit. The stack loop is bounded by its 64 entries. |
| field next_trial (499 to 503) | trial `while` (line 459) | With a step that does not make `q` larger, the trial loop has no limit. |
| field pop_stack (515) | `while let Some(m)` (line 472) | `Some(0)` or `Some(1)` never ends the stack loop: no limit. |
| field rho_divisor (525 to 558) | `loop`, `while g == 1` (lines 531, 537, 550) | No iteration limit: the outer loop tries `c = 1, 2, ...` until a proper divisor appears. |
| field gcd_u64 (564, 566) | `while b != 0` (line 565) | No limit when `b` does not get smaller; a gcd of 0 or 1 makes `rho_divisor` loop. |
| field narrow (573) | callers | `narrow` has no loop; wrong values go to the loops of the callers. |
| sqfree add_part (79) | callers | `add_part` has no loop. |
| sqfree squarefree_factorization (150) | `while w.len() > 1` | No iteration limit when `w` stops getting shorter. |
| sqfree distinct_degree_factorization (215, 223, 224) | `while f.degree() >= 2 (d + 1)` (line 223) | No iteration limit when the bound does not grow with `d` (for example `2 / (d + 1)`). |
