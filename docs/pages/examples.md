# Worked examples

These examples show small tasks from coding and data checks.

## Repair a damaged seven bit message

A seven bit Hamming word carries four message bits. The received word has one flipped bit.

```rust
use ricemath_finite_fields_codes::{hamming_decode, hamming_encode};
let sent = hamming_encode(3, 5)?;
let decoded = hamming_decode(3, sent ^ 4)?;
println!("{} {} {}", sent, decoded.message, decoded.errors);
```

```python
import pyrmathfinitefieldscodes as ff

sent = ff.hamming_encode(3, 5)
decoded = ff.hamming_decode(3, sent ^ 4)
print(sent, decoded.message, decoded.errors)
```

Printed result:

```text
45 5 1
```

The decoder restores message 5 and reports one corrected bit.

## Split a quadratic over GF(5)

A sensor check can factor the polynomial x² + 4 over the five element field. Coefficients are listed from the constant term upward.

```rust
use ricemath_finite_fields_codes::{Factor, Fp, factor};
let mut out = [Factor::EMPTY; 2];
let count = factor(Fp::new(5)?, &[4, 0, 1], &mut out)?;
for item in out.iter().take(count) {
    println!("{:?} {}", item.poly(), item.multiplicity);
}
```

```python
import pyrmathfinitefieldscodes as ff

out = [None] * 2
count = ff.factor(5, [4, 0, 1], out)
for item in out[:count]:
    print(item.coeffs[: item.len], item.multiplicity)
```

Printed result:

```text
[1, 1] 1
[4, 1] 1
```

The factors x + 1 and x + 4 multiply back to x² + 4 modulo 5.

## Check the limit for a short binary code

A binary link needs a code of length 7 bits with minimum distance 3 bit positions. The sphere volume and Hamming bound give an exact upper limit.

```rust
use ricemath_finite_fields_codes::{hamming_bound, singleton_bound, sphere_volume};
println!("{} {} {}", sphere_volume(2, 7, 1)?, hamming_bound(2, 7, 3)?, singleton_bound(2, 7, 3)?);
```

```python
import pyrmathfinitefieldscodes as ff

print(ff.sphere_volume(2, 7, 1), ff.hamming_bound(2, 7, 3), ff.singleton_bound(2, 7, 3))
```

Printed result:

```text
8 16 32
```

The Hamming bound allows at most 16 codewords, while Singleton allows at most 32.
