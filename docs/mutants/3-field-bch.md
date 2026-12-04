Previously missed: 38; killed by this row: 3; equivalent: 34; unresolved: 1.

Locations use the packet's production line numbers. No production code changes.
The inventory gives locations and counts, not the operators; the replay below
selects all generated operators at those locations rather than guessing which
ones survived the original run. Passing alone does not establish equivalence.
The packet inventory predates other mutation rows; existing tests also catch
some entries, so witness counts do not claim exclusive first detection.

The new integration tests use exact mathematics: the roots 1 and 2 of x²+2
in GF(3), the two rootless binary cubics whose product is 1+x+...+x^6,
the repetition code of length three, the constant polynomial one,
and congruence modulo the largest u32 prime. No fixture file is changed.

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

The syndrome regression also checks x+1 in GF(4), where field addition
differs from bitwise OR. The replay determines which operators survive.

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

No production defect has been established. The unrestricted mutation run and
location-filtered results are recorded below after verification.

## New regression witnesses

| Location | Mutation | Failing assertion witness |
|---|---|---|
| factor::equal_degree_factorization:222:35 | `/` to `*` | With degree six and d=3, exactly two output slots must succeed rather than report that eighteen slots are needed. |
| field::rho_divisor:527:48 | `+` to `*` | The isolated proper-divisor witness fails its two-second search assertion and kills and reaps the stalled child. |
| field::rho_divisor:546:15 | `*=` to `+=` | The same bounded witness rejects the stalled search after changing round growth to addition. |
| bch::cyclic_encode:375:10 | `<` to `==` (additional coverage) | Generator zero must return InvalidInput(g), rather than reach ilog2(0). |
| bch::bch_syndromes:286:44 | `^` to `\|` (additional coverage) | The second syndrome of x+1 in GF(4) must be two, rather than three. |

| Given / When / Then | Rust test in tests/mutants_3_field_bch.rs |
|---|---|
| Given g=0, when cyclic encoding validates g, then it returns InvalidInput(g). | cyclic_zero_generator_is_rejected |
| Given two linear factors over GF(3) or two binary cubic factors, when splitting receives exactly two slots, then both sorted factors and their multiplicities are returned; one slot for the linear factors reports needed=2. | equal_degree_accepts_exact_output_capacity |
| Given a nonzero constant or linear polynomial, when square-free or distinct-degree grouping runs, then the exact part count and cleared unused entries match the degree boundary. | constant_and_linear_factorization_boundaries |
| Given unreduced u32 representatives at the largest modulus, when subtraction runs, then the exact residues agree with integer congruence. | reduced_subtraction_at_largest_modulus |
| Given the length-three repetition code and polynomials 1 and x+1, when encoding or evaluating syndromes, then the exact bits and GF(4) evaluations match and unused output is cleared. | highest_bch_message_and_single_low_bit_syndromes |

The first focused witness run tested five mutations (the tool additionally
injected two deletions in Factor construction): four were caught and the
degree/d to degree*d mutation survived the degree-one-only case. The final
capacity witness adds d=3; its separate recheck caught all five mutations. Both injected
metadata deletions were caught by the new output checks.

## Search changes requiring further evidence

| Location | Mutation | Current limit of the evidence |
|---|---|---|
| field::rho_divisor:548:14 | `==` to `!=` | Reversing fallback selection still returns proper divisors in sampled cases, but equal termination behavior is unproved, so this is not classified as equivalent. |

## Additional survivor from the expanded location selection

| Location | Mutation | Checkable reason |
|---|---|---|
| factor::equal_degree_factorization:222 | `/` to `%` | Valid d divides the degree, so the early check asks for zero slots, but write repeats the capacity check using the actual factor count before writing output. |

This additional equivalent is outside the packet's original 38-count accounting.
The zero-generator comparison and syndrome XOR/OR witnesses supply additional
regressions outside the original survivor inventory. The expanded selection
tests every operator at the named lines, including ones
not listed as original survivors.

The syndrome predicate reversal is an equivalent original survivor: all-ones
is a codeword, so complementing a word leaves its syndromes unchanged. The
new syndrome XOR/OR witness is an additional regression, outside the original
38. The cyclic g<=2 survivor is also equivalent because x does not divide x^n+1.
Thus the original accounting is three assertion kills, 34 equivalences and
one rho fallback change requiring further evidence.

## Verification results from the earlier attempt

cargo-mutants 27.1.0 completed the expanded location selection: 129 tested,
72 caught, 35 MISSED, 22 TIMEOUT, zero unviable. Every MISSED entry is in the
original equivalence table, the additional-survivor table or the rho fallback
row. The selection used `--no-shuffle -j 2 --jobserver-tasks 2 --timeout 8`
and cargo test arguments `--lib --test mutants_3_field_bch --test field
--test bch --test qr_codes --test factor --test sqfree`. The eight-second
limit is a harness bound, not a new test or proof of nontermination; in
particular the bounded extended trial-division equivalent at field:459 (`*`
to `/`) timed out under concurrent verification.

The separate final witness selection used only `--test mutants_3_field_bch`
and caught all five generated mutations, including the tool's two extra
Factor metadata deletions. The full final core Rust suite and its 86 doctests
passed. The new integration suite passed in standard and no_std modes in
0.42 and 0.80 seconds respectively; a later complete-suite run took 0.89
seconds for this file. Focused clippy with warnings denied also passed.

## Verification after the merge

The bounded private-helper witness passes in 0.19 seconds with std; no_std
retains direct proper-divisor assertions. Its std subprocess is killed and
reaped after two seconds, below the five-second per-test requirement. Focused
clippy with warnings denied passed. Given these square and semiprime inputs,
when rho runs, then it must return proper divisors within the test bound
(`src/field.rs`, `field::tests::mutant_rho_proper_divisors`).

cargo-mutants 27.1.0 tested all five generated alternatives at field:527:48,
546:15 and 548:14 against that witness: four caught, one MISSED, no TIMEOUT.
The MISSED fallback reversal is the unresolved row above, not an equivalence.
The search-time assertions add a regression bound, not a library runtime promise.

The unrestricted full-suite replay with an eight-second timeout stopped at
its unmutated baseline; it tested no mutations. The all-498 replay with the
relevant Rust test files passed its baseline in three seconds and is recorded
below on completion. Both replays use two jobs and two jobserver tasks to
respect the repository CPU limit; their timeout differs from the packet command.
