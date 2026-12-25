#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given generated inputs, Python bindings preserve Rust bits and C diagnostics."""

import ast
import inspect
import os
import struct
import unittest
from pathlib import Path
from typing import cast

import pyrmathfinitefieldscodes as api
import pytest
from pyrmathfinitefieldscodes import _errors, _functions, _native

ROOT = Path(__file__).resolve().parents[2]
NAMES = [name for name, _ in _native.PROTOTYPES[3:]]
TRANSFORMS = ("ntt", "intt", "convolve_mod", "convolve_cyclic_mod", "ntt_root")
PART2 = [n for n in NAMES[1:13] + NAMES[39:] if n not in TRANSFORMS]
VALID_CASES = 2
FILES = (
    "tests/fixtures/values.tsv",
    "tests/data/poly_counts.tsv",
    "tests/data/rm1_ml.tsv",
    "tests/data/rs_erasures.tsv",
)
# One native Rust run supplies hex f64 transport slots and raw u64 halves; no f32 exists.
RESULTS = {}
for line in Path(os.environ["RICEMATH_FINITE_FIELDS_CODES_RESULTS"]).read_text().splitlines():
    columns = line.split("\t")
    if columns[0] == "R" and columns[5] == "0":
        RESULTS.setdefault(int(columns[1]), []).append(columns[4])
ROWS = []
EDGES = {}
for file in FILES:
    for line in (ROOT / file).read_text().splitlines()[1:]:
        columns = line.split("\t")
        name = columns[0].rsplit("::", 1)[-1]
        if name in PART2 and columns[3] == "-":
            expected = RESULTS[NAMES.index(name)].pop(0)
            prior = [r[1][2] for r in ROWS if r[0] == name]
            if len(prior) < VALID_CASES and columns[2] not in prior:
                ROWS.append((name, columns, expected))
            if name == "krawtchouk" and "value=-" in columns[4]:
                EDGES.setdefault(name, (name, columns, expected))
            if name == "count_irreducible" and int(columns[4].split("=")[1]) > 1 << 64:
                EDGES.setdefault(name, (name, columns, expected))

same = unittest.TestCase().assertEqual


def encoded_result(name: str, result: object, values: dict, buffers: dict) -> str:
    """Encode results in the native Rust replay's transport representation."""
    kind = dict(_native.PROTOTYPES)[name][-2]
    numbers = list(vars(result).values()) if hasattr(result, "__dict__") else [result]
    raw_count = {"*v": 1, "*U": 2, "*B": 2, "*I": 2}.get(kind, 0)
    if kind in ("*U", "*I"):
        result = cast("int", result)
        numbers = [(result >> 64) & ((1 << 64) - 1), result & ((1 << 64) - 1)]
    if name == "rm_generator":
        result = cast("int", result)
        numbers, raw_count = buffers["rows"][:result], result
    elif "out" in buffers:
        raw_count = 0
        length = result
        if name in ("rs_encode", "rs_decode", "rs_decode_erasures"):
            length = values["n"]
        elif name == "rs_syndromes":
            length = values["n"] - values["k"]
        elif name in ("weight_distribution", "macwilliams"):
            length, raw_count = values["n"] + 1, values["n"] + 1
        numbers = buffers["out"][:length]
        if name in ("rs_decode", "rs_decode_erasures"):
            numbers = [result, *numbers]
        if "factor" in name:
            numbers = [v for f in numbers for v in (f.multiplicity, f.len, *f.coeffs[: f.len])]
    return (
        ",".join(
            f"{int(v):016x}" if i < raw_count else struct.pack(">d", float(v)).hex()
            for i, v in enumerate(cast("list[int | float]", numbers))
        )
        or "-"
    )


@pytest.mark.parametrize(("name", "row", "expected"), ROWS + list(EDGES.values()))
def test_core_bits(name: str, row: list[str], expected: str) -> None:
    """Given two valid inputs per function, calls reproduce native Rust bits."""
    values = {k: ast.literal_eval(v) for pair in row[2].split(";") for k, v in [pair.split("=")]}
    values["field"] = values.get("p")
    function = getattr(api, name)
    buffers = {
        key: [None] * 129
        for key in ("out", "rows")
        if key in inspect.signature(function).parameters
    }
    values.update(buffers)
    result = function(**{p: values[p] for p in inspect.signature(function).parameters})
    same(encoded_result(name, result, values, buffers), expected)


@pytest.mark.parametrize(
    ("name", "args"),
    [
        ("hamming_encode", (1, 0)),
        ("is_irreducible", (4, [1, 1])),
        ("rm_dimension", (0, 0)),
        ("rs_generator", (4, 3, 1, 1, [])),
        ("rs_decode", (4, 3, 1, 1, [0, 0, 0], [])),
        ("squarefree_factorization", (4, [1, 1], [])),
        ("factor", (4, [1, 1], [])),
        ("weight_distribution", (4, 1, 1, [1], [])),
    ],
)
def test_errors(name: str, args: tuple, monkeypatch: pytest.MonkeyPatch) -> None:
    """Given an invalid module input, exceptions retain this call's C detail."""
    observed = []

    def capture(code: int, detail: _native.ErrorDetail) -> None:
        position = (code >> 8) - 1 if code >> 8 else None
        observed.extend((code, detail.field.decode(), detail.reason.decode(), position))
        _errors.check(code, detail)

    monkeypatch.setattr(_functions, "check", capture)
    with pytest.raises(api.InvalidInputError) as caught:
        getattr(api, name)(*args)
    error = caught.value
    same((error.status, error.name, error.reason, error.position), tuple(observed))
    same(error.kind_name, "invalid_input")


def test_surface() -> None:
    """Given the part-two surface, all functions have two cases and matching stubs."""
    same(sorted(r[0] for r in ROWS), sorted(PART2 * VALID_CASES))
    tree = ast.parse((ROOT / "python/pyrmathfinitefieldscodes/__init__.pyi").read_text())
    signatures = {
        n.name: [a.arg for a in n.args.args] for n in tree.body if isinstance(n, ast.FunctionDef)
    }
    for name in PART2:
        same(list(inspect.signature(getattr(api, name)).parameters), signatures[name])


@pytest.mark.parametrize(
    ("name", "args"),
    [
        ("first_irreducible", (2, 2)),
        ("rm_generator", (1, 2)),
        ("factor", (2, [0, 1])),
        ("rs_generator", (7, 6, 2, 3)),
    ],
)
def test_small_buffer(name: str, args: tuple) -> None:
    """Given insufficient capacity, the native error preserves the caller's buffer."""
    output = []
    with pytest.raises(api.BufferTooSmallError) as caught:
        getattr(api, name)(*args, output)
    error = caught.value
    same(output, [])
    same(error.name, "rows" if name == "rm_generator" else "out")
    same((vars(error)["expected"] > 0, bool(error.reason)), (True, True))


@pytest.mark.parametrize("value", [-(1 << 31) - 1, 1 << 31, 1.5])
def test_soft_conversion(value: object) -> None:
    """Given a sample outside signed i32, conversion rejects it before ctypes wraps."""
    with pytest.raises(ValueError, match="must fit C type i"):
        # Deliberately pass invalid runtime samples through the integer-only API.
        api.rm1_decode_soft(1, [cast("int", value), 0])


@pytest.mark.parametrize("value", [-1, 1 << 64])
def test_unsigned_conversion(value: int) -> None:
    """Given a word outside u64, conversion rejects it before ctypes wraps."""
    with pytest.raises(ValueError, match="must fit C type v"):
        api.hamming_decode(3, value)


def test_factor_copy() -> None:
    """Given factor output, records own immutable padded coefficient tuples."""
    output: list[api.Factor | None] = [None] * 4
    polynomial = [0, 1]
    length = api.factor(2, polynomial, output)
    record = cast("api.Factor", output[0])
    same(length, 1)
    same(type(record), api.Factor)
    same(type(record.coeffs), tuple)
    same(len(record.coeffs), 65)
    same(record.coeffs[record.len :], (0,) * (65 - record.len))
    same(output[1:], [api.Factor(0, 0, (0,) * 65)] * 3)
    api.factor(3, [1, 1], output)
    same(record.coeffs[: record.len], tuple(polynomial))
