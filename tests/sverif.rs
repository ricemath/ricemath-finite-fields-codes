//! Independent fresh exact points and verification evidence checks.
#[cfg(test)]
mod common;

#[test]
fn fresh_points_exist_and_are_new() {
    // Given generated inputs, when compared to committed fixtures, then none is repeated.
    let text = include_str!("sverif/generated/fresh_points.tsv");
    assert!(text.starts_with("# generator: tools/sverif/fresh_points.py"));
    let existing = common::all_rows();
    let mut count = 0;
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let columns: Vec<_> = line.split('\t').collect();
        assert_eq!(columns.len(), 6);
        assert!(!existing.iter().any(|r| r.function == columns[0]
            && r.args.iter().map(|(k,v)| format!("{k}={v}")).collect::<Vec<_>>().join(";") == columns[2]));
        count += 1;
    }
    assert!(count > 0);
}
