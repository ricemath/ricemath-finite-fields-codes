#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given generated fixtures, calls preserve Rust core bits and C diagnostics."""

import ast
import inspect
import os
import struct
import subprocess
import sys
import unittest
from pathlib import Path

import pytest
import ricemath_finite_fields_codes as api
from ricemath_finite_fields_codes import _errors, _functions, _native

ROOT = Path(__file__).resolve().parents[2]
NAMES = [name for name, _ in _native.PROTOTYPES[3:]]
# A native Rust run writes hex f64 transport slots, with raw u64 halves; no f32 exists here.
RESULTS = {}
for line in Path(os.environ["RICEMATH_FINITE_FIELDS_CODES_RESULTS"]).read_text().splitlines():
    c = line.split("\t")
    if c[0] == "R" and c[5] == "0":
        RESULTS.setdefault(int(c[1]), []).append(c[4])
ROWS = []
for file in ("tests/fixtures/values.tsv", "tests/data/qr_codes.tsv"):
    for line in (ROOT / file).read_text().splitlines()[1:]:
        c = line.split("\t")
        module, _, short = c[0].rpartition("::")
        name = "poly_" + short if module == "poly" else short
        if name in api.__all__ and c[3] == "-":
            number = NAMES.index(name)
            ROWS.append((name, c, RESULTS[number].pop(0)))


same = unittest.TestCase().assertEqual


@pytest.mark.parametrize(("name", "row", "expected"), ROWS)
def test_core_bits(name: str, row: list[str], expected: str) -> None:
    """Given valid inputs, when called, the exact result equals the Rust bits."""
    values = {k: ast.literal_eval(v) for pair in row[2].split(";") for k, v in [pair.split("=")]}
    values["field"] = values.get("p")
    buffers = {key: [0] * 129 for key in ("out", "q", "r")}
    values.update({key: value for key, value in buffers.items() if key not in values})
    result = getattr(api, name)(
        **{p: values[p] for p in inspect.signature(getattr(api, name)).parameters},
    )
    if name == "poly_div_rem":
        qn, rn = result
        numbers = [qn, *buffers["q"][:qn], *buffers["r"][:rn]]
    elif name == "poly_degree":
        numbers = [result or 0, int(result is not None)]
    elif name.startswith("poly_") and name != "poly_eval":
        numbers = buffers["out"][:result]
    elif name == "bch_syndromes":
        numbers = buffers["out"][: 2 * values["t"]]
    elif name in ("qr_generators", "bch_decode"):
        numbers = list(vars(result).values())
    else:
        numbers = [result]
    bits = expected.split(",") if expected != "-" else []
    # Scalar u64 and u128 values use raw halves; other slots encode exact u32 as f64.
    raw = name in ("bch_generator", "bch_encode", "cyclic_encode", "griesmer_length")
    if name.endswith("bound") or name == "sphere_volume":
        numbers = [result >> 64, result & ((1 << 64) - 1)]
        raw = True
    encoded = [
        f"{int(v):016x}"
        if raw or (name in ("qr_generators", "bch_decode") and i < len(("hi", "lo")))
        else struct.pack(">d", float(v)).hex()
        for i, v in enumerate(numbers)
    ]
    same(encoded, bits)


@pytest.mark.parametrize(
    ("name", "args"),
    [
        ("poly_eval", (4, [1], 0)),
        ("bch_generator", (1, 3, 1)),
        ("bch_decode", (1, 3, 1, 0)),
        ("sphere_volume", (1, 2, 1)),
    ],
)
def test_errors(name: str, args: tuple, monkeypatch: pytest.MonkeyPatch) -> None:
    """Given invalid input, the raised exception retains this C call's detail."""
    observed = []

    def capture(code: int, detail: _native.ErrorDetail) -> None:
        observed.extend((code, detail.field.decode(), detail.reason.decode(), (code >> 8) - 1))
        _errors.check(code, detail)

    monkeypatch.setattr(_functions, "check", capture)
    with pytest.raises(api.InvalidInputError) as caught:
        getattr(api, name)(*args)
    error = caught.value
    same((error.status, error.name, error.reason, error.position), tuple(observed))
    same(error.kind_name, "invalid_input")


def test_surface() -> None:
    """Given the package, its stub signatures and version match the checked-in API."""
    tree = ast.parse((ROOT / "python/ricemath_finite_fields_codes/__init__.pyi").read_text())
    signatures = {
        n.name: [a.arg for a in n.args.args] for n in tree.body if isinstance(n, ast.FunctionDef)
    }
    for name in api.__all__:
        same(list(inspect.signature(getattr(api, name)).parameters), signatures[name])
    same(
        api.__version__,
        (ROOT / "Cargo.toml").read_text().split('version = "', 1)[1].split('"')[0],
    )
    env = {**os.environ, "RICEMATH_FINITE_FIELDS_CODES_LIB": str(ROOT / "target/missing-library")}
    child = subprocess.run(
        [sys.executable, "-c", "import ricemath_finite_fields_codes"],
        env=env,
        capture_output=True,
        check=False,
    )
    same(int(child.returncode == 0), 0)
    same(int(b"LibraryNotFoundError" in child.stderr), 1)
