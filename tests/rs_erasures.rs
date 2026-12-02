//! Errors-and-erasures replay and exhaustive small-code properties.
#[cfg(test)]
mod common;

use ricemath_finite_fields_codes::{
    Fp,
    rs_decode::{rs_decode, rs_decode_erasures},
    rs_encode,
};

#[test]
fn every_small_pattern() -> Result<(), Box<dyn core::error::Error>> {
    let field = Fp::new(7)?;
    let mut code = [0; 3];
    rs_encode(field, 3, 1, 2, &[4], &mut code)?;
    for mask in 0_u32..8 {
        let erasures: Vec<usize> = (0..3).filter(|i| mask & (1 << i) != 0).collect();
        if erasures.len() > 2 {
            continue;
        }
        for a in 0..7 {
            for b in 0..7 {
                for c in 0..7 {
                    let word = [a, b, c];
                    let errors = word
                        .iter()
                        .zip(code)
                        .enumerate()
                        .filter(|(i, (x, y))| !erasures.contains(i) && **x != *y)
                        .count();
                    let mut out = [9; 5];
                    if 2 * errors + erasures.len() <= 2 {
                        let changed =
                            rs_decode_erasures(field, 3, 1, 2, &word, &erasures, &mut out)?;
                        assert_eq!(&out[..3], &code);
                        assert_eq!(&out[3..], &[0; 2]);
                        assert_eq!(
                            changed,
                            word.iter().zip(code).filter(|(x, y)| **x != *y).count()
                        );
                    }
                    if erasures.is_empty() {
                        let mut plain = [9; 5];
                        assert_eq!(
                            rs_decode_erasures(field, 3, 1, 2, &word, &[], &mut out),
                            rs_decode(field, 3, 1, 2, &word, &mut plain)
                        );
                        assert_eq!(out, plain);
                    }
                }
            }
        }
    }
    Ok(())
}

#[test]
fn generated_rows() -> Result<(), Box<dyn core::error::Error>> {
    let mut counts = (0, 0);
    let mut lines = include_str!("data/rs_erasures.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'));
    assert_eq!(lines.next(), Some(common::COLUMNS.join("\t").as_str()));
    for line in lines {
        let columns: Vec<_> = line.split('\t').collect();
        assert_eq!(columns.len(), 6);
        let args: Vec<_> = columns[2]
            .split(';')
            .map(|a| a.split_once('=').ok_or("argument"))
            .collect::<Result<_, _>>()?;
        let row = common::Row {
            function: columns[0].into(),
            case: columns[1].into(),
            args: args
                .into_iter()
                .map(|(k, v)| (k.into(), v.into()))
                .collect(),
            error: columns[3].into(),
            out: columns[4].into(),
            routes: columns[5].into(),
        };
        let mut out = vec![9; row.usize("room")];
        let erasures: Vec<_> = row
            .list("erasures")
            .into_iter()
            .map(usize::try_from)
            .collect::<Result<_, _>>()?;
        let got = rs_decode_erasures(
            row.field(),
            row.usize("n"),
            row.usize("k"),
            row.u32("alpha"),
            &row.list("word"),
            &erasures,
            &mut out,
        );
        let actual = match got {
            Ok(errors) => {
                counts.0 += 1;
                assert!(row.routes.split(',').count() >= 2);
                assert!(out[row.usize("n")..].iter().all(|&x| x == 0));
                (
                    "-".into(),
                    format!(
                        "{};errors={errors}",
                        common::out_list(&out[..row.usize("n")])
                    ),
                )
            }
            Err(e) => {
                counts.1 += 1;
                (common::error_text(&e), "-".into())
            }
        };
        assert_eq!(actual, (row.error, row.out), "{}", row.case);
    }
    assert!(counts.0 >= 40 && counts.1 >= 10, "{counts:?}");
    Ok(())
}
