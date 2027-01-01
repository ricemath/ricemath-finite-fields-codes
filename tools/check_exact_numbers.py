# Exact fractions use integers; cited names sources; exact-ok explains limits or constant tables.
"""Check Rust decimal tokens without rounding their values to binary floats."""

from __future__ import annotations

import argparse
import re
from collections import defaultdict
from fractions import Fraction
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Iterator

_NUMBER = re.compile(
    r"(?:0[xX][0-9a-fA-F_]+|0[oO][0-7_]+|0[bB][01_]+)(?:[iu](?:8|16|32|64|128|size))?"
    r"|[0-9][0-9_]*(?:\.(?!\.|[^\W\d])[0-9_]*)?"
    r"(?:[eE][+-]?[0-9][0-9_]*)?(?:_?(?:f(?:32|64)|[iu](?:8|16|32|64|128|size)))?"
)
_TOKEN = re.compile(
    r"(?P<block>/\*)|(?P<comment>//[^\n]*)"
    r'|(?P<raw>(?:br|cr|r)(?P<hashes>\#*)")'
    r"""|(?P<string>(?:b|c)?"(?:\\[\s\S]|[^"\\])*")"""
    r"|(?P<char>b?'(?:\\(?:u\{[0-9a-fA-F_]+\}|x[0-9a-fA-F]{2}|[^\n])|[^'\\\n])')"
    r"|(?P<lifetime>'[^\W\d]\w*)"
    r"|(?P<cfg>\#\[cfg\(test\)\])"
    r"|(?P<number>[0-9])|(?P<identifier>[^\W\d]\w*)"
    r"|(?P<range>\.\.=?)|(?P<space>\s+)|(?P<other>[\s\S])"
)
_MARK = re.compile(r"^(cited|exact-ok)(-begin|-end)?(?::(.*))?$")
_SUFFIX = re.compile(r"_?(?:f(?:32|64)|[iu](?:8|16|32|64|128|size))$")


def block_end(text: str, start: int) -> int:
    """Skip a Rust block comment, counting nested comment delimiters."""
    depth = 1
    position = start + 2
    while position < len(text) and depth:
        if text.startswith("/*", position):
            depth += 1
            position += 2
        elif text.startswith("*/", position):
            depth -= 1
            position += 2
        else:
            position += 1
    return position


def raw_end(text: str, start: int, hashes: str) -> int:
    """Find the closing delimiter of a raw Rust string."""
    end = text.find('"' + hashes, start)
    return len(text) if end < 0 else end + 1 + len(hashes)


def number_at(text: str, position: int, *, tuple_index: bool) -> str:
    """Read a numeric token, restricting tuple fields to integer digits."""
    match = (
        re.match(r"[0-9][0-9_]*", text[position:]) if tuple_index else _NUMBER.match(text, position)
    )
    assert match is not None, "number scanner made no progress"
    return match.group()


def tokens(text: str) -> Iterator[tuple[int, str, str]]:
    """Yield decimal candidates and real line comments before the test section."""
    position, line, previous = 0, 1, ""
    lines = text.splitlines()
    while position < len(text):
        match = _TOKEN.match(text, position)
        assert match is not None, "token scanner made no progress"
        kind = match.lastgroup
        end = match.end()
        if kind == "block":
            end = block_end(text, position)
        elif kind == "raw":
            end = raw_end(text, end, match.group("hashes"))
        elif kind == "cfg" and lines[line - 1].strip() == "#[cfg(test)]":
            return
        elif kind == "number":
            number = number_at(text, position, tuple_index=previous == ".")
            end = position + len(number)
            if previous != ".":
                yield line, "number", number
        elif kind == "comment":
            yield line, "comment", match.group()[2:].strip()
        value = text[position:end]
        line += value.count("\n")
        if kind not in {"space", "comment", "block"}:
            previous = value
        position = end


def is_exact(literal: str) -> bool:
    """Test the reduced decimal denominator using integer arithmetic only."""
    if literal.lower().startswith(("0x", "0o", "0b")):
        return True
    value = _SUFFIX.sub("", literal).replace("_", "")
    if "." not in value and "e" not in value.lower():
        return True
    denominator = Fraction(value).denominator
    return denominator & (denominator - 1) == 0


def mark_line(comment: str, active: set[str]) -> tuple[bool, str | None]:
    """Apply a line mark or block boundary and reject empty mark descriptions."""
    match = _MARK.fullmatch(comment)
    if match is None:
        return False, None
    name, boundary, description = match.groups()
    if description is not None and not description.strip():
        return False, "mark requires text after the colon"
    if boundary == "-end":
        active.discard(name)
        return False, None
    if description is None or not description.strip():
        return False, "mark requires text after the colon"
    if boundary == "-begin":
        active.add(name)
    return True, None


def check_text(text: str, filename: str) -> list[str]:
    """Return located errors for unmarked inexact decimals and empty marks."""
    events: dict[int, list[tuple[str, str]]] = defaultdict(list)
    for line, kind, value in tokens(text):
        events[line].append((kind, value))
    errors: list[str] = []
    active: set[str] = set()
    for line, items in events.items():
        marked = False
        for kind, value in items:
            if kind == "comment":
                marked, error = mark_line(value, active)
                if error:
                    errors.append(f"{filename}:{line}: {error}")
        for kind, value in items:
            if kind == "number" and not (marked or active or is_exact(value)):
                errors.append(
                    f"{filename}:{line}: literal {value} is not exact; use a fraction or mark"
                )
    return errors


def passing_cases() -> tuple[str, ...]:
    """List every required passing form and additional lexical boundaries."""
    return (
        "1.0 / 3.0",
        "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
        "0.1; // cited: Smith 1990",
        "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
        "1e-18; // exact-ok: stop limit",
        "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
        "7; 0xFF; 0b1; 0o7; 1_000",
        "pair.0 + pair.1.0; 1..2; 1.max(2); 3u8",
        '"0.1"; // 0.1',
        "/* outer 0.1 /* nested 0.1 */ 0.1 */",
        'r#"0.3"#',
        "3f64 + 2_f32 + 1_000.5",
        "#[cfg(test)]\n0.3",
        "fn f<'a>(x: &'a f64) {}",
        "'x'; '\\n'; '\\u{1234}'; b'x'; 9usize; 0xFF_f64; 1..=2",
        'br##"0.3"##; b"0.1"; c"0.2"; cr#"0.1"#',
        '"escaped \\" 0.1"; /* // cited-begin: x */ 0.5',
        '"multiline\n#[cfg(test)]\n0.1"; 0.5',
        "/*\n#[cfg(test)]\n*/ 0.5",
        "pair./* comment */0 + pair.1.0",
        "0..0.5; 0..=0.5; -0.125; 0.5f64; 1e+3",
        "1e-1; // cited: source // extra text",
    )


def failing_cases() -> tuple[str, ...]:
    """List every required failing form and mark or token boundary regressions."""
    return (
        "0.3333333333333333",
        "0.1_f64",
        "0.1f32",
        "1e-7",
        "2.5e-3",
        "3.1_41",
        "1_000.1",
        "1.1e0",
        "0.1; // cited:",
        "0.1; // exact-ok:",
        "// cited-begin:",
        "// cited-begin: source\n0.1\n// cited-end\n0.1",
        "0.1; // note: cited: x",
        "// exact-ok-begin:",
        "// exact-ok-begin: table\n0.1\n// exact-ok-end\n0.1",
        '"// cited: source"; 0.1',
        "/* // cited: source */ 0.1",
        "fn f<'a>(x: &'a f64) { let y = 0.1; }",
        'r#"0.1"#; 0.1',
        "/*\n#[cfg(test)]\n*/ 0.1",
        '"multiline\n#[cfg(test)]\n0.1"; 0.1',
        "/* nested /* 0.1 */ */ 0.1",
        "1.max(2) + 0.1",
        "pair.0 + 0.1",
        "// cited: \t",
        "0..0.1",
        "0..=0.1",
        "// cited-end:",
        "// exact-ok-end:",
    )


def self_test() -> None:
    """Exercise all required forms in memory without consulting the scope."""
    actual = check_text("\nlet x = 0.3333333333333333;", "sample.rs")
    expected = "sample.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    if actual != [expected]:
        raise AssertionError(actual)
    for text in passing_cases():
        if errors := check_text(text, "sample.rs"):
            raise AssertionError((text, errors))
    for text in failing_cases():
        if not check_text(text, "sample.rs"):
            raise AssertionError(("accepted inexact or invalid mark", text))
    print("check_exact_numbers self-test: ok")


def check_scope(scope: Path) -> list[str]:
    """Check each named file and fail closed when any path is not a file."""
    errors: list[str] = []
    for name in scope.read_text(encoding="utf-8").splitlines():
        if not name.strip():
            continue
        path = Path(name)
        if not path.is_file():
            errors.append(f"{name}: not a file")
        else:
            errors.extend(check_text(path.read_text(encoding="utf-8"), name))
    return errors


def main() -> int:
    """Run in-memory tests or check the repository-relative scope."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        self_test()
        return 0
    try:
        errors = check_scope(Path("tools/exact_scope.txt"))
    except OSError as error:
        print(f"check_exact_numbers: {error}")
        return 1
    if errors:
        for error in errors:
            print(error)
        return 1
    print("check_exact_numbers: ok")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
