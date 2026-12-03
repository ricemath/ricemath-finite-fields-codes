Before: 35 uncaught mutants; killed by this row: 15; equivalent: 20.

Locations below use the original packet's line numbers and name the unchanged function.
Only test modules in production source files are changed.

The tests exercise the C9 trial sequence, coefficient-draw count, unchanged output on
capacity failure, stack product boundaries, monomial identities, and multiplicity 12.
The C9 constants are exact evaluations of the arithmetic specified in the module doc;
the geometric-sum case follows from `(x - 1)^13 = x^13 - 1` over GF(13).

Equivalent means indistinguishable through the supported API and its internal invariants;
it does not assert equality on arbitrary malformed internal buffers.

| Location | Mutation | Checkable reason |
|---|---|---|
| factor::trial 106 | `+` to `*` | Since `i * 1 = i`, only the final, unused Frobenius update is added. |
| factor::trial 106 | `<` to `<=` | Only the final, unused Frobenius update is added. |
| factor::trial 113 | `-` to `/` | For odd prime p, `(p / 1) / 2 = (p - 1) / 2` in integer arithmetic, and characteristic two skips this branch. |
| factor::write 153 | `>` to `>=` | Split stores only nonconstant factors, so parts have length zero or at least two. |
| factor::write 161 | `>` to `>=` | Split stores only nonconstant factors, so no length-one entry can enter the copy filter. |
| factor::equal_degree_factorization 217 | `/` to `%` | Valid d divides the degree, so the changed early check asks for zero slots, but write repeats the same capacity check using the actual factor count before changing out. |
| poly::mul_buf 209 | `-` to `+` | The two extra high coefficients have empty summation ranges and setting zero beyond the result cannot change its length. |
| poly::mul_buf 209 | `-` to `/` | Division by one adds one high coefficient with an empty summation range. |
| poly::mul_buf 210 | `-` to `+` | The two extra lower summands read coefficients at or above `b.len()`, which are zero. |
| poly::mul_buf 210 | `-` to `/` | The extra lower summand reads coefficient `b.len()`, which is zero. |
| poly::mul_buf 211 | `-` to `+` | The extra upper summands read coefficients at or above `a.len()`, which are zero. |
| poly::mul_buf 211 | `-` to `/` | The extra upper summand reads coefficient `a.len()`, which is zero. |
| sqfree::write_parts 95 | `>` to `>=` | All stored parts are nonconstant because both callers filter out units. |
| sqfree::write_parts 99 | `>` to `>=` | No stored part has length one under either caller's invariant. |
| sqfree::squarefree_factorization 145 | `>` to `>=` | The extra iteration for the monic constant one immediately breaks at `c.len() < 2` without storing anything. |
| sqfree::squarefree_factorization 161 | `<` to `<=` | Residual c is a p-th power, so its length cannot be two for any prime p. |
| sqfree::squarefree_factorization 161 | `<` to `==` | Residual c is a nonzero monic polynomial, so its length cannot be zero. |
| sqfree::distinct_degree_factorization 215 | `>` to `>=` | The additional constant case has constant gcd, so the second conjunct remains false. |
| sqfree::distinct_degree_factorization 223 | `+` to `*` | Extra iterations cannot separate two remaining factors of degree at least d+1 when the remaining degree is below 2(d+1), and any extracted sole factor gets its actual degree. |
| sqfree::distinct_degree_factorization 233 | `>` to `>=` | The added residual unit is filtered out by write_parts and one extra slot fits since eleven positive distinct degrees already exceed degree 64. |

The 15 targeted non-equivalent changes are covered as follows:

| Location | Mutation(s) | Test |
|---|---|---|
| factor::next 85, 86, 87 | Each `^` to `&` or `\|`, each `>>` to `<<` (9) | `prescribed_trial_sequence` |
| factor::trial 92 | `-` to `+` or `/` (2) | `trial_draws_only_coefficients_below_the_degree` |
| poly::mul_buf 202 | `-` to `/`, `>` to `==` or `>=` (3) | `scratch_product_capacity_and_monomial_identity` |
| sqfree::squarefree_factorization 153 | `>` to `>=` | `multiplicity_beyond_part_capacity_does_not_store_units` |

Timeout review covers all 40 original entries; grouped alternatives have identical
termination considerations. A degree-decreasing argument describes real code only:
a mutation can destroy that argument. An arithmetic overflow is not an iteration cap.

| Location | Mutation(s) | Iteration limit and consequence |
|---|---|---|
| factor::next 83 | return 0; return 1 (2) | No loop here, but split has no retry limit and constant trials can retry forever. |
| factor::trial 95 | `==` to `!=` | The trial loops are degree-bounded, but split has no retry limit if the wrong characteristic branch cannot split. |
| factor::trial 101 | `==` to `!=` | The trial loops are degree-bounded, but split has no retry limit if the wrong trace/norm cannot split. |
| factor::trial 106 | `<` to `==` or `>` (2) | The trial loops are degree-bounded, but missing Frobenius updates can leave split retrying without a limit. |
| factor::trial 110 | `!=` to `==` | The trial loops are degree-bounded, but the wrong final transform can leave split retrying without a limit. |
| factor::trial 113 | `-` to `+`; `/` to `%` or `*` (3) | Powers have at most 64 bit iterations, but split has no retry limit for unsuccessful transforms. |
| factor::split 134 | `-` to `+` or `/` (2) | No retry limit; failing to recognize a completed factor can keep putting it back on the stack. |
| factor::split 139 | `>` to `<` or `>=`; `&&` to `\|\|`; `<` to `<=`, `==` or `>` (6) | No iteration limit; rejecting proper splits or accepting a unit/whole part can prevent progress indefinitely. |
| factor::equal_degree_factorization 214 | `\|\|` to `&&` | No limit in downstream split; accepting invalid degree input can make the leaf condition unreachable. |
| poly::Buf::degree 74 | return Some(0); return Some(1) (2) | No loop here; false degrees can prevent termination of division and Euclid, neither of which has an iteration cap. |
| poly::Buf::coeff 79 | return 1 | No loop here; a fictitious leading coefficient can defeat division's degree decrease with no iteration cap. |
| poly::Buf::trim 99 | empty body; `>` to `<` or `==` (3) | Empty body has no loop; the altered comparisons stop or panic, but stale lengths can make downstream division run without an iteration cap. |
| poly::Buf::trim 100 | `-=` to `+=` or `/=` (2) | No iteration limit; division by one never reduces len when the trailing coefficient is zero, while increment eventually overflows rather than trimming. |
| poly::div_rem_buf 229 | `<` to `<=` | No explicit cap; division itself stops earlier, but an unchanged equal-degree remainder can cycle in downstream Euclid without a cap. |
| poly::div_rem_buf 232 | `-` to `+` or `/` (2) | No iteration limit; a wrong shift need not cancel the leading term. |
| poly::div_rem_buf 236 | `+` to `*` or `-` (2) | No iteration limit; reading the wrong coefficient can prevent cancellation. |
| poly::div_rem_buf 237 | `+` to `*` or `-` (2) | No iteration limit; writing the wrong coefficient can prevent cancellation. |
| poly::pow_mod_buf 286 | `&` to `^`; `==` to `!=` (2) | Its bit loop is bounded by 64, but wrong powers can feed factor::split, which has no retry limit. |
| sqfree::add_part 79 | `==` to `!=` | No loop beyond bounded slice search here; loss of factor grouping can feed invalid parts into split with no retry limit. |
| sqfree::squarefree_factorization 150 | `>` to `>=` | No iteration cap; monic w=1 stays one forever, with checked i overflow only after an impractical number of iterations. |
| sqfree::distinct_degree_factorization 223 | `*` to `/` | No explicit iteration cap; d still increases, but a zero bound can retain a constant residual indefinitely until arithmetic overflow. |
| sqfree::distinct_degree_factorization 224 | `+=` to `*=` | No iteration limit; d starts at zero and stays zero, so an unremoved residual can loop forever. |

The targeted tool run also injected `factor::entry` field deletions at 72:9
(`len`) and 73:9 (`multiplicity`) outside the requested regex; the first timed out
and the second was MISSED before `equal_degree_exact_output_preserves_factor_metadata`
was added to check successful output lengths and multiplicities. These two additions
to the tool output are outside the original count of 35.

Verification uses cargo-mutants 27.1.0. The exact original-list selection ran 37
cases because the tool also injected the two field deletions: 15 caught, 20 MISSED,
and two TIMEOUT. One timeout was the already-proved equivalent upper-bound division
at poly:211:32; the other was the injected entry length deletion. Every MISSED in
that run is recorded above. The metadata regression was added after that run.

The unrestricted command was attempted first; subsequent sweeps selected the
library and affected integration suites for build and test. Shared `/tmp` filled,
so later runs placed scratch directories under ignored `target/`. Short test
limits produced resource-sensitive timeouts even on an unmutated affected-suite
baseline; these are not evidence of a defect in the unchanged production code.
The separate 30-second recheck of poly:211:32 (`-` to `/`) completed as MISSED
with the unit tests, confirming the zero-coefficient equivalence without a timeout.
A subsequent separate metadata sweep ran both injected entry-field deletions against
the finished integration test and caught both (2 tested, 2 caught).
The broad affected-suite scan was interrupted for the session limit after its report
recorded 121 of 261 mutations: 82 caught, 6 MISSED, 18 TIMEOUT, 15 unviable.
Its six MISSED entries were the two mutations each at poly:209:36, poly:210:43,
and poly:211:32, all documented above. The complete 261-mutant sweep is unverified;
the original 35 are covered by the targeted runs and the equivalence table.
The declared `tools/gate.sh` exited zero and ended with `GATE GREEN`, including
standard/no_std Rust tests, microcontroller build, Go checks, and Perl checks.
It used writable `XDG_CACHE_HOME` and `TMPDIR` under ignored `target/`; the gate
script and repository configuration were unchanged.
