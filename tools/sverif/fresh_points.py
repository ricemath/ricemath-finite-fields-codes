"""Generate exact fresh inputs using repository O/S routes; never call the crate."""

from __future__ import annotations

import argparse
import ast
import importlib.metadata
import importlib.util
import inspect
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def load(name: str) -> object:
    """Load an approved repository oracle without running its command entry point."""
    spec = importlib.util.spec_from_file_location(
        name, ROOT / "tools/oracle" / f"{name}.py"
    )
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def version(name: str) -> str:
    """Report unavailable optional packages honestly."""
    try:
        return importlib.metadata.version(name)
    except importlib.metadata.PackageNotFoundError:
        return "unavailable"


ALIASES = {
    "new": "field_new",
    "order": "mult_order",
    "inv": "field_inv",
    "is_irreducible": "rabin_irreducible",
    "squarefree_factorization": "squarefree",
    "distinct_degree_factorization": "ddf",
    "equal_degree_factorization": "edf",
    "extended_hamming_encode": "ext_hamming_encode",
    "extended_hamming_decode": "ext_hamming_decode",
}


def extension(name: str, params: dict, data: dict, p: int) -> str:
    """Map quotient-algebra arguments to the independent oracle."""
    params["f"] = data["modulus"]
    actual = "ext_" + name
    if name in {"add", "sub"}:
        actual = "p" + name
    if name == "frobenius":
        actual, params["e"] = "ext_pow", p
    if name == "min_poly":
        actual = "minimum"
    if name == "order":
        actual = "orders"
    return actual


def validate(module: str, name: str, data: dict, fo: object) -> None:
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
    if name == "equal_degree_factorization":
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
                      "pow": lambda: pow(a, data["e"], p),
                      "div": lambda: a*fo.field_inv(b, p) % p}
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
    params, p = dict(data), data.get("p", 2)
    actual = ALIASES.get(name, name)
    if module == "poly":
        actual = {
            "div_rem": "pdivmod",
            "rem": "prem",
            "mul_mod": "pmulmod",
            "pow_mod": "ppowmod",
            "derivative": "pderiv",
        }.get(name, "p" + name)
    if module == "ext":
        actual = extension(name, params, data, p)
    source = (
        ex
        if actual in {"minimum", "orders"}
        else qr
        if name in {"qr_generators", "cyclic_encode"}
        else fo
    )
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
    if name in {
        "factor",
        "equal_degree_factorization",
        "squarefree_factorization",
        "distinct_degree_factorization",
    }:
        pairs = (
            [(f, 1) for f in result] if name == "equal_degree_factorization" else result
        )
        text = "|".join(f"{str(f).replace(' ', '')}^{n}" for f, n in pairs) or "-"
        return f"factors={text}"
    if name == "qr_generators":
        return f"g1={result[0]};g2={result[1]}"
    if isinstance(result, list):
        return f"{'rows' if name == 'rm_generator' else 'out'}={str(result).replace(' ', '')}"
    if isinstance(result, tuple):
        return render_tuple(name, result)
    return f"value={result}"


def render_tuple(name: str, result: tuple) -> str:
    """Render multiple exact outputs in signature order."""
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


def main() -> None:
    """Recompute perturbed inputs; exclude every pre-existing argument tuple."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    parser.add_argument("--upstream-src", type=Path)
    args = parser.parse_args()
    if args.upstream_src:
        parser.error("SKIPPED: source-code reading is not approved by PROVENANCE.md")
    fo, _br, ex, qr, _ml = [
        load(n)
        for n in ("formulas", "brute", "gen_ext_minpoly", "gen_qr_codes", "gen_rm1_ml")
    ]
    original = [
        line.split("\t")
        for p in [
            ROOT / "tests/fixtures/values.tsv",
            *sorted((ROOT / "tests/data").glob("*.tsv")),
        ]
        for line in p.read_text().splitlines()
        if not line.startswith(("#", "function\t"))
    ]
    seen = {(r[0], r[2]) for r in original}
    rows, counts = [], Counter()
    for trial in range(1, 40):
        for function, _, text, error, _, _ in original:
            if error != "-" or counts[function] >= 6:
                continue
            data = {
                k: ast.literal_eval(v)
                for k, v in (part.split("=", 1) for part in text.split(";"))
            }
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
                rows.append(
                    [
                        function,
                        f"fresh-{trial}-{counts[function]}",
                        fresh,
                        "-",
                        output,
                        "O",
                    ]
                )
                seen.add((function, fresh))
                counts[function] += 1
            except (ValueError, KeyError, AttributeError, fo.OracleError, IndexError):
                continue
    header = (
        f"# generator: tools/sverif/fresh_points.py {args.date} mpmath {version('mpmath')} "
        f"upstream none; exact integers; sympy {version('sympy')}\n"
    )
    dest = ROOT / "tests/sverif/generated/fresh_points.tsv"
    dest.write_text(
        header
        + "function\tcase\targs\terror\tout\troutes\n"
        + "\n".join("\t".join(r) for r in rows)
        + "\n"
    )
    print(
        f"generated {len(rows)} fresh points for {len(counts)} functions; O only, S/X SKIPPED"
    )


if __name__ == "__main__":
    main()
