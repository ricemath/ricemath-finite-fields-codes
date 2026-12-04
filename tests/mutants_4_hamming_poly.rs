//! Boundary regressions for the fourth mutation group.
#[cfg(test)]
mod common;

use ricemath_finite_fields_codes::{
    Error, Fp, extended_hamming_decode, first_primitive, reed_muller::rm_decode,
    rs_decode::rs_decode_erasures,
};

#[test]
fn extended_parity_error_is_removed() -> Result<(), Error> {
    // The zero message gives the zero codeword; only the overall parity bit is set.
    for r in 2..=6 {
        let decoded = extended_hamming_decode(r, 1_u64 << ((1_u32 << r) - 1))?;
        assert_eq!(
            (decoded.codeword, decoded.message, decoded.errors),
            (0, 0, 1)
        );
    }
    Ok(())
}

#[test]
fn search_checks_room_before_group_overflow() -> Result<(), Error> {
    // GF(3) has a group order above u64 at degree 64; room is checked first.
    let field = Fp::new(3)?;
    for room in [63, 64] {
        let mut out = vec![9; room];
        assert_eq!(
            first_primitive(field, 64, &mut out),
            Err(Error::BufferTooSmall {
                name: "out",
                needed: 65
            })
        );
        assert!(out.iter().all(|&v| v == 9));
    }
    Ok(())
}

#[test]
fn majority_tie_is_a_decoding_failure() {
    // A repetition word with exactly half its coordinates set has no majority.
    assert_eq!(rm_decode(0, 2, 0b0011), Err(Error::DecodingFailure));
}

#[test]
fn rs_rejects_words_outside_every_correction_ball() -> Result<(), Error> {
    // In this [4,1,4] code, every nonzero codeword has four nonzero symbols.
    // Two nonzero symbols are distance two from zero and at least two from the rest.
    let field = Fp::new(5)?;
    for a in 1..5 {
        for b in 1..5 {
            let mut out = [9; 6];
            assert_eq!(
                rs_decode_erasures(field, 4, 1, 2, &[a, b, 0, 0], &[], &mut out),
                Err(Error::DecodingFailure)
            );
        }
    }
    Ok(())
}

#[test]
fn rs_missing_locator_root_preserves_output() -> Result<(), Error> {
    // In GF(7), alpha=2 has order three; this word has no codeword at distance one.
    // Its locator root lies outside the three coordinate points.
    let mut out = [9; 5];
    assert_eq!(
        rs_decode_erasures(Fp::new(7)?, 3, 1, 2, &[1, 2, 0], &[], &mut out),
        Err(Error::DecodingFailure)
    );
    assert_eq!(out, [9; 5]);
    Ok(())
}

#[test]
fn rs_dimension_one_generator_fits_exact_room() -> Result<(), Error> {
    // All nonidentity fourth roots of unity give (x^4-1)/(x-1).
    let mut out = [9; 4];
    assert_eq!(
        ricemath_finite_fields_codes::rs_generator(Fp::new(5)?, 4, 1, 2, &mut out),
        Ok(4)
    );
    assert_eq!(out, [1; 4]);
    Ok(())
}

#[test]
fn rs_small_repetition_code_matches_distance_search() -> Result<(), Error> {
    let field = Fp::new(7)?;
    for symbols in 0..343 {
        let word = [symbols % 7, symbols / 7 % 7, symbols / 49];
        for erased in [None, Some(0), Some(1), Some(2)] {
            let erasures: Vec<usize> = erased.into_iter().collect();
            // The [3,1,3] code consists exactly of constant words.
            let expected = (0..7).find(|&symbol| {
                let errors = word
                    .iter()
                    .enumerate()
                    .filter(|(i, value)| !erasures.contains(i) && **value != symbol)
                    .count();
                2 * errors + erasures.len() <= 2
            });
            let mut out = [9; 5];
            let got = rs_decode_erasures(field, 3, 1, 2, &word, &erasures, &mut out);
            if let Some(symbol) = expected {
                let changed = word.iter().filter(|&&value| value != symbol).count();
                assert_eq!(got, Ok(changed));
                assert_eq!(out, [symbol, symbol, symbol, 0, 0]);
            } else {
                assert_eq!(got, Err(Error::DecodingFailure));
            }
        }
    }
    Ok(())
}
