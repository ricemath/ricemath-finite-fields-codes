# Exact fractions use integer operands; cited marks name sources, exact-ok marks explain limits/tables.
"""Check Rust decimal tokens without rounding their values to binary floats."""


def self_test() -> None:
    """Reject rounded text with its source location before accepting fractions."""
    actual = check_text("\nlet x = 0.3333333333333333;", "sample.rs")
    expected = (
        "sample.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    )
    if actual != [expected]:
        raise AssertionError(actual)
    if check_text("let x = 1.0 / 3.0;", "sample.rs"):
        raise AssertionError("fraction rejected")


if __name__ == "__main__":
    self_test()
