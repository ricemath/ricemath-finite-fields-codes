//! Generated exact ML rows and first-order Reed-Muller decoding properties.
#[cfg(test)]
mod common;
use ricemath_finite_fields_codes::reed_muller::{
    rm_decode, rm_encode, rm1_decode_ml, rm1_decode_soft,
};

#[test]
fn codewords_radius_and_signs() {
    for m in 1..=6 {
        let n = 1u32 << m;
        let radius = if m < 2 { 0 } else { (1u32 << (m - 2)) - 1 };
        for message in 0..(1u64 << (m + 1)) {
            let codeword = rm_encode(1, m, message).unwrap();
            for errors in 0..=radius {
                let word = codeword ^ ((1u64 << errors) - 1);
                let got = rm1_decode_ml(m, word).unwrap();
                assert_eq!((got.codeword, got.message, got.errors), (codeword, message, errors));
                assert_eq!(got, rm_decode(1, m, word).unwrap());
                let soft: Vec<i32> = (0..n)
                    .map(|j| if word & (1u64 << j) == 0 { 1 } else { -1 })
                    .collect();
                assert_eq!(rm1_decode_soft(m, &soft).unwrap(), got);
            }
        }
    }
}
