//! Given the public Rust API, readers can understand each call and find related reading.

#[cfg(test)]
mod common;
mod tool_present;
use tool_present::tool_present;

use std::{fs, path::Path};

fn public_docs() -> Vec<(String, String)> {
    let mut result = Vec::new();
    for entry in fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("src")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|extension| extension != "rs") {
            continue;
        }
        let source = fs::read_to_string(&path).unwrap();
        let mut docs = String::new();
        for line in source.lines().map(str::trim) {
            if let Some(text) = line.strip_prefix("///") {
                docs.push_str(text.trim_start());
                docs.push('\n');
            } else if line.starts_with("pub fn ") || line.starts_with("pub const fn ") {
                result.push((format!("{}: {line}", path.display()), docs.clone()));
                docs.clear();
            } else if !line.is_empty() && !line.starts_with("#[") {
                docs.clear();
            }
        }
    }
    result
}

#[test]
fn plain_public_function_summaries() {
    let functions = public_docs();
    assert!(functions.len() >= 69);
    for (name, docs) in functions {
        let opening = docs
            .split("\n\n")
            .next()
            .unwrap()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        assert!(
            opening.split_whitespace().count() >= 15,
            "{name}: {opening}"
        );
        assert!(opening.contains("Use "), "{name}: missing usage context");
        assert!(
            !opening.contains("https://"),
            "{name}: reading before summary"
        );
    }
}

#[test]
fn related_calls_and_methods() {
    for (name, docs) in public_docs() {
        let related = docs
            .split_once("# See also\n")
            .or_else(|| docs.split_once("# How it fits\n"))
            .unwrap_or_else(|| panic!("{name}: missing related calls"))
            .1
            .split("\n# ")
            .next()
            .unwrap();
        assert!(related.contains("[`"), "{name}: missing intra-doc link");
        assert!(
            related.contains("](https://en.wikipedia.org/wiki/"),
            "{name}: missing method reading link"
        );
        assert!(related.contains("Reading aid:"), "{name}");
    }
}

#[test]
#[ignore = "requires live Wikipedia access; the project gate runs offline"]
fn verify_wikipedia_reading_links() {
    if !tool_present("python3", "--version") {
        return;
    }
    // A live check is separate because the offline gate must never reach the network.
    let script = r"
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import re
from urllib.request import Request, urlopen

urls = set()
for path in [*Path('src').glob('*.rs'), Path('docs/pages/functions.md')]:
    for url in re.findall(r'https://en\.wikipedia\.org/wiki/[^\s<>]+', path.read_text()):
        url = url.rstrip('.,;')
        while url.count(')') > url.count('('):
            url = url[:-1]
        urls.add(url)

def check(url):
    try:
        request = Request(url, headers={'User-Agent': 'FiniteFieldsCodes-DocumentationCheck/1.0'})
        with urlopen(request, timeout=4) as response:
            assert response.status == 200, response.status
            assert response.url.startswith('https://en.wikipedia.org/wiki/'), response.url
            text = response.read(524288).decode('utf-8')
            title = re.search(r'<title>(.*?)</title>', text, re.S)
            assert title is not None, 'missing article title'
            assert 'Wikipedia does not have an article' not in text, 'missing article'
            return f'PASS {url} -> {response.url}: {title[1]}'
    except Exception as error:
        return f'FAIL {url}: {error}'

with ThreadPoolExecutor(max_workers=16) as pool:
    results = list(pool.map(check, sorted(urls)))
print('\n'.join(results))
assert results and all(row.startswith('PASS ') for row in results)
";
    let output = std::process::Command::new("python3")
        .args(["-I", "-c", script])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    let report = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success(), "{report}");
    println!("{report}");
}
