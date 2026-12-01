# Changelog

## Unreleased

- Repository seeded (gate, rules, licences, lint standard v1 from the first commit).
- Shared API: `Error` with the input checks, the types `Factor` and `BinaryDecoded`, the constants
  `MAX_DEGREE` and `MAX_LEN`.
- `field`: GF(p) for a prime `p < 2^32` (arithmetic, inverse, order, least primitive root, a
  deterministic prime test); `poly`: dense polynomials over GF(p) up to degree 64. Unit tests and the
  replay of every fixture row of both modules.
- Stub modules and specs for the other 12 modules; exact fixtures for all 69 functions of the plan
  (routes O, S and X); fixture, spec and lint checks in the gate.
