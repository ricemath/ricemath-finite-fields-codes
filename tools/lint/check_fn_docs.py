"""Check public function rustdoc sections using only the Python standard library.

Run with python3 -I tools/lint/check_fn_docs.py, or --self-test for parser checks.
Restricted visibility (pub(crate), pub(super)) is internal and is not checked.
"""

import pathlib
import re
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parents[2]
LITERALS = re.compile(
    r'//[^\n]*|/\*.*?\*/|r(?P<hashes>\#*)".*?"(?P=hashes)'
    r'|"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\\n])\'',
    re.DOTALL,
)
FUNCTION = re.compile(r"\bpub\s+(?:(?:const|async|unsafe|extern)\s+)*fn\s+(\w+)")
RESULT = re.compile(r"->\s*(?:\w+\s*::\s*)*Result\s*<")
SECTIONS = ("Usage", "Examples", "See also")


def mask_literals(text: str) -> str:
    """Hide comments and literals without changing positions or line numbers."""
    return LITERALS.sub(lambda m: re.sub(r"[^\n]", " ", m.group()), text)


def doc_lines(lines: list[str], line: int) -> list[str]:
    """Read the preceding /// block, allowing intervening attributes and whitespace."""
    docs = []
    brackets = 0
    for raw in reversed(lines[:line]):
        text = raw.strip()
        if brackets or (text.endswith("]") and not text.startswith("///")):
            brackets += mask_literals(text).count("]") - mask_literals(text).count("[")
            continue
        if text.startswith("///") and not text.startswith("////"):
            docs.append(text[3:].strip())
        elif text:
            break
    return list(reversed(docs))


def headings(docs: list[str]) -> set[str]:
    """Return level-one headings outside fenced examples."""
    found = set()
    fence = ""
    for text in docs:
        if text.startswith(("```", "~~~")):
            marker = text[:3]
            if not fence:
                fence = marker
            elif fence == marker:
                fence = ""
        elif not fence and text.startswith("# "):
            found.add(text[2:].strip())
    return found


def check_text(text: str, where: str) -> list[str]:
    """Return file:line diagnostics for public functions missing required sections."""
    code = mask_literals(text)
    lines = text.splitlines()
    faults = []
    for match in FUNCTION.finditer(code):
        line = code.count("\n", 0, match.start())
        # The first body brace or declaration semicolon ends this signature.
        end = re.search(r"[;{]", code[match.end():])
        signature = code[match.end():match.end() + end.start()] if end else code[match.end():]
        required = (*SECTIONS, "Errors") if RESULT.search(signature) else SECTIONS
        have = headings(doc_lines(lines, line))
        missing = [f"# {name}" for name in required if name not in have]
        if missing:
            faults.append(f"{where}:{line + 1}: {match.group(1)}: missing {', '.join(missing)}")
    return faults


def check(root: pathlib.Path) -> list[str]:
    """Check all Rust source files recursively in deterministic order."""
    faults = []
    for path in sorted((root / "src").rglob("*.rs")):
        # Generated forms inherit the documentation of their plain function.
        if path.is_relative_to(root / "src/generated"):
            continue
        faults.extend(check_text(path.read_text(encoding="utf-8"), str(path.relative_to(root))))
    return faults


def self_test() -> None:
    """Given sample functions, assert required headings and diagnostics are enforced."""
    complete = "\n".join(f"/// # {section}" for section in SECTIONS) + "\n"
    for section in SECTIONS:
        docs = complete.replace(f"/// # {section}\n", "")
        assert check_text(docs + "pub fn sample() {}", "src/sample.rs") == [
            f"src/sample.rs:3: sample: missing # {section}",
        ]
    assert check_text("pub fn bare() {}", "src/a.rs") == [
        "src/a.rs:1: bare: missing # Usage, # Examples, # See also",
    ]
    for prefix in ("pub fn", "pub const fn", "pub async fn", "pub unsafe fn"):
        assert not check_text(complete + prefix + " sample() {}", "test.rs")
    for result in ("Result<(), Error>", "core::result::Result<(), Error>"):
        function = f"pub fn sample(\n)\n -> {result} {{}}"
        assert check_text(complete + function, "test.rs") == [
            "test.rs:4: sample: missing # Errors",
        ]
        assert not check_text(complete + "/// # Errors\n" + function, "test.rs")
    assert not check_text(complete + "#[must_use]\npub const fn sample() {}", "test.rs")
    assert not check_text(complete + '#[deprecated(\n note = "old"\n)]\n'
                          'pub fn sample() {}', "test.rs")
    for text in ("// pub fn fake() {}", "/* pub fn fake() {} */",
                 'const S: &str = "pub fn fake() {}";',
                 'const S: &str = r###"pub fn fake() {}"###;',
                 "pub(crate) fn internal() {}", "pub(super) fn internal() {}",
                 "fn private() {}"):
        assert not check_text(text, "test.rs")
    assert check_text(complete + "fn old() {}\npub fn bare() {}", "test.rs")
    assert check_text("/// ```rust\n" + complete + "/// ```\npub fn bare() {}", "test.rs")
    assert not check_text(complete + "pub fn sample() -> u32 { 1 }", "test.rs")
    assert len(check_text("pub fn a() {}\npub fn b() {}", "test.rs")) == 2
    with tempfile.TemporaryDirectory() as folder:
        root = pathlib.Path(folder)
        (root / "src/generated").mkdir(parents=True)
        (root / "src/generated/forms.rs").write_text("pub fn sample_f32() {}")
        handwritten = "pub fn sample_ratio() {}"
        (root / "src/plain.rs").write_text(handwritten)
        assert check(root) == check_text(handwritten, "src/plain.rs")


def main() -> int:
    """Check the crate or run the self-test; return a failing status for missing sections."""
    if sys.argv[1:] == ["--self-test"]:
        self_test()
        print("public function docs: self-test ok")
        return 0
    if sys.argv[1:]:
        print("usage: check_fn_docs.py [--self-test]", file=sys.stderr)
        return 2
    faults = check(ROOT)
    for fault in faults:
        print(fault, file=sys.stderr)
    if faults:
        return 1
    print("public function docs: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
