//! Exact polynomial counts and independent enumeration properties (route P).
#[cfg(test)]
mod common;

use ricemath_finite_fields_codes::Fp;
use ricemath_finite_fields_codes::irreducible::{
    count_irreducible, count_primitive, is_irreducible, is_primitive,
};

#[test]
fn enumerated_counts() {
    for p in [2_u32, 3] {
        let field = Fp::new(p).unwrap();
        for m in 1..=8_u32 {
            let mut irreducible = 0_u128;
            let mut primitive = 0_u64;
            for mut code in 0..p.pow(m) {
                let mut f = vec![0; usize::try_from(m).unwrap()];
                for c in &mut f {
                    *c = code % p;
                    code /= p;
                }
                f.push(1);
                irreducible += u128::from(is_irreducible(field, &f).unwrap());
                primitive += u64::from(is_primitive(field, &f).unwrap());
            }
            let m = usize::try_from(m).unwrap();
            assert_eq!(count_irreducible(field, m), Ok(irreducible));
            assert_eq!(count_primitive(field, m), Ok(primitive));
            assert!(u128::from(primitive) <= irreducible);
        }
    }
}
