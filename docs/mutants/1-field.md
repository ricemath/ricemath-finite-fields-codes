Previously missed: 28; killed by this row: 14; equivalent: 10; timed out: 3; unresolved: 1.

# Field mutation audit

Only tests change in `src/field.rs`; production line numbers below are unchanged.
Reference outcomes use exact integer identities, not newly entered fixture rows.
`tests/mutants_1_field.rs::subtraction_unreduced_operands` checks reduced and
unreduced operands. The unit tests `mutant_trial_wheel_steps`,
`mutant_factor_square_boundaries`, `mutant_factors_high_multiplicity`, and
`mutant_rho_proper_divisors` check private helpers. Rho tests accept any proper
divisor, rather than requiring an arbitrary choice of factor.

## Measurement

cargo-mutants 27.1.0 enumerates 195 mutations. The initial whole-package run used
two workers to obey the repository CPU limit; it was stopped after repeated
50-second test timeouts. A broad bounded scan was also stopped after 78 catches.
The final targeted scan tested 93 mutations: 58 caught, 22 timeouts, 13 missed.
It used `--no-shuffle -j 2 --timeout 5`, cargo test arguments
`--lib --test field --test mutants_1_field`, and function filters covering every
originally missed location. Previously measured timeout locations in unrelated
functions were excluded. A subsequent replay checks the added 67961 square
against the surviving polynomial subtraction mutation, which is caught; another
replay checks the newly derived two-polynomial retry counterexample and also
catches its mutant.

The original 28 comprise 17 detected mutations, ten proven equivalents below,
and one unresolved mutation. Detection includes three timeouts and is not a
claim that all 17 produced a failing assertion. The requested unrestricted
whole-package mutation run remains incomplete. Final gate passes with writable
`XDG_CACHE_HOME` and `GOLANGCI_LINT_CACHE` directories under `target/`.

## Detected mutations from the original inventory

| Location | Mutation or group | Observable failure and regression |
|---|---|---|
| distinct_prime_factors:459:25 | `&&` to `||` | `mutant_factors_large_prime` exceeds the mutation timeout because trial division continues toward the square root of a prime near u64::MAX. |
| distinct_prime_factors:459:13,459:18,459:34,460:17 | `<` to `==` or `>`, `<<` to `>>`, `<=` to `>`, `%` to `/` (five) | `mutant_factors_repeated_fives` exposes the loss of 79 when skipped trial division lets repeated fives fill the output before deduplication. |
| next_trial:500-503 | Six originally missed wheel mutations | `mutant_trial_wheel_steps` requires the exact sequence 2, 3, 5, 7, 11, 13, 17 and detects all current mutations of those wheel steps. |
| rho_divisor:527:53 | `%` to `+` | `mutant_rho_proper_divisors` exposes overflow on the square of 4294967291. |
| rho_divisor:527:48 | `+` to `-` | The square of 67961 in `mutant_rho_proper_divisors` reaches a zero orbit value and then underflows. |
| rho_divisor:527:48 | `+` to `*` | `mutant_rho_proper_divisors` exceeds the mutation timeout on the large prime square. |
| rho_divisor:558:11 | `+=` to `-=` | The product 144757 * 868537 in `mutant_rho_proper_divisors` defeats both c = 1 and c = 0, so the next decrement underflows. |
| rho_divisor:546:15 | `*=` to `+=` | `mutant_rho_proper_divisors` exceeds the mutation timeout when rounds grow linearly on the large prime square. |

The supplied wheel inventory does not identify individual operators, only six
misses at lines 500-503; the direct wheel test detects every generated wheel
mutation, including both match-guard replacements.

## Unresolved survivors

| Location | Mutation | Reason further work is required |
|---|---|---|
| rho_divisor:548:14 | `==` to `!=` | This changes when fallback runs and when a new polynomial is tried; proper divisors in sampled cases do not establish equal termination behavior. |

This entry is not classified as equivalent. No production defect was
established. The remaining work is to resolve this survivor and finish the
unrestricted mutation run.

## Proven equivalent mutations

| Location | Mutation | Code fact establishing equivalence |
|---|---|---|
| Fp::sub:145:34 | first `%` to `+` | The final reduction removes both added multiples of p, and the u32 operands keep the intermediate sum within u64. |
| is_prime_u64:414:10 | `<` to `==` | 4096 is rejected by trial division and the deterministic prime test correctly handles all remaining inputs. |
| is_prime_u64:414:10 | `<` to `<=` | The only changed boundary is 4096, which trial division by 2 rejects before this branch. |
| is_prime_u64:414:15 | `*` to `+` | Lowering the shortcut to 128 delegates additional primes to the same deterministic prime test. |
| is_prime_u64:414:15 | `*` to `/` | Lowering the shortcut to 1 delegates all remaining candidates to the deterministic prime test. |
| distinct_prime_factors:459:13 | `<` to `<=` | The trial wheel never reaches 65536, since every wheel value after 3 is odd. |
| distinct_prime_factors:459:30 | `*` to `+` | Since q + q never exceeds q squared for q >= 2, this only adds bounded trial divisions after all smaller possible prime divisors have been removed. |
| distinct_prime_factors:459:30 | `*` to `/` | Since q / q is 1, this only adds trial divisions up to the unchanged 65536 cutoff and can remove only the remaining prime itself. |
| rho_divisor:537:21 | `<` to `<=` | At k = r the extra batch is empty and recomputes the same gcd before k increases. |
| rho_divisor:539:32 | `-` to `+` | r is a power of two and k a multiple of 128, so both batch lengths are r when k = 0 and 128 otherwise. |

A passing mutation run alone is not proof of equivalence, particularly when
termination may change; the unresolved entry above remains open.

## Original timeout inventory (65)

The supplied inventory gives lines and counts, but not the operators for each
individual timeout. Each row below covers every supplied timeout at that
location. A finite integer type or an overflow panic is not an iteration limit.
A bounded loop in one helper does not bound its callers.

| Function and original lines | Count | Iteration limit and effect |
|---|---:|---|
| Fp::reduce:97 | 2 | No local loop; a wrong residue can prevent progress in caller loops. |
| Fp::sub:144,145 | 6 | No local loop; wrong arithmetic can prevent progress in polynomial callers. |
| Fp::mul:191 | 3 | No local loop; wrong products can prevent progress in caller loops. |
| Fp::pow:215 | 2 | Delegates to pow_mod_u64, normally bounded by 64 exponent shifts. |
| Fp::inv:241,245 | 4 | No local loop; exponentiation is normally bounded but a wrong inverse can stall callers. |
| Fp::order:309,310 | 2 | No explicit cap; correct division decreases e, but mutated division or condition can remove progress. |
| mul_mod_u64:376 | 4 | No local loop; wrong products can stall rho or other callers. |
| pow_mod_u64:382,383,385,386,387,391 | 7 | No explicit cap; right-shifting e normally gives at most 64 iterations, but mutating line 391 can remove progress. |
| is_prime_u64:406,410,411,417,421 | 8 | Trial bases and primes have fixed counts; the d-halving loop has no explicit cap and assumes d is positive. |
| strong_probable_prime:428,433,438 | 6 | Squaring uses the finite range 1..s; callers can still stall after a wrong primality result. |
| distinct_prime_factors:463,468 | 3 | No explicit cap for repeated division or the stack work loop; mutating rest reduction can remove progress. |
| next_trial:499,502,503 | 3 | No local loop; decreasing or repeating q can remove trial-loop progress. |
| pop_stack:515 | 1 | No local loop; changing the empty check can prevent the caller from draining its stack correctly. |
| rho_divisor:525,527,531,537,544,546,550,555,558 | 11 | No fixed limit on polynomial retries, doubling rounds, or fallback gcd iterations; changed progress can run without a limit. |
| gcd_u64:564,566 | 2 | No explicit cap; Euclidean remainder normally decreases b, but a mutated update can cycle. |
| narrow:573 | 1 | No local loop; a wrong fallback value may stall arithmetic callers. |

In rho, the `0..r` and batch ranges are finite separately; they do not bound the
outer search. In particular lines 525, 527, 531, 537, 544, 546, 550, 555 and 558
can affect searches without a fixed iteration limit. No production fix is made.
