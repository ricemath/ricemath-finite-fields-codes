Previously missed: 36; killed by this row: 0; equivalent: 35; unresolved: 1.

Production code is unchanged. Locations refer to the packet's production lines.
The 35 equivalences below concern supported inputs and reachable internal states;
arbitrary malformed private buffers are outside those invariants. Earlier mutation
rows already exercise these areas; this row adds direct arithmetic-helper tests and
public validation/capacity regressions. The count killed is restricted to the
original 36, not additional mutations caught by these tests.

| Location | Mutation | Code fact establishing equivalence |
|---|---|---|
| bch::generator:107 | `\|` to `^` | Minimal-polynomial coefficients are binary and each shifted coefficient occupies a distinct bit. |
| bch::check_code:131 | `-` to `/` | n is odd, so integer n/2 equals (n-1)/2. |
| bch::bch_encode:241 | `^` to `\|` | The shifted message has zero low degree bits and the remainder has only those bits. |
| bch::bch_syndromes:286:76 | `!=` to `==` | Complementing every coefficient adds 1+x+...+x^(n-1), whose value is zero at every syndrome point because beta^n=1 and beta!=1. |
| bch::qr_generators:324 | `\|` to `^` | Bit n and bit zero are distinct for every accepted n. |
| bch::qr_generators:333 | first `^` to `\|` | Nonzero squares modulo a prime never include exponent zero, so bit zero of squares is clear. |
| bch::qr_generators:333 | second `^` to `\|` | The nonsquares mask also excludes exponent zero, so its bit zero is clear. |
| bch::qr_generators:338 | `-` to `/` | For odd n, integer (n/1)/2 equals (n-1)/2. |
| bch::cyclic_encode:375:10 | `<` to `<=` | The extra rejected mask g=2 represents x, which never divides x^n+1, so the later divisibility check already rejects it. |
| bch::cyclic_encode:375 | `\|` to `^` | Bit n and bit zero in the modulus are distinct. |
| bch::cyclic_encode:383 | `^` to `\|` | Shifted message and remainder occupy disjoint bit ranges. |
| factor::trial:111 | `+` to `*` | Replacing i+1 by i*1 adds only a final Frobenius update whose result is unused. |
| factor::trial:111 | `<` to `<=` | Only the final unused Frobenius update is added. |
| factor::trial:118 | `-` to `/` | For odd prime p, integer (p/1)/2 equals (p-1)/2; the binary branch skips this calculation. |
| factor::write:158 | `>` to `>=` | Stored factors have length zero or at least two, never one. |
| factor::write:166 | `>` to `>=` | The same nonconstant-factor invariant applies to the copying filter. |
| field::Fp::sub:145 | first `%` to `+` | Final reduction removes the added multiples of p and u32 operands cannot overflow the u64 intermediate. |
| field::is_prime_u64:414 | `<` to `==` | 4096 fails earlier trial division; remaining inputs use the deterministic primality test. |
| field::is_prime_u64:414 | `<` to `<=` | The changed boundary 4096 fails trial division by two before reaching the shortcut. |
| field::is_prime_u64:414 | `*` to `+` | Lowering the shortcut to 128 sends additional candidates to the same deterministic test. |
| field::is_prime_u64:414 | `*` to `/` | Lowering the shortcut to one sends all remaining candidates to the deterministic test. |
| field::distinct_prime_factors:459 | `<` to `<=` | The wheel after three contains only odd numbers and cannot reach 65536. |
| field::distinct_prime_factors:459 | `*` to `+` | q+q is at most q² for q>=2, so extra bounded divisions occur only after smaller possible divisors have been removed. |
| field::distinct_prime_factors:459 | `*` to `/` | q/q is one, extending trial division only to the unchanged cutoff and possibly removing the remaining prime itself. |
| field::rho_divisor:537 | `<` to `<=` | The extra batch at k=r is empty and recomputes the unchanged gcd. |
| field::rho_divisor:539 | `-` to `+` | r is a power of two and k a multiple of 128, so both capped batch lengths equal r for r<128 and 128 otherwise. |
| sqfree::write_parts:95 | `>` to `>=` | Both callers store only nonconstant parts. |
| sqfree::write_parts:99 | `>` to `>=` | No part supplied by either caller has length one. |
| sqfree::squarefree_factorization:145 | `>` to `>=` | The additional iteration for monic one immediately breaks at the constant residual without storing anything. |
| sqfree::squarefree_factorization:161 | `<` to `==` | The residual is nonzero and monic, hence cannot have length zero. |
| sqfree::squarefree_factorization:161 | `<` to `<=` | The residual is a p-th power, whose degree cannot be one. |
| sqfree::distinct_degree_factorization:215 | first `>` to `>=` | The added constant case still has constant gcd, leaving the second conjunct false. |
| sqfree::distinct_degree_factorization:223 | `+` to `*` | Extra iterations cannot separate multiple remaining factors when their total degree is below twice the next possible irreducible degree. |
| sqfree::distinct_degree_factorization:233 | `>` to `>=` | The additional unit is filtered from output and eleven part slots suffice since eleven distinct positive degrees require degree at least 66. |
| factor::equal_degree_factorization:222 | `/` to `%` | Valid d divides degree, so the early capacity check asks for zero entries, but write checks the actual factor count before touching out. |

## Timeout inventory

Each row covers all alternatives at the supplied locations; the counts sum to
103. A finite integer type and eventual overflow do not constitute iteration
limits. A bounded helper does not bound the loops in its callers.

| Function and original lines | Count | Iteration limit and consequence |
|---|---:|---|
| bch::generator:75,98 | 2 | Exponent and coefficient ranges are finite, but the coset loop has no explicit limit and a wrong update may never return to e. |
| bch::check_code:115,131 | 7 | Primitive-order checking uses 1..=n, but a weakened t check can pass an exponent n to the unbounded coset loop. |
| bch::bch_generator:172 | 1 | No local loop; downstream generator cosets have no explicit iteration limit. |
| bch::binary_rem:294 | 4 | No explicit limit; wrong degree comparison or update can stop leading-degree decrease. |
| factor::trial:100,111,118 | 5 | Trial loops use finite degree ranges, but wrong transforms can feed split, which has no retry limit. |
| factor::split:139,144 | 8 | No retry limit; an unsplit part can be pushed back forever or units can defeat progress. |
| factor::equal_degree_factorization:219 | 1 | No local loop; accepting mixed or wrong degrees can leave split retrying without limit. |
| field::Fp::reduce:97 | 2 | No local loop; wrong coefficients can stall unbounded polynomial caller loops. |
| field::Fp::sub:144,145 | 3 | No local loop; wrong subtraction can prevent leading-term cancellation in callers. |
| field::Fp::mul:191 | 4 | No local loop; wrong products can prevent progress in division or factorization. |
| field::Fp::pow:215 | 2 | Exponentiation normally takes at most 64 shifts, but incorrect results can stall unbounded callers. |
| field::Fp::inv:241,245 | 4 | No local loop apart from bounded exponentiation; wrong inverses can stall polynomial division. |
| field::Fp::order:309,310 | 2 | No explicit iteration cap; successful divisions normally decrease e, which mutations can defeat. |
| field::mul_mod_u64:376 | 6 | No local loop; wrong arithmetic can stall rho searches without a limit. |
| field::pow_mod_u64:382,383,385,386,387,391 | 11 | No explicit cap; e normally shifts to zero within 64 steps, but a mutated shift can remove progress. |
| field::is_prime_u64:406,410,411,417,421 | 8 | Prime and base arrays are finite; the d-halving loop has no explicit cap and requires positive d. |
| field::strong_probable_prime:428,433,438 | 8 | The squaring range 1..s is finite; incorrect primality answers can stall factorization callers. |
| field::distinct_prime_factors:463,468 | 3 | Neither repeated division nor stack processing has an explicit cap; mutated progress can cycle. |
| field::next_trial:499,502,503 | 3 | No local loop; repeated or decreasing trial divisors can defeat the caller's progress. |
| field::pop_stack:515 | 1 | No local loop; the wrong empty check can keep the caller processing an undrained stack. |
| field::rho_divisor:525,527,531,537,544,546,550,555,558 | 11 | No explicit limit on polynomial retries, doubling rounds or fallback iterations; each finite batch does not bound the search. |
| field::gcd_u64:564,566 | 2 | No explicit cap; Euclidean remainder normally decreases b, but a wrong update can cycle. |
| field::narrow:573 | 1 | No local loop; wrong fallback values can defeat callers' progress. |
| sqfree::add_part:79 | 1 | Slice search is bounded; wrong grouping can feed invalid parts into unbounded factor splitting. |
| sqfree::squarefree_factorization:150 | 1 | No iteration cap; accepting w=1 repeatedly keeps it unchanged and only eventual checked overflow stops i. |
| sqfree::distinct_degree_factorization:223,224 | 2 | No explicit cap; replacing degree increment by multiplication leaves d zero, while dividing the loop bound can keep constants in the loop. |


## Unresolved mutation

| Location | Mutation | Current evidence and remaining requirement |
|---|---|---|
| field::rho_divisor:548 | `==` to `!=` | Skipping recovery when a batch gcd equals n retries another polynomial; a returned proper divisor remains valid, but equivalence of termination has not been established. |

The existing `mutant_rho_proper_divisors` test has a two-second standard-mode
watchdog and checks divisibility and properness, rather than requiring a particular
factor from a helper whose contract permits either factor. Passing selected
semiprimes is insufficient to prove this mutation equivalent. A bounded witness
or a proof covering termination remains necessary; production code is untouched.

## New regression criteria

- Given invalid cyclic or QR inputs, when constructing a code, then validation
  names the first invalid argument (`tests/mutants_5_bch_field.rs`,
  `invalid_cyclic_arguments_preserve_validation_order` and
  `qr_input_boundaries_reject_composites_and_wrong_residues`).
- Given an invalid BCH word or short syndrome buffer, when checking syndromes,
  then the error is exact and the buffer is unchanged
  (`tests/mutants_5_bch_field.rs`, `bch_syndrome_errors_do_not_write_the_buffer`).
- Given x(x+1), when factoring with insufficient capacity, then the output is
  unchanged; when grouping with exact capacity, then coefficients and labels are
  exact (`tests/mutants_5_bch_field.rs`,
  `factor_output_capacity_is_checked_before_writing`).
- Given zero, units and maximal integer residues, when invoking modular helpers,
  then exact identities and both strong-test acceptance paths hold
  (`src/field.rs`, `modular_helpers_preserve_units_zero_and_large_residues`
  and `strong_prime_test_covers_both_accepting_residues`).

## Verification

The unrestricted command found 498 mutants and passed its unmutated baseline
(29 seconds build, 22 seconds test); it was interrupted to prioritize the original
36 and the repository gate. The original-list replay selects the exact mutation
names with cargo-mutants 27.1.0 and runs the library plus affected integration
suites. Final replay and gate results will be recorded below.

The isolated direct-helper replay caught all eight selected mutations in 32
seconds, with no TIMEOUT; its unmutated baseline passed. These eight are additional
to the original 36 and do not inflate the first-line killed count.

| Location | Additional mutation(s) caught | New test |
|---|---|---|
| field::mul_mod_u64:376:27 | `*` to `+` or `/` (2) | `modular_helpers_preserve_units_zero_and_large_residues` |
| field::pow_mod_u64:383:22 | `%` to `/` or `+` (2) | `modular_helpers_preserve_units_zero_and_large_residues` |
| field::pow_mod_u64:385:21 | `%` to `/` or `+` (2) | `modular_helpers_preserve_units_zero_and_large_residues` |
| field::strong_probable_prime:433:15 | `\|\|` to `&&` | `strong_prime_test_covers_both_accepting_residues` |
| field::strong_probable_prime:438:14 | `==` to `!=` | `strong_prime_test_covers_both_accepting_residues` |

The first isolated replay caught seven and missed the initial-base addition at
field:383:22; adding the exact exponent-one identity with modulus u64::MAX caught
it in the final replay. The real helper passes that identity in under 0.01 seconds.
A prior helper replay failed its build baseline when shared temporary storage
filled; a later run used scratch space below target. Running older factorization
tests alongside direct assertions can still time out under broken arithmetic, so
the final helper replay selects only the two new field tests. No production defect
has been established.

The exact original-list replay completed in ten minutes: 38 tested, 34 MISSED,
two caught and two unviable. The two caught cases were the tool's injected
Factor metadata deletions. The two unviable cases were the shortcut multiplications
at field:414:15; a separate library-only replay with target scratch space tested
both successfully and reported both MISSED in ten seconds. Thus all 36 original
mutations have a tested outcome, and every MISSED has a row above (35 equivalent,
one unresolved); none of the original mutations is claimed newly killed.

Both unrestricted 498-mutant sweeps were attempted. The second passed its final
unmutated baseline (127 seconds build, 46 seconds test), then was interrupted by
its 180-second budget before any completed mutation outcome. These attempts do
not establish a completed unrestricted sweep. The original-list replay and eight
isolated helper checks are the completed mutation results.

Gate environment: XDG_CACHE_HOME, GOCACHE and GOLANGCI_LINT_CACHE use writable
caches below target; OCTAVE_HISTFILE is /dev/null. TMPDIR must use the assigned
external temporary directory: the Octave package test deliberately rejects package
output inside the checkout. That isolated test passes 2/2 with the external path.
These are process settings only; no gate or port source was changed.

Final gate reached XLL clang-tidy/cppcheck at the session limit; GATE GREEN was not observed. All earlier gate stages, including Octave with external temporary storage, passed. A complete gate run remains required.
