# Benchmarks and SIMD candidates

## Finding for SIMD part 1 (batch API)

No public function qualifies for a batch API with scalar lane kernels. Parts 2 to 4 have no kernel to
speed up, so they have no work until a function qualifies.

The batch rule needs a fixed sequence of float arithmetic (add, subtract, multiply, divide, square root,
polynomial), checked with `to_bits` for f64 and f32. This crate has no f64 or f32 function. All values
are exact integers or finite-field elements (AGENTS.md, section 2, rule 5). So the bit rule and the f64
and f32 tests cannot be stated for any function.

## Reason for each candidate

| Candidate | Reason it is left out |
| --- | --- |
| `hamming_encode`, `hamming_syndrome`, `extended_hamming_encode` | One call is a few bit operations on one `u64`. There is no float arithmetic. The cost of a batch call is the same order as the work. |
| `hamming_decode`, `extended_hamming_decode` | A syndrome lookup and a branch for each word. The branch depends on the data, so lanes do not run the same steps. |
| `sphere_volume`, `hamming_bound`, `gilbert_varshamov_bound`, `plotkin_bound`, `singleton_bound`, `griesmer_length` | `u128` sums and products with a checked overflow error. The error ends the loop early, and 128-bit lanes have no SIMD multiply. |
| `krawtchouk` | An `i128` sum with checked steps and early errors. Same reason. |
| `weight_distribution`, `macwilliams` | Already slice based. Each call takes a whole code, not one input. |
| `bch`, `rs_decode`, `bch_decode`, `factor`, `irreducible`, `sqfree` | They search or loop until a condition holds (early stop), or work on variable length polynomials in `Buf`. |
| `field` operations | Table or modular steps with a data dependent error path. No float arithmetic. |

## Next step

An integer batch API for the Hamming functions is possible, but it is a different row. It needs the
owner to change the rule from f64 and f32 bits to integer equality. The `simd` feature is not added, and
`forbid(unsafe_code)` is unchanged.

## Prime-field modular exponentiation (64-bit odd modulus)

The dependency-free manual benchmark is `benches/field_pow.rs`; run it with
`cargo bench --offline --locked --bench field_pow`. It times one million calls at the largest
supported prime field modulus (`4_294_967_291`), with varying exponents. The old path is the prior
square-and-multiply loop using `u128` remainder; the new path is `Fp::pow` using Montgomery
multiplication. One run measured 339.1 ms old and 306.3 ms new (about 1.11x faster). Both sinks
matched. This measurement is informational and no test depends on timing.
