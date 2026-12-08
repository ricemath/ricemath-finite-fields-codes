"""Generate exact fresh inputs using repository O/S routes; never call the crate."""
from __future__ import annotations

import argparse
import ast
import importlib.metadata
import importlib.util
import inspect
import sys
from collections import Counter
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Callable
    from types import ModuleType

ROOT = Path(__file__).resolve().parents[2]
def load(name: str) -> ModuleType:
    """Load an approved repository oracle without running its command entry point."""
    spec = importlib.util.spec_from_file_location( name, ROOT / "tools/oracle" / f"{name}.py" )
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module
def version(name: str) -> str:
    """Report unavailable optional packages honestly."""
    try:
        return importlib.metadata.version(name)
    except importlib.metadata.PackageNotFoundError:
        return "unavailable"
ALIASES = { "new": "field_new", "order": "mult_order", "inv": "field_inv",
    "is_irreducible": "rabin_irreducible", "squarefree_factorization": "squarefree",
    "distinct_degree_factorization": "ddf", "equal_degree_factorization": "edf",
    "extended_hamming_encode": "ext_hamming_encode",
    "extended_hamming_decode": "ext_hamming_decode" }
def extension(name: str, params: dict, data: dict, p: int) -> str:
    """Map quotient-algebra arguments to the independent oracle."""
    params["f"] = data["modulus"]
    actual = {"add": "padd", "sub": "psub", "min_poly": "minimum",
              "order": "orders"}.get(name, "ext_"+name)
    if name == "frobenius":
        actual, params["e"] = "ext_pow", p
    return actual
def validate(module: str, name: str, data: dict, fo: ModuleType) -> None:
    """Validate the domain before calling low-level formula helpers."""
    p = data.get("p", 2)
    if module == "poly":
        for key in ("a", "b", "m"):
            if key in data:
                fo.check_poly(key, data[key], p)
        if name == "monic" and not fo.trim(data["a"]):
            raise ValueError
    if module == "ext":
        m = fo.ext_new(p, data["modulus"])
        for key in ("a", "b"):
            if key in data:
                fo.ext_elem(key, data[key], p, m)
    if (module == "sqfree" and name == "distinct_degree_factorization"
            and fo.pgcd(data["f"], fo.pderiv(data["f"], p), p) != [1]):
        raise ValueError
def calculate(function: str, data: dict, sources: tuple) -> object:
    """Evaluate exact definitions independently of Rust."""
    module, name = function.split("::")
    fo, _ex, _qr = sources
    validate(module, name, data, fo)
    p, a, b = data.get("p", 2), data.get("a", 0), data.get("b", 1)
    if module == "field" and name in {"add", "sub", "mul", "neg", "pow", "div"}:
        operations = {"add": lambda: (a+b) % p, "sub": lambda: (a-b) % p,
                      "mul": lambda: a*b % p, "neg": lambda: -a % p,
                      "pow": lambda: pow(a, data["e"], p), "div": lambda: a*fo.field_inv(b, p) % p}
        return operations[name]()
    if module == "poly" and name == "degree":
        return len(fo.trim(a))-1 if fo.trim(a) else "none"
    result = call_oracle(function, data, sources)
    if module == "ext" and name in {"add", "sub"}:
        return fo.pad(result, len(data["modulus"])-1)
    return result
def call_oracle(function: str, data: dict, sources: tuple) -> object:
    """Resolve a repository oracle call by its explicit mathematical name."""
    module, name = function.split("::")
    fo, ex, qr = sources
    params, p = data.copy(), data.get("p", 2)
    actual = ALIASES.get(name, name)
    if module == "poly":
        actual = { "div_rem": "pdivmod", "rem": "prem", "mul_mod": "pmulmod",
            "pow_mod": "ppowmod", "derivative": "pderiv" }.get(name, "p" + name)
    if module == "ext":
        actual = extension(name, params, data, p)
    source = ( ex if actual in {"minimum", "orders"}
        else qr if name in {"qr_generators", "cyclic_encode"} else fo )
    actual = {"qr_generators": "qr", "cyclic_encode": "encode"}.get(name, actual)
    fn = getattr(source, actual)
    params["msg"] = data.get("message")
    params["gen"] = data.get("generator")
    return fn(**{k: params[k] for k in inspect.signature(fn).parameters})
def render(module: str, name: str, result: object) -> str:
    """Use the existing exact fixture grammar without rounding."""
    if isinstance(result, bool):
        return f"value={str(result).lower()}"
    if name == "new":
        return f"{'m' if module == 'ext' else 'p'}={result}"
    if name in { "factor", "equal_degree_factorization", "squarefree_factorization",
        "distinct_degree_factorization" }:
        assert isinstance(result, list)
        pairs = ( [(f, 1) for f in result] if name == "equal_degree_factorization" else result )
        text = "|".join(f"{str(f).replace(' ', '')}^{n}" for f, n in pairs) or "-"
        return f"factors={text}"
    if isinstance(result, list) and name == "qr_generators":
        result = tuple(result)
    if isinstance(result, list):
        return f"{'rows' if name == 'rm_generator' else 'out'}={str(result).replace(' ', '')}"
    if isinstance(result, tuple):
        return render_tuple(name, result)
    return f"value={result}"
def render_tuple(name: str, result: tuple) -> str:
    """Render multiple exact outputs in signature order."""
    if name == "qr_generators":
        return f"g1={result[0]};g2={result[1]}"
    if name == "div_rem":
        return f"q={str(result[0]).replace(' ', '')};r={str(result[1]).replace(' ', '')}"
    if name == "rs_decode":
        return f"out={str(result[0]).replace(' ', '')};errors={result[1]}"
    return f"codeword={result[0]};message={result[1]};errors={result[2]}"
def perturb(data: dict, trial: int) -> dict:
    """Vary local inputs deterministically; reference values are always recomputed."""
    for key in ("a", "b", "message", "word", "soft", "f", "e"):
        if key in data:
            value, modulus = data[key], data.get("p", 2)
            data[key] = ([(x+trial+i) % modulus for i,x in enumerate(value)]
                         if isinstance(value, list) else value ^ trial)
            return data
    key = next((k for k in ("p", "q", "n", "m") if k in data), None)
    if key:
        data[key] = (11,13,17,19,23,29)[trial % 6] if key == "p" else data[key]+trial
    return data
def bounded(data: dict) -> bool:
    """Keep fresh generation finite; existing replay covers large endpoints."""
    return (len(data.get("modulus", [])) <= 5 and data.get("p", 2) <= 29
            and data.get("p", 2)**data.get("k", 1) <= 4096
            and len(data.get("f", [])) <= 9 and data.get("n", 1) <= 32
            and (not isinstance(data.get("m", 1), int) or data.get("m", 1) <= 4)
            and data.get("k", 1) <= 5)
def fixture_line(line: str) -> tuple[str, str, str]:
    """Split one oracle-rendered row into function, args and output text."""
    cols = line.split("\t")
    return cols[0], cols[2], cols[4] if cols[3] == "-" else ""
class Found(list):
    """Collect (function, args, output) rows; a domain error from the oracle skips a row."""

    def __init__(self, fo: ModuleType) -> None:
        """Keep the oracle module whose OracleError marks an input outside the domain."""
        super().__init__()
        self.fo = fo
    def keep(self, function: str, args: str, compute: Callable[[], object]) -> None:
        """Compute the reference value with an oracle and render it, or skip the input."""
        try:
            result = compute()
        except (ValueError, KeyError, IndexError, AssertionError, self.fo.OracleError):
            return
        module, name = function.split("::")
        self.append((function, args, render(module, name, result)))
def bch_candidates(found: Found, fo: ModuleType, qr: ModuleType) -> None:
    """Enumerate BCH and quadratic-residue code parameters."""
    for m, t in ((3, 1), (4, 1), (4, 2), (4, 3), (5, 1), (5, 2), (5, 3), (6, 2)):
        for prim in range(1 << m | 1, 1 << (m + 1), 2):
            for name in ("bch_generator", "bch_dimension"):
                found.keep(f"bch::{name}", f"m={m};prim={prim};t={t}",
                           lambda n=name, a=(m, prim, t): getattr(fo, n)(*a))
    for n in (23, 31, 41, 47, 71, 73, 79):
        found.keep("bch::qr_generators", f"n={n}", lambda n=n: tuple(qr.qr(n)))
def field_candidates(found: Found, fo: ModuleType) -> None:
    """Enumerate Reed-Solomon generators and prime-field constructors."""
    for p, n, k in ((7, 6, 3), (7, 6, 1), (11, 10, 4), (11, 10, 7), (13, 12, 5), (13, 12, 9)):
        for alpha in range(2, p):
            found.keep("reed_solomon::rs_generator", f"p={p};n={n};k={k};alpha={alpha}",
                       lambda a=(p, n, k, alpha): fo.rs_generator(*a))
    for p in (3, 5, 7):
        for m in (1, 2, 3):
            found.keep("field::modulus", f"p={p}", lambda p=p: fo.field_new(p))
            for a in (0, p - 1, p, 7 * p + m, p**m + 1):
                found.keep("field::reduce", f"p={p};a={a}",
                           lambda p=p, a=a: fo.field_new(p) and a % p)
def derived_candidates(found: Found, fo: ModuleType, rows: list[list[str]]) -> None:
    """Reuse inputs of already generated fresh rows; outputs are recomputed by the oracle."""
    for args, _ in rows_of(rows, "ext::new"):
        d = parse(args)
        found.keep("ext::degree", args, lambda d=d: fo.ext_new(d["p"], d["modulus"]))
    for args, out in rows_of(rows, "weights::weight_distribution"):
        d = parse(args)
        a = ast.literal_eval(out.removeprefix("out="))
        found.keep("weights::macwilliams",
                   f"q={d['p']};n={d['n']};k={d['k']};a={a}".replace(" ", ""),
                   lambda d=d, a=a: fo.macwilliams(d["p"], d["n"], d["k"], a))
def edf_candidates(found: Found, fo: ModuleType) -> None:
    """Build products of distinct irreducibles of equal degree."""
    for p, d in ((2, 2), (2, 3), (3, 2), (5, 1), (3, 1), (2, 4)):
        irreducible = [f for f in all_monic(p, d) if fo.rabin_irreducible(f, p)][:3]
        for i in range(len(irreducible) - 1):
            f = fo.pmul(irreducible[i], irreducible[i + 1], p)
            found.keep("factor::equal_degree_factorization",
                       f"p={p};f={f};d={d}".replace(" ", ""),
                       lambda f=f, d=d, p=p: fo.edf(f, d, p))
def candidates(fo: ModuleType, qr: ModuleType, rows: list[list[str]]) -> list[tuple[str, str, str]]:
    """Enumerate inputs for functions that perturbation misses; outputs come from oracles."""
    found = Found(fo)
    bch_candidates(found, fo, qr)
    field_candidates(found, fo)
    derived_candidates(found, fo, rows)
    edf_candidates(found, fo)
    return list(found)
def rows_of(rows: list[list[str]], function: str) -> list[tuple[str, str]]:
    """Select the arguments and outputs of already generated fresh rows of one function."""
    return [(r[2], r[4]) for r in rows if r[0] == function]
def parse(args: str) -> dict:
    """Parse the exact argument grammar."""
    return {k: ast.literal_eval(v) for k, v in (part.split("=", 1) for part in args.split(";"))}
def all_monic(p: int, d: int) -> list[list[int]]:
    """List monic polynomials of degree d, low coefficient first."""
    return [[(i // p**j) % p for j in range(d)] + [1] for i in range(p**d)]
def module_rows(counts: ModuleType, ml: ModuleType, er: ModuleType, fo: ModuleType) -> list[str]:
    """Use the two-route generators of the approved oracle modules for full rows."""
    lines: list[str] = []
    for p, m in ((2, 5), (2, 7), (3, 4), (5, 3), (7, 2), (11, 2), (13, 2), (2, 9), (2, 10),
                 (3, 5), (3, 6), (5, 4), (17, 2), (19, 2), (23, 2), (29, 2)):
        lines += counts.rows(p, m)
    for m in (2, 3, 4):
        for trial in range(1, 5):
            word = (0x9E3779B97F4A7C15 * trial * m) % (1 << (1 << m))
            lines.append(ml.row(m, word, "fresh"))
            soft = [((7 * j + 3 * trial) % 11) - 5 for j in range(1 << m)]
            lines.append(ml.row(m, soft, "fresh"))
    for trial in range(1, 7):
        msg = [trial % 7, (3 * trial) % 7]
        word = fo.rs_encode(7, 6, 2, 3, msg)
        erased = sorted({trial % 6, (trial + 2) % 6})
        for i in erased:
            word[i] = (word[i] + 1) % 7
        lines.append(er.row(er.Case(7, 6, 2, 3, word, erased), None, "fresh"))
    return lines
def main() -> None:
    """Recompute perturbed inputs; exclude every pre-existing argument tuple."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    parser.add_argument("--upstream-src", type=Path)
    args = parser.parse_args()
    if args.upstream_src:
        parser.error("SKIPPED: source-code reading is not approved by PROVENANCE.md")
    fo, _br, ex, qr, _ml = [ load(n)
        for n in ("formulas", "brute", "gen_ext_minpoly", "gen_qr_codes", "gen_rm1_ml") ]
    original = [ line.split("\t") for p in ( ROOT / "tests/fixtures/values.tsv",
            *sorted((ROOT / "tests/data").glob("*.tsv")) ) for line in p.read_text().splitlines()
        if not line.startswith(("#", "function\t")) ]
    seen = {(r[0], r[2]) for r in original}
    rows, counts = [], Counter()
    for trial in range(1, 40):
        for function, _, text, error, _, _ in original:
            if error != "-" or counts[function] >= 6:
                continue
            data = { k: ast.literal_eval(v)
                for k, v in (part.split("=", 1) for part in text.split(";")) }
            module, name = function.split("::")
            if not bounded(data):
                continue
            data = perturb(data, trial)
            fresh = ";".join(f"{k}={str(v).replace(' ', '')}" for k, v in data.items())
            if (function, fresh) in seen:
                continue
            try:
                result = calculate(function, data, (fo, ex, qr))
                output = render(module, name, result)
                rows.append( [ function, f"fresh-{trial}-{counts[function]}",
                        fresh, "-", output, "O" ] )
                seen.add((function, fresh))
                counts[function] += 1
            except (ValueError, KeyError, AttributeError, fo.OracleError, IndexError):
                continue
    found = candidates(fo, qr, rows)
    found += [fixture_line(line) for line in module_rows(
        load("gen_poly_counts"), load("gen_rm1_ml"), load("gen_rs_erasures"), fo)]
    for function, fresh, output in found:
        if output and counts[function] < 6 and (function, fresh) not in seen:
            rows.append([function, f"fresh-x-{counts[function]}", fresh, "-", output, "O"])
            seen.add((function, fresh))
            counts[function] += 1
    header = ( f"# generator: tools/sverif/fresh_points.py {args.date} mpmath {version('mpmath')} "
        f"upstream none; exact integers; sympy {version('sympy')}\n" )
    dest = ROOT / "tests/sverif/generated/fresh_points.tsv"
    dest.write_text( header + "function\tcase\targs\terror\tout\troutes\n"
        + "\n".join("\t".join(r) for r in rows) + "\n" )
    print(f"generated {len(rows)} fresh points for {len({r[0] for r in rows})} functions")
if __name__ == "__main__":
    main()
