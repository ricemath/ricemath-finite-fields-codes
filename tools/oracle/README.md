# tools/oracle

Python tools that make the fixtures. They need Python 3 and sympy (route X): the system
`python3` of the seed machine had sympy 1.14.0. The gate does not run them; it checks their
output with `tools/check_fixtures.py`.

| File | Job |
|---|---|
| `formulas.py` | Route O: the definition or the textbook method of each function in exact Python integers (GF(p) arithmetic, dense polynomials, Rabin's test, Yun's square-free method, distinct-degree and Cantor-Zassenhaus factoring with the splitmix64 trial polynomials of `src/factor.rs`, the codes, Berlekamp-Massey, Chien and Forney, Krawtchouk and MacWilliams, the bounds). It follows the conventions of the stub module docs. |
| `brute.py` | Route S: a second way that does not import `formulas.py`: search (trial division, nearest codeword, stepping powers), linear algebra (Vandermonde parity, minimal polynomials from linear dependencies), generating functions, Kronecker substitution, Newton power sums, the Sylvester resultant, the codeword before the errors. |
| `gen_fixtures.py` | The inputs (hard cases, structured and seeded random cases), the input error rows, route X calls to sympy (`ntheory`, `galoistools`). Writes `values.tsv` and `MANIFEST`. It stops when two routes differ or a value row has fewer than two routes. |

Run from the repository root (about 25 seconds):

```
nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

The option `--density K` (integer, default 1) adds K - 1 more seeded passes of every family, so the file has about K times the rows, keeps today's rows as a subset and runs the same routes and checks on every row. With K above 1, `--out DIR` is required and receives `values.tsv` and `MANIFEST` with a `# density` header line (the generator refuses `tests/fixtures`); with K = 1 the output is unchanged. The extra passes drop a row on an input of `tests/sverif/generated/fresh_points.tsv`, because the fresh points must stay inputs that no fixture row has.

A change of `formulas.py`, `brute.py` or `gen_fixtures.py` changes their sha256 in `MANIFEST`, so the
gate fails until the generator is run again. Function rows do not run it and do not edit this directory.
