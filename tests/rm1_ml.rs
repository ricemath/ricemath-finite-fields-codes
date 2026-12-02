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
                assert_eq!(
                    (got.codeword, got.message, got.errors),
                    (codeword, message, errors)
                );
                assert_eq!(got, rm_decode(1, m, word).unwrap());
                let soft: Vec<i32> = (0..n)
                    .map(|j| if word & (1u64 << j) == 0 { 1 } else { -1 })
                    .collect();
                assert_eq!(rm1_decode_soft(m, &soft).unwrap(), got);
            }
        }
    }
}

#[test]
fn replay_generated_ml_rows() {
    let mut lines = include_str!("data/rm1_ml.tsv")
        .lines()
        .filter(|s| !s.starts_with('#'));
    assert_eq!(lines.next().unwrap(), common::COLUMNS.join("\t"));
    let mut counts = [0; 2];
    for line in lines {
        let cols: Vec<_> = line.split('\t').collect();
        assert_eq!(cols.len(), 6);
        let args: Vec<_> = cols[2]
            .split(';')
            .map(|s| s.split_once('=').unwrap())
            .collect();
        let m = args[0].1.parse().unwrap();
        let result = if cols[0] == "reed_muller::rm1_decode_ml" {
            rm1_decode_ml(m, args[1].1.parse().unwrap())
        } else {
            assert_eq!(cols[0], "reed_muller::rm1_decode_soft");
            let inner = args[1]
                .1
                .strip_prefix('[')
                .unwrap()
                .strip_suffix(']')
                .unwrap();
            let soft: Vec<i32> = inner
                .split(',')
                .filter(|s| !s.is_empty())
                .map(|s| s.parse().unwrap())
                .collect();
            rm1_decode_soft(m, &soft)
        };
        let got = match result {
            Ok(d) => {
                counts[0] += 1;
                assert_eq!(rm_encode(1, m, d.message).unwrap(), d.codeword);
                assert_eq!(cols[5], "O,S");
                if cols[0].ends_with("rm1_decode_ml") {
                    let word: u64 = args[1].1.parse().unwrap();
                    let signs: Vec<_> = (0..(1u32 << m))
                        .map(|j| if word & (1u64 << j) == 0 { 1 } else { -1 })
                        .collect();
                    assert_eq!(rm1_decode_soft(m, &signs).unwrap(), d);
                }
                ("-".into(), common::decoded(&d))
            }
            Err(e) => {
                counts[1] += 1;
                (common::error_text(&e), "-".into())
            }
        };
        assert_eq!(
            got,
            (cols[3].into(), cols[4].into()),
            "{} {}",
            cols[0],
            cols[1]
        );
    }
    assert_eq!(counts, [36, 11]);
}
