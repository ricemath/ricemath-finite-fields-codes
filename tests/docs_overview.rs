//! Checks of the overview in docs/pages/functions.md and its drawings.

use std::fs;

fn page() -> String {
    fs::read_to_string("docs/pages/functions.md").unwrap()
}

fn section<'a>(text: &'a str, head: &str) -> &'a str {
    let start = text.find(head).unwrap();
    let rest = &text[start + head.len()..];
    &rest[..rest.find("\n## ").unwrap_or(rest.len())]
}

fn part(s: &str, a: &str, b: &str) -> String {
    let x = &s[s.find(a).unwrap() + a.len()..];
    x[..x.find(b).unwrap_or(x.len())].to_string()
}

fn slug(heading: &str) -> String {
    let t = heading.trim_start_matches('#').trim().to_lowercase();
    let kept: String = t
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == ' ' || *c == '-' || *c == '_')
        .collect();
    kept.replace(' ', "-")
}

#[test]
fn plain_introduction() {
    let p = page();
    let s = section(&p, "## In plain words");
    for label in [
        "**What you can do with it**",
        "**Who uses it**",
        "**Main topics**",
    ] {
        assert!(s.contains(label), "{}", label);
    }
    let first = s
        .trim()
        .lines()
        .take_while(|l| !l.starts_with("**"))
        .filter(|l| !l.is_empty())
        .count();
    assert!((1..=2).contains(&first));
}

#[test]
fn useful_overview_lists() {
    let p = page();
    let s = section(&p, "## In plain words");
    let can = part(s, "**What you can do with it**", "**Who uses it**");
    let n = can.lines().filter(|l| l.starts_with("- ")).count();
    assert!((3..=8).contains(&n), "{}", n);
    let slugs: Vec<String> = p.lines().filter(|h| h.starts_with('#')).map(slug).collect();
    for l in can.lines().filter(|l| l.contains("](#")) {
        let start = l.find("](#").unwrap() + 3;
        let anchor = &l[start..start + l[start..].find(')').unwrap()];
        assert!(slugs.iter().any(|x| x == anchor), "anchor {}", anchor);
    }
    let who = part(s, "**Who uses it**", "**Main topics**");
    let n = who.lines().filter(|l| l.starts_with("- ")).count();
    assert!((2..=5).contains(&n), "{}", n);
    let topics = part(s, "**Main topics**", "\nFor example");
    let items: Vec<&str> = topics.lines().filter(|l| l.starts_with("- ")).collect();
    assert!(!items.is_empty());
    for l in items {
        assert_eq!(
            l.matches("](https://en.wikipedia.org/wiki/").count(),
            1,
            "{}",
            l
        );
    }
}

#[test]
fn verified_worked_example() {
    use ricemath_finite_fields_codes::Fp;
    let p = page();
    assert!(p.contains("assert_eq!(field.add(5, 4), 2);"));
    assert_eq!(Fp::new(7).unwrap().add(5, 4), 2);
}

#[test]
fn accessible_terminology() {
    let p = page();
    let words = section(&p, "## Words to know");
    let before = &p[..p.find("## Words to know").unwrap()];
    assert!(before.contains("<abbr title=\""));
    for l in words.lines().filter(|l| l.starts_with("- **")) {
        let linked = l.contains("](https://en.wikipedia.org/wiki/");
        assert!(linked || l.contains("<abbr title=\""), "{}", l);
    }
    // Owner-checked titles: no article, or a redirect to the final title.
    for bad in [
        "Code_word_(communication)",
        "wiki/Erasure_channel",
        "wiki/MacWilliams_identity",
        "wiki/Syndrome_decoding",
        "wiki/Weight_enumerator",
    ] {
        assert!(!p.contains(bad), "{}", bad);
    }
}

#[test]
fn function_group_map() {
    let p = page();
    let w = p.find("## Words to know").unwrap();
    let after = p[w..].find("\n## ").unwrap() + w;
    assert!(p[after..].starts_with("\n## How the parts fit together"));
    let s = section(&p, "## How the parts fit together");
    assert!(s.lines().filter(|l| l.starts_with("- ")).count() >= 5);
    for f in [
        "rs_encode",
        "bch_decode",
        "hamming_encode",
        "weight_distribution",
        "macwilliams",
    ] {
        assert!(s.contains(f), "{}", f);
    }
}

fn svgs() -> Vec<std::path::PathBuf> {
    let mut v: Vec<_> = fs::read_dir("docs/images")
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "svg"))
        .collect();
    v.sort();
    v
}

#[test]
fn safe_linked_drawings() {
    let p = page();
    let v = svgs();
    assert!((1..=4).contains(&v.len()));
    for f in v {
        let t = fs::read_to_string(&f).unwrap();
        assert!(t.len() <= 40 * 1024);
        assert!(t.contains("<title") && t.contains("<desc"));
        let t2 = t.replace("http://www.w3.org/2000/svg", "");
        for bad in [
            "<script",
            "href",
            "@font-face",
            "http://",
            "https://",
            "<image",
        ] {
            assert!(!t2.contains(bad), "{}", bad);
        }
        for w in t2.split_whitespace() {
            let name: String = w.chars().take_while(|c| c.is_ascii_alphabetic()).collect();
            let is_attr = w[name.len()..].starts_with('=');
            assert!(!(is_attr && name.starts_with("on")), "on* attribute {}", w);
        }
        let name = f.file_name().unwrap().to_str().unwrap();
        let link = format!("](../images/{})", name);
        let at = p
            .find(&link)
            .unwrap_or_else(|| panic!("no link to {}", name));
        let open = p[..at].rfind("![").unwrap();
        assert!(at - open > 20, "alt text of {}", name);
    }
}

#[test]
fn readable_accurate_drawings() {
    let p = page();
    for f in svgs() {
        let t = fs::read_to_string(&f).unwrap();
        let mut rest = t.as_str();
        while let Some(i) = rest.find("font-size=\"") {
            let a = &rest[i + 11..];
            let n: f64 = a[..a.find('"').unwrap()].parse().unwrap();
            assert!(n >= 12.0, "font size {}", n);
            rest = a;
        }
    }
    assert!(p.to_lowercase().contains("illustration, not to scale"));
}

#[test]
fn overview_guardrails() {
    let p = page();
    assert!(p.len() > 1000);
    assert!(
        fs::read_to_string("tools/check_pages.py")
            .unwrap()
            .contains("def ")
    );
}
