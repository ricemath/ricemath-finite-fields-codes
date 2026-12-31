# Exact numbers in Rust source

An exact number has no measurement in it: an integer, a fraction of two integers in a
formula, a number defined by a standard, or a mathematical constant such as pi or ln 10.
Round it to the float type once only. This rule guards new numbers; it changes no
existing library value or public name.

The arithmetic rule has seven parts:

- a. Write a fraction as two integers and one division in the float type, such as
  `1.0 / 3.0`, never rounded decimal text such as `0.3333333333333333`.
- b. Combine exact factors before rounding: `(2/3) * (9/4)` becomes the single
  fraction `3/2`.
- c. Use the fewest roundings: divide by the integer for `1/q`, as in `x / 3.0`;
  otherwise multiply by one constant.
- d. Use a product or `powi` for an integer exponent, `sqrt` for `1/2`, and `cbrt`
  for `1/3`. For another fixed `p/q`, use `pow` with one constant.
- e. Take mathematical constants from `core::f64::consts` or `core::f32::consts`.
  Otherwise use one constant with 17 significant digits and its exact formula in
  a comment. Keep every digit of a number defined by a standard.
- f. Write a power of ten as `1eN`, with nonnegative `N`. Divide instead of using a
  negative power of ten: `x / 1e7`.
- g. A measured, fitted, or chosen number is not exact. Write it as its source
  prints it, with a `cited` mark.

## What the gate checks

`python3 -I tools/check_exact_numbers.py` checks the decimal tokens in each file of
`tools/exact_scope.txt`. All **20** tracked, hand-written Rust source files under
`src/` pass and are in the sorted scope; no hand-written source file is out of the
scope. Generated files (a `generated` directory or a first comment saying a tool
writes the file) stay out. A task adding a source file with new functions adds its
path to the scope. A missing file fails the check.

The checker accepts a decimal when its exact decimal value is an integer or its
reduced denominator is a power of two. It uses integer arithmetic to decide this,
not a conversion to a float. This permits `2.0`, `0.125`, `1e3`, and fraction
operands. Integers, integer suffixes, base-prefixed integers, tuple fields, ranges,
and method calls on integers are not decimal literals. Float suffixes and digit
separators do not affect the value.

The checker skips comments (including nested block comments), strings, raw
strings, and character literals, while recognizing lifetimes. It stops at a line
whose only non-whitespace text is `#[cfg(test)]` in code. It checks syntax and
marks; it does not prove factor simplification, the choice of exponent operation,
the source's authority, or the purpose of an exception. Review must enforce those
parts of the rule.

## Marks

Marks must start the actual `//` comment, after optional whitespace. A mark with a
colon needs nonempty text after it.

- `// cited: <source>` permits measured, fitted, or chosen values on that line.
  Name the citation used in the documentation.
- `// cited-begin: <source>` through `// cited-end` permits those values on several
  lines. The permission ends at the closing mark.
- `// exact-ok: <reason>` permits only a tolerance or an algorithm limit on that
  line, never a formula value.
- `// exact-ok-begin: <reason>` through `// exact-ok-end` permits only a table of
  mathematical constants from part e. State the exact formula or generator in the
  reason.

A comment such as `// note: cited: x` is not a mark. Unmarked inexact literals
produce `<file>:<line>: literal <literal> is not exact; use a fraction or mark`
and exit status 1. Empty marks also fail. Success prints
`check_exact_numbers: ok`.

`python3 -I tools/check_exact_numbers.py --self-test` exercises the required
passing and failing forms in memory, without reading the scope, and prints
`check_exact_numbers self-test: ok`. The gate part
`tools/gate.d/15-exact-numbers.sh` runs the self-test and then the scope check.
