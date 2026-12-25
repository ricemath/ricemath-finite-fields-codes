//! Independent exact fresh-point audit of the public functions.
#[cfg(test)]
mod common;
use common::{Row, out_list, value};
use ricemath_finite_fields_codes::{self as math, Error, ExtField, Factor, Fp};

fn output<T: core::fmt::Display + PartialEq + From<u8>>(out: &[T], n: usize) -> String {
    assert!(out[n..].iter().all(|v| *v == T::from(0)));
    out_list(&out[..n])
}
macro_rules! checks {
    ($r:ident; $($name:literal => $body:expr,)*) => {
        fn evaluate($r: &Row) -> Result<String, Error> {
            match $r.function.as_str() { $($name => $body,)* other => panic!("unmapped {other}") }
        }
    };
}
checks! { r;
    "field::is_prime" => Ok(value(math::field::is_prime(r.u32("n")))),
    "poly::degree" => Ok(math::poly::degree(&r.list("a")).map_or_else(|| value("none"), value)),
    "poly::add" => { let mut out = [99; 135]; let n = math::poly::add(r.field(), &r.list("a"), &r.list("b"), &mut out)?; Ok(output(&out, n)) },
    "poly::sub" => { let mut out = [99; 135]; let n = math::poly::sub(r.field(), &r.list("a"), &r.list("b"), &mut out)?; Ok(output(&out, n)) },
    "poly::mul" => { let mut out = [99; 135]; let n = math::poly::mul(r.field(), &r.list("a"), &r.list("b"), &mut out)?; Ok(output(&out, n)) },
    "poly::rem" => { let mut out = [99; 135]; let n = math::poly::rem(r.field(), &r.list("a"), &r.list("b"), &mut out)?; Ok(output(&out, n)) },
    "poly::gcd" => { let mut out = [99; 135]; let n = math::poly::gcd(r.field(), &r.list("a"), &r.list("b"), &mut out)?; Ok(output(&out, n)) },
    "poly::monic" => { let mut out = [99; 135]; let n = math::poly::monic(r.field(), &r.list("a"), &mut out)?; Ok(output(&out, n)) },
    "poly::derivative" => { let mut out = [99; 135]; let n = math::poly::derivative(r.field(), &r.list("a"), &mut out)?; Ok(output(&out, n)) },
    "poly::scale" => { let mut out = [99; 135]; let n = math::poly::scale(r.field(), &r.list("a"), r.u32("c"), &mut out)?; Ok(output(&out, n)) },
    "poly::eval" => math::poly::eval(r.field(), &r.list("a"), r.u32("x")).map(value),
    "poly::div_rem" => { let (mut q,mut rem) = ([99;135],[99;135]); let (n,m) = math::poly::div_rem(r.field(), &r.list("a"), &r.list("b"), &mut q, &mut rem)?; Ok(format!("q={};r={}", common::list(&q[..n]), common::list(&rem[..m]))) },
    "poly::mul_mod" => { let mut out = [99; 135]; let n = math::poly::mul_mod(r.field(), &r.list("a"), &r.list("b"), &r.list("m"), &mut out)?; Ok(output(&out, n)) },
    "poly::pow_mod" => { let mut out = [99; 135]; let n = math::poly::pow_mod(r.field(), &r.list("a"), r.u64("e"), &r.list("m"), &mut out)?; Ok(output(&out, n)) },
    "irreducible::is_irreducible" => math::irreducible::is_irreducible(r.field(), &r.list("f")).map(value),
    "irreducible::is_primitive" => math::irreducible::is_primitive(r.field(), &r.list("f")).map(value),
    "irreducible::order_of_x" => math::irreducible::order_of_x(r.field(), &r.list("f")).map(value),
    "irreducible::first_irreducible" => { let mut out = [99; 135]; let n = math::irreducible::first_irreducible(r.field(), r.usize("m"), &mut out)?; Ok(output(&out, n)) },
    "irreducible::first_primitive" => { let mut out = [99; 135]; let n = math::irreducible::first_primitive(r.field(), r.usize("m"), &mut out)?; Ok(output(&out, n)) },
    "irreducible::count_irreducible" => math::irreducible::count_irreducible(r.field(), r.usize("m")).map(value),
    "irreducible::count_primitive" => math::irreducible::count_primitive(r.field(), r.usize("m")).map(value),
    "sqfree::squarefree_factorization" => { let mut out = vec![Factor::EMPTY; 65]; let n = math::sqfree::squarefree_factorization(r.field(), &r.list("f"), &mut out)?; Ok(common::factors(&out,n)) },
    "sqfree::distinct_degree_factorization" => { let mut out = vec![Factor::EMPTY; 65]; let n = math::sqfree::distinct_degree_factorization(r.field(), &r.list("f"), &mut out)?; Ok(common::factors(&out,n)) },
    "factor::equal_degree_factorization" => { let mut out = vec![Factor::EMPTY; 65]; let n = math::factor::equal_degree_factorization(r.field(), &r.list("f"), r.usize("d"), &mut out)?; Ok(common::factors(&out,n)) },
    "factor::factor" => { let mut out = vec![Factor::EMPTY; 65]; let n = math::factor::factor(r.field(), &r.list("f"), &mut out)?; Ok(common::factors(&out,n)) },
    "hamming::hamming_encode" => math::hamming::hamming_encode(r.u32("r"), r.u64("message")).map(value),
    "hamming::hamming_syndrome" => math::hamming::hamming_syndrome(r.u32("r"), r.u64("word")).map(value),
    "hamming::hamming_decode" => math::hamming::hamming_decode(r.u32("r"), r.u64("word")).map(|d| common::decoded(&d)),
    "hamming::extended_hamming_encode" => math::hamming::extended_hamming_encode(r.u32("r"), r.u64("message")).map(value),
    "hamming::extended_hamming_decode" => math::hamming::extended_hamming_decode(r.u32("r"), r.u64("word")).map(|d| common::decoded(&d)),
    "reed_muller::rm_dimension" => math::reed_muller::rm_dimension(r.u32("r"), r.u32("m")).map(value),
    "reed_muller::rm_generator" => { let mut out = [99; 135]; let n = math::reed_muller::rm_generator(r.u32("r"), r.u32("m"), &mut out)?; Ok(format!("rows={}",common::list(&out[..n]))) },
    "reed_muller::rm_encode" => math::reed_muller::rm_encode(r.u32("r"), r.u32("m"), r.u64("message")).map(value),
    "reed_muller::rm_decode" => math::reed_muller::rm_decode(r.u32("r"), r.u32("m"), r.u64("word")).map(|d| common::decoded(&d)),
    "reed_muller::rm1_decode_ml" => math::reed_muller::rm1_decode_ml(r.u32("m"), r.u64("word")).map(|d| common::decoded(&d)),
    "weights::weight_distribution" => { let mut out = [99; 135]; math::weights::weight_distribution(r.field(), r.usize("n"), r.usize("k"), &r.list("generator"), &mut out)?; Ok(output(&out, r.usize("n")+1)) },
    "weights::krawtchouk" => math::weights::krawtchouk(r.u32("q"), r.u32("n"), r.u32("j"), r.u32("x")).map(value),
    "weights::macwilliams" => { let mut out = [99; 135]; math::weights::macwilliams(r.u32("q"), r.usize("n"), r.u32("k"), &r.list64("a"), &mut out)?; Ok(output(&out, r.usize("n")+1)) },
    "bounds::sphere_volume" => math::bounds::sphere_volume(r.u32("q"), r.u32("n"), r.u32("r")).map(value),
    "bounds::singleton_bound" => math::bounds::singleton_bound(r.u32("q"), r.u32("n"), r.u32("d")).map(value),
    "bounds::hamming_bound" => math::bounds::hamming_bound(r.u32("q"), r.u32("n"), r.u32("d")).map(value),
    "bounds::gilbert_varshamov_bound" => math::bounds::gilbert_varshamov_bound(r.u32("q"), r.u32("n"), r.u32("d")).map(value),
    "bounds::plotkin_bound" => math::bounds::plotkin_bound(r.u32("n"), r.u32("d")).map(value),
    "bounds::griesmer_length" => math::bounds::griesmer_length(r.u32("q"), r.u32("k"), r.u64("d")).map(value),
    "reed_solomon::rs_generator" => { let mut out = [99; 135]; let n = math::reed_solomon::rs_generator(r.field(), r.usize("n"), r.usize("k"), r.u32("alpha"), &mut out)?; Ok(output(&out, n)) },
    "reed_solomon::rs_encode" => { let mut out = [99; 135]; math::reed_solomon::rs_encode(r.field(), r.usize("n"), r.usize("k"), r.u32("alpha"), &r.list("message"), &mut out)?; Ok(output(&out, r.usize("n"))) },
    "reed_solomon::rs_syndromes" => { let mut out = [99; 135]; math::reed_solomon::rs_syndromes(r.field(), r.usize("n"), r.usize("k"), r.u32("alpha"), &r.list("word"), &mut out)?; Ok(output(&out, r.usize("n")-r.usize("k"))) },
    "rs_decode::rs_decode" => { let mut out = [99; 135]; let errors = math::rs_decode::rs_decode(r.field(), r.usize("n"), r.usize("k"), r.u32("alpha"), &r.list("word"), &mut out)?; Ok(format!("{};errors={errors}", output(&out, r.usize("n")))) },
    "bch::bch_generator" => math::bch::bch_generator(r.u32("m"), r.u32("prim"), r.u32("t")).map(value),
    "bch::bch_dimension" => math::bch::bch_dimension(r.u32("m"), r.u32("prim"), r.u32("t")).map(value),
    "bch::bch_encode" => math::bch::bch_encode(r.u32("m"), r.u32("prim"), r.u32("t"), r.u64("message")).map(value),
    "bch::bch_syndromes" => { let mut out = [99; 135]; math::bch::bch_syndromes(r.u32("m"), r.u32("prim"), r.u32("t"), r.u64("word"), &mut out)?; Ok(output(&out, 2*r.usize("t"))) },
    "bch::qr_generators" => math::bch::qr_generators(r.u32("n")).map(|(a,b)| format!("g1={a};g2={b}")),
    "bch::cyclic_encode" => math::bch::cyclic_encode(r.u32("n"), r.u64("g"), r.u64("message")).map(value),
    "bch_decode::bch_decode" => math::bch_decode::bch_decode(r.u32("m"), r.u32("prim"), r.u32("t"), r.u64("word")).map(|d| common::decoded(&d)),
    "field::add" => Ok(value(r.field().add(r.u32("a"),r.u32("b")))),
    "field::sub" => Ok(value(r.field().sub(r.u32("a"),r.u32("b")))),
    "field::mul" => Ok(value(r.field().mul(r.u32("a"),r.u32("b")))),
    "field::div" => r.field().div(r.u32("a"),r.u32("b")).map(value),
    "field::neg" => Ok(value(r.field().neg(r.u32("a")))),
    "field::pow" => Ok(value(r.field().pow(r.u32("a"),r.u64("e")))),
    "field::inv" => r.field().inv(r.u32("a")).map(value),
    "field::order" => r.field().order(r.u32("a")).map(value),
    "field::primitive_root" => Ok(value(r.field().primitive_root())),
    "field::new" => Fp::new(r.u32("p")).map(|f| format!("p={}",f.modulus())),
    "field::modulus" => Ok(value(r.field().modulus())),
    "field::reduce" => Ok(value(r.field().reduce(r.u64("a")))),
    "ext::degree" => { let f = ExtField::new(r.field(), &r.list("modulus"))?; Ok(value(f.degree())) },
    "reed_muller::rm1_decode_soft" => { let soft: Vec<i32> = r.arg("soft").trim_matches(['[', ']']).split(',').map(|s| s.parse().unwrap()).collect(); math::reed_muller::rm1_decode_soft(r.u32("m"), &soft).map(|d| common::decoded(&d)) },
    "rs_decode::rs_decode_erasures" => { let mut out = vec![0; r.usize("room")]; let erasures: Vec<usize> = r.list("erasures").into_iter().map(|e| e as usize).collect(); let errors = math::rs_decode::rs_decode_erasures(r.field(), r.usize("n"), r.usize("k"), r.u32("alpha"), &r.list("word"), &erasures, &mut out)?; Ok(format!("{};errors={errors}", output(&out, r.usize("n")))) },
    "ext::new" => { let f = ExtField::new(r.field(), &r.list("modulus"))?; Ok(format!("m={}",f.degree())) },
    "ext::add" => { let f = ExtField::new(r.field(), &r.list("modulus"))?; let mut out = [99; 70]; f.add(&r.list("a"), &r.list("b"), &mut out)?; let n = f.degree(); Ok(output(&out,n)) },
    "ext::sub" => { let f = ExtField::new(r.field(), &r.list("modulus"))?; let mut out = [99; 70]; f.sub(&r.list("a"), &r.list("b"), &mut out)?; let n = f.degree(); Ok(output(&out,n)) },
    "ext::mul" => { let f = ExtField::new(r.field(), &r.list("modulus"))?; let mut out = [99; 70]; f.mul(&r.list("a"), &r.list("b"), &mut out)?; let n = f.degree(); Ok(output(&out,n)) },
    "ext::inv" => { let f = ExtField::new(r.field(), &r.list("modulus"))?; let mut out = [99; 70]; f.inv(&r.list("a"), &mut out)?; let n = f.degree(); Ok(output(&out,n)) },
    "ext::pow" => { let f = ExtField::new(r.field(), &r.list("modulus"))?; let mut out = [99; 70]; f.pow(&r.list("a"), r.u64("e"), &mut out)?; let n = f.degree(); Ok(output(&out,n)) },
    "ext::frobenius" => { let f = ExtField::new(r.field(), &r.list("modulus"))?; let mut out = [99; 70]; f.frobenius(&r.list("a"), &mut out)?; let n = f.degree(); Ok(output(&out,n)) },
    "ext::trace" => { let f = ExtField::new(r.field(), &r.list("modulus"))?; f.trace(&r.list("a")).map(value) },
    "ext::norm" => { let f = ExtField::new(r.field(), &r.list("modulus"))?; f.norm(&r.list("a")).map(value) },
    "ext::order" => { let f = ExtField::new(r.field(), &r.list("modulus"))?; f.order(&r.list("a")).map(value) },
    "ext::min_poly" => { let f = ExtField::new(r.field(), &r.list("modulus"))?; let mut out = [99; 70]; let n = f.min_poly(&r.list("a"), &mut out)?; Ok(output(&out,n)) },
}
fn fresh_rows() -> Vec<Row> {
    include_str!("sverif/generated/fresh_points.tsv")
        .lines()
        .filter(|s| !s.starts_with('#'))
        .skip(1)
        .map(|s| {
            let c: Vec<_> = s.split('\t').collect();
            assert_eq!(c.len(), 6);
            Row {
                function: c[0].into(),
                case: c[1].into(),
                args: c[2]
                    .split(';')
                    .map(|s| {
                        let (k, v) = s.split_once('=').unwrap();
                        (k.into(), v.into())
                    })
                    .collect(),
                error: c[3].into(),
                out: c[4].into(),
                routes: c[5].into(),
            }
        })
        .collect()
}
#[test]
fn fresh_points_match_exactly() {
    // Given independent oracle points, when each API runs, then exact text agrees.
    let rows = fresh_rows();
    assert!(!rows.is_empty());
    let mut failures = Vec::new();
    for r in rows {
        let actual = evaluate(&r).unwrap_or_else(|e| common::error_text(&e));
        if actual != r.out {
            failures.push(format!(
                "{} {:?}: {actual} != {}",
                r.function, r.args, r.out
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
/// Public functions of spec/*.yaml as `module::function`.
fn spec_inventory() -> Vec<String> {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/spec");
    let mut names = Vec::new();
    for entry in std::fs::read_dir(dir).unwrap_or_else(|e| panic!("{dir}: {e}")) {
        let text = std::fs::read_to_string(entry.unwrap().path()).unwrap();
        let module = text
            .lines()
            .find_map(|l| l.strip_prefix("name: "))
            .unwrap()
            .trim();
        let list = text
            .lines()
            .find_map(|l| l.strip_prefix("functions: "))
            .unwrap();
        // A spec whose `no_rows` is its whole `functions` list has no values.tsv rows (ntt, rs_gf2m:
        // checked by their own fixtures in tests/data); the fresh-point replay does not cover it.
        let no_rows = text.lines().find_map(|l| l.strip_prefix("no_rows: "));
        if no_rows == Some(list) {
            continue;
        }
        for f in list.trim().trim_matches(['[', ']']).split(',') {
            names.push(format!("{module}::{}", f.trim()));
        }
    }
    names.sort();
    names
}
#[test]
fn every_spec_function_has_three_to_six_fresh_points() {
    // Given the public spec inventory, when fresh points are counted, then each function has
    // 3 to 6 oracle-computed points (no function is exempt: every source is available).
    // Unavailable-source reasons, also listed in docs/sverif/report.md.
    let exempt = [(
        "bch::qr_generators",
        "every length the oracle accepts (gen_qr_codes.qr) is already a committed fixture input",
    )];
    let inventory = spec_inventory();
    assert_eq!(inventory.len(), 81);
    let rows = fresh_rows();
    // tests/data/qr_codes.tsv holds the committed two-route rows of the exempt function.
    let committed_rows = include_str!("data/qr_codes.tsv");
    for (f, reason) in exempt {
        assert!(
            rows.iter().all(|r| r.function != f),
            "{f} is exempt: {reason}"
        );
        let committed = committed_rows
            .lines()
            .filter(|l| l.starts_with(f) && l.split('\t').nth(3) == Some("-"))
            .count();
        assert!(
            committed >= 3,
            "{f}: {committed} committed value rows; {reason}"
        );
    }
    let bad: Vec<_> = inventory
        .iter()
        .filter(|f| exempt.iter().all(|(e, _)| e != f))
        .filter_map(|f| {
            let n = rows.iter().filter(|r| &r.function == f).count();
            (!(3..=6).contains(&n)).then(|| format!("{f}: {n}"))
        })
        .collect();
    assert!(bad.is_empty(), "fresh point count out of 3..=6: {bad:?}");
    assert!(
        rows.iter()
            .all(|r| inventory.contains(&r.function) && r.error == "-")
    );
}
#[test]
fn fresh_points_are_not_committed_inputs() {
    // Given fresh inputs, when compared with fixtures, then no input tuple repeats.
    let old = common::all_rows();
    for r in fresh_rows() {
        assert!(
            !old.iter()
                .any(|o| o.function == r.function && o.args == r.args),
            "{} {} {:?} is a fixture input",
            r.function,
            r.case,
            r.args
        );
    }
}
#[test]
fn dense_fixture_passes_skip_fresh_point_inputs() {
    // Regression: `gen_fixtures.py --density 10` wrote a row on the input of the fresh point
    // poly::monic fresh-1-1 (and 53 more), so the test above failed on the denser fixtures.
    // Given that fresh point, when the fixtures are read, then no fixture row has its input,
    // and the generator drops a dense-pass row on any input of fresh_points.tsv.
    let fresh = fresh_rows();
    let hit = fresh
        .iter()
        .find(|r| r.function == "poly::monic" && r.case == "fresh-1-1")
        .expect("fresh point poly::monic fresh-1-1");
    assert!(
        !common::all_rows()
            .iter()
            .any(|o| o.function == hit.function && o.args == hit.args)
    );
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tools/oracle/gen_fixtures.py");
    let source = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    assert!(source.contains("\"generated\" / \"fresh_points.tsv\""));
    assert!(source.contains("tuple(r[:3:2]) not in fresh"));
}
#[test]
fn bounds_order_has_a_real_counterexample() {
    // Given q=2, n=4, d=4, when bounds run, then Hamming exceeds Singleton.
    // Both still match their independent exact definitions (the packing radius is 1).
    let (q, n, d) = (2, 4, 4);
    let ham = math::hamming_bound(q, n, d).unwrap();
    let singleton = math::singleton_bound(q, n, d).unwrap();
    assert!(ham > singleton);
    let radius_one_volume = 1 + u128::from(n) * u128::from(q - 1);
    assert_eq!(ham, u128::from(q).pow(n) / radius_one_volume);
    assert_eq!(singleton, u128::from(q).pow(n - d + 1));
}
#[test]
fn f2_bounds_grid_has_no_guard() {
    // Given tests/bounds.rs, when the small-grid check is read, then no conditional skips a
    // failed ordering comparison (the guard asserted only what it had already tested).
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/bounds.rs");
    let source = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    assert!(!source.contains("if gv <= ham && ham <= sing"), "{path}");
}
#[test]
fn f3_plan_scope_prose_matches_tree() {
    // Given src/rs_decode.rs has erasure decoding, when PLAN.md is read, then it does not say
    // that release 0.1 has no erasures.
    let root = env!("CARGO_MANIFEST_DIR");
    let src = std::fs::read_to_string(format!("{root}/src/rs_decode.rs")).unwrap();
    let plan = std::fs::read_to_string(format!("{root}/PLAN.md")).unwrap();
    assert!(src.contains("fn rs_decode_erasures"));
    assert!(!plan.contains("no list decoding, no erasures"), "PLAN.md");
}
/// Spec functions that no binding exposes. Each is a method of `Fp` or `ExtField`; the bindings take
/// the prime `p` as a plain parameter and call `Fp::new` inside, so no field or ext method has its own
/// export. docs/sverif/report.md must name each of them.
const NOT_EXPOSED: [&str; 24] = [
    "ext::add",
    "ext::degree",
    "ext::frobenius",
    "ext::inv",
    "ext::min_poly",
    "ext::mul",
    "ext::new",
    "ext::norm",
    "ext::order",
    "ext::pow",
    "ext::sub",
    "ext::trace",
    "field::add",
    "field::div",
    "field::inv",
    "field::modulus",
    "field::mul",
    "field::neg",
    "field::new",
    "field::order",
    "field::pow",
    "field::primitive_root",
    "field::reduce",
    "field::sub",
];
fn repo_text(path: &str) -> String {
    let full = format!("{}/{path}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&full).unwrap_or_else(|e| panic!("{full}: {e}"))
}
/// Snake-case export names of a binding, read from the binding's own call table.
fn binding_exports(binding: &str) -> std::collections::BTreeSet<String> {
    match binding {
        "capi" => repo_text("capi/src/lib.rs")
            .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .filter_map(|w| w.strip_prefix("rm_finitefieldscodes_"))
            .map(str::to_owned)
            .collect(),
        // Second column of the TABLE rows: `["camelName", "snake_name", layout, kind]`.
        "wasm" => repo_text("wasm/js/finite-fields-codes.js")
            .lines()
            .filter_map(|l| l.trim().strip_prefix("[\""))
            .filter_map(|l| l.split('"').nth(2).map(str::to_owned))
            .collect(),
        // `name:layout` entries of the CALLS string of the Python package.
        "python" => {
            let text = repo_text("python/pyrmathfinitefieldscodes/_types.py");
            let start = text.find("CALLS = \"\"\"").unwrap() + "CALLS = \"\"\"".len();
            let body = text.get(start..).unwrap();
            let body = body.get(..body.find("\"\"\"").unwrap()).unwrap();
            body.split([';', '\n'])
                .filter_map(|e| e.split(':').next())
                .map(|n| n.trim().to_owned())
                .filter(|n| !n.is_empty())
                .collect()
        }
        other => panic!("unknown binding {other}"),
    }
}
/// Name a binding uses for a spec function: `poly::add` is `poly_add`, `field::is_prime` is
/// `is_prime`, and the functions of the code modules keep their own names.
fn binding_name(spec: &str) -> String {
    let (module, function) = spec.split_once("::").unwrap();
    match module {
        "poly" => format!("poly_{function}"),
        _ => function.to_owned(),
    }
}
#[test]
fn per_binding_inventory_covers_every_spec_function() {
    // Given the 81 spec functions, when each binding's call table is read, then each function is
    // exposed and named by the binding's replay test, or it is in NOT_EXPOSED; never both.
    let inventory = spec_inventory();
    assert_eq!(inventory.len(), 81);
    let replays = [
        ("capi", "capi/tests/replay.rs"),
        ("wasm", "wasm/tests/replay.mjs"),
        ("python", "python/tests/test_replay.py"),
    ];
    let mut failures = Vec::new();
    for (binding, replay) in replays {
        let exports = binding_exports(binding);
        let replay_text = repo_text(replay);
        let mut exposed = 0;
        for spec in &inventory {
            let (module, function) = spec.split_once("::").unwrap();
            let name = binding_name(spec);
            let named = NOT_EXPOSED.contains(&spec.as_str());
            // A prefixed form (`field_pow`, `ext_min_poly`) also counts as exposed.
            let prefixed = format!("{module}_{function}");
            let found = exports.contains(&name) || exports.contains(&prefixed);
            match (found, named) {
                (true, true) => failures.push(format!(
                    "{binding}: {spec} is exposed but named as not exposed"
                )),
                (false, false) => {
                    failures.push(format!("{binding}: {spec} is neither exposed nor named"));
                }
                (true, false) => {
                    exposed += 1;
                    // The wasm replay compares every numbered slot; capi and python name each call.
                    if binding != "wasm" && !replay_text.contains(&name) {
                        failures.push(format!(
                            "{binding}: {spec} is exposed but {replay} does not replay it"
                        ));
                    }
                }
                (false, true) => {}
            }
        }
        if exposed + NOT_EXPOSED.len() != inventory.len() {
            failures.push(format!(
                "{binding}: {exposed} exposed + {} named != 81",
                NOT_EXPOSED.len()
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
#[test]
fn wasm_replay_covers_every_numbered_function() {
<<<<<<< HEAD
    // Given the 60 shared functions and the 13 rs2m functions (73 exposed), when the wasm replay runs, then it reads the shared rows for
    // every function number of the call table (0 to 56).
=======
    // Given the 68 exposed functions, when the wasm replay runs, then it reads the shared rows for
    // every function number of the call table (0 to 67).
>>>>>>> 6944e0cfbf3f55d526c280a274bbadd7fc2bc1b9
    let source = repo_text("wasm/src/lib.rs");
    let numbers = (0..68)
        .filter(|n| source.contains(&format!("        {n}: \"")))
        .count();
<<<<<<< HEAD
    assert_eq!(numbers, 60);
    assert_eq!(binding_exports("wasm").len(), 73);
=======
    assert_eq!(numbers, 68);
    assert_eq!(binding_exports("wasm").len(), 68);
>>>>>>> 6944e0cfbf3f55d526c280a274bbadd7fc2bc1b9
}
#[test]
fn report_names_each_function_that_is_not_exposed() {
    // Given docs/sverif/report.md, when it is read, then its per-binding inventory is not SKIPPED and
    // it names each spec function that no binding exposes.
    let report = repo_text("docs/sverif/report.md");
    assert!(
        !report.contains("Per-binding inventory against the 81 spec functions: partly checked")
    );
    assert!(!report.contains("- Per-binding inventory against the 81 spec functions. The C"));
    for spec in NOT_EXPOSED {
        assert!(
            report.contains(&format!("`{spec}`")),
            "report does not name `{spec}`"
        );
    }
    assert!(report.contains("tests/sverif.rs::per_binding_inventory_covers_every_spec_function"));
}
