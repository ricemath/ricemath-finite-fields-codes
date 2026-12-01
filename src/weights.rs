//! The weight distribution of a linear code over GF(p), the Krawtchouk polynomials and the
//! `MacWilliams` identity (the weight distribution of the dual code).
//!
//! Status: planned. Row `WEIGHT-DISTRIBUTION-AND-MACWILLIAMS` writes this module and its test
//! file `tests/weights.rs`, and sets `status: implemented` in `spec/weights.yaml`. Nothing else
//! is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the routes):
//!
//! ```text
//! pub fn weight_distribution(field: Fp, n: usize, k: usize, generator: &[u32], out: &mut [u64]) -> Result<(), Error>
//! pub fn krawtchouk(q: u32, n: u32, j: u32, x: u32) -> Result<i128, Error>
//! pub fn macwilliams(q: u32, n: usize, k: u32, a: &[u64], out: &mut [u64]) -> Result<(), Error>
//! ```
//!
//! `weight_distribution`: `generator` is the `k x n` matrix, row-major; `out[w]` (`w = 0..=n`)
//! is the number of the `p^k` messages `u` whose codeword `u G` has Hamming weight `w` (a
//! matrix of rank below `k` counts each codeword `p^(k - rank)` times); `out[n+1..]` is set to
//! 0. Enumerate the messages in any order (for example as base-p counters, adding a row of `G`
//! to the codeword at each step).
//!
//! `krawtchouk`: `K_j(x) = sum_s (-1)^s (q-1)^(j-s) C(x, s) C(n-x, j-s)`, the sum over
//! `s = max(0, j - (n - x)) ..= min(j, x)` ascending, each term and each partial sum in `i128`
//! with checked operations (`Error::Overflow` on any overflow).
//!
//! `macwilliams`: `out[j] = q^-k sum_{i=0..=n} a[i] K_j(i)` (`j = 0..=n`; `out[n+1..]` zero).
//! The sum runs ascending in `i` with checked `i128` products and partial sums; `Overflow` when
//! a `K`, a product or a partial sum overflows, or a result is above `u64::MAX`; `InvalidInput`
//! `"a"` when a sum is negative or not a multiple of `q^k` (then `a` is not the distribution
//! of a linear code). `q` need not be prime.
//!
//! Inputs, checked first in the order of the arguments: `n` in `1..=64` (`weight_distribution`)
//! or `n <= 64` (`krawtchouk`, `macwilliams`; else `InvalidInput` `"n"`); `k` in `1..=n` and
//! `p^k <= 2^24` (`"k"`); `generator` exactly `k n` entries, each below `p` (`"generator"`);
//! `q >= 2` (`"q"`, checked before `n`); `j <= n` (`"j"`), `x <= n` (`"x"`); `a` exactly
//! `n + 1` entries with the sum `q^k` (sum and power in `u128`; an overflow of either is
//! `InvalidInput` `"a"`); `out` at least `n + 1` entries (`BufferTooSmall` `"out"`).
