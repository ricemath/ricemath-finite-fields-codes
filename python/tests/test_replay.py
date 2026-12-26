#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Replay every native fixture call with identical transport bits and error fields."""

import importlib.machinery
import inspect
import os
import struct
import unittest
from collections.abc import Sequence
from dataclasses import dataclass
from pathlib import Path
from typing import cast

import pyrmathfinitefieldscodes as api
import pytest

same = unittest.TestCase().assertEqual
MASK = (1 << 64) - 1
MAX_DIFFERENCES = 10
# Call-number order from wasm/src/lib.rs. A :q or ...q slot is raw u64;
# other slots are numeric f64 (including signed soft samples). # names list lengths.
LAYOUTS = """is_prime:n
rs_generator:field n k alpha
rs_encode:field n k alpha message...
rs_syndromes:field n k alpha word...
rs_decode:field n k alpha word...
rs_decode_erasures:field n k alpha #word word... erasures...
squarefree_factorization:field f...
distinct_degree_factorization:field f...
equal_degree_factorization:field d f...
factor:field f...
weight_distribution:field n k generator...
krawtchouk:q n j x
macwilliams:q n k a...q
poly_degree:a...
poly_add:field #a a... b...
poly_sub:field #a a... b...
poly_mul:field #a a... b...
poly_rem:field #a a... b...
poly_gcd:field #a a... b...
poly_monic:field a...
poly_derivative:field a...
poly_scale:field c a...
poly_div_rem:field #a a... b...
poly_eval:field x a...
poly_mul_mod:field #a #b a... b... m...
poly_pow_mod:field #a e:q a... m...
bch_generator:m prim t
bch_dimension:m prim t
bch_encode:m prim t message:q
bch_syndromes:m prim t word:q
qr_generators:n
cyclic_encode:n g:q message:q
bch_decode:m prim t word:q
sphere_volume:q n r
singleton_bound:q n d
hamming_bound:q n d
gilbert_varshamov_bound:q n d
plotkin_bound:n d
griesmer_length:q k d:q
hamming_encode:r message:q
hamming_syndrome:r word:q
hamming_decode:r word:q
extended_hamming_encode:r message:q
extended_hamming_decode:r word:q
is_irreducible:field f...
order_of_x:field f...
is_primitive:field f...
first_irreducible:field m
first_primitive:field m
count_irreducible:field m
count_primitive:field m
rm_dimension:r m
rm_generator:r m
rm_encode:r m message:q
rm_decode:r m word:q
rm1_decode_ml:m word:q
rm1_decode_soft:m soft...s"""
CALLS = {
    name: (getattr(api, name), layout.split())
    for line in LAYOUTS.splitlines()
    for name, layout in [line.split(":", 1)]
}
NAMES = tuple(CALLS)


@dataclass(frozen=True)
class Row:
    """One native call with its expected raw transport result and diagnostic."""

    number: int
    case: str
    args: tuple[int, ...]
    results: tuple[int, ...]
    status: int
    field: str


def hex_slots(text: str) -> tuple[int, ...]:
    """Decode hex slots without converting raw word patterns through floats."""
    return () if text == "-" else tuple(int(slot, 16) for slot in text.split(","))


def decode_line(line: str) -> Row:
    """Decode an R line; exported for the later concurrent replay test."""
    kind, number, case, args, results, status, field = line.split("\t")
    same(kind, "R")
    return Row(int(number), case, hex_slots(args), hex_slots(results), int(status), field)


def read_rows() -> tuple[list[Row], int]:
    """Require the gate's native results and parse the terminal row count."""
    path = os.environ.get("RICEMATH_FINITE_FIELDS_CODES_RESULTS")
    if not path:
        pytest.fail("RICEMATH_FINITE_FIELDS_CODES_RESULTS must name the native fixture results")
    *lines, end = Path(path).read_text().splitlines()
    marker, count = end.split()
    same(marker, "END")
    return [decode_line(line) for line in lines], int(count)


def numeric(bits: int) -> int:
    """Decode an integer stored numerically in an f64 transport slot."""
    value = struct.unpack(">d", bits.to_bytes(8, "big"))[0]
    same(int(value), value)
    return int(value)


def arguments(layout: Sequence[str], slots: tuple[int, ...]) -> dict:
    """Recover scalar arguments and list boundaries from a function's layout."""
    values, lengths, offset = {}, {}, 0
    for token in layout:
        if token.startswith("#"):
            lengths[token[1:]] = numeric(slots[offset])
            offset += 1
        elif "..." in token:
            name, kind = token.split("...")
            count = lengths.get(name, len(slots) - offset)
            tail = slots[offset : offset + count]
            same(len(tail), count)
            values[name] = list(tail) if kind == "q" else [numeric(b) for b in tail]
            offset += count
        else:
            name, _, kind = token.partition(":")
            values[name] = slots[offset] if kind == "q" else numeric(slots[offset])
            offset += 1
    same(offset, len(slots))
    return values


def transport(numbers: list[int], raw_count: int = 0) -> tuple[int, ...]:
    """Encode numeric slots and leading raw u64 patterns exactly as Rust emits."""
    return tuple(
        (value & MASK)
        if index < raw_count
        else int.from_bytes(struct.pack(">d", float(value)), "big")
        for index, value in enumerate(numbers)
    )


def scalar_result(name: str, result: object) -> tuple[int, ...]:
    """Encode scalar, optional, wide-integer and record return values."""
    if name == "poly_degree":
        return transport([cast("int", result or 0), int(result is not None)])
    if isinstance(result, (api.BinaryDecoded, api.QrGenerators)):
        return transport(list(vars(result).values()), 2)
    value = cast("int", result)
    if name in {
        "sphere_volume",
        "singleton_bound",
        "hamming_bound",
        "gilbert_varshamov_bound",
        "plotkin_bound",
        "count_irreducible",
        "krawtchouk",
    }:
        return transport([value >> 64, value & MASK], 2)
    raw = name in {
        "bch_generator",
        "bch_encode",
        "cyclic_encode",
        "hamming_encode",
        "extended_hamming_encode",
        "order_of_x",
        "griesmer_length",
        "count_primitive",
        "rm_encode",
    }
    return transport([value], int(raw))


def buffer_result(name: str, result: object, values: dict, buffers: dict) -> tuple[int, ...]:
    """Encode only the written buffer elements, retaining decoder error counts."""
    if name == "poly_div_rem":
        qn, rn = cast("tuple[int, int]", result)
        return transport([qn, *buffers["q"][:qn], *buffers["r"][:rn]])
    if name == "rm_generator":
        return transport(buffers["rows"][:result], cast("int", result))
    length = {
        "rs_encode": values.get("n"),
        "rs_decode": values.get("n"),
        "rs_decode_erasures": values.get("n"),
        "rs_syndromes": values.get("n", 0) - values.get("k", 0),
        "bch_syndromes": 2 * values.get("t", 0),
        "weight_distribution": values.get("n", 0) + 1,
        "macwilliams": values.get("n", 0) + 1,
    }.get(name, result)
    numbers = buffers["out"][:length]
    if "factor" in name:
        return transport([v for f in numbers for v in (f.multiplicity, f.len, *f.coeffs[: f.len])])
    if name in {"rs_decode", "rs_decode_erasures"}:
        numbers = [result, *numbers]
    return transport(numbers, len(numbers) if name in {"weight_distribution", "macwilliams"} else 0)


def compare_call(row: Row) -> None:
    """Replay one call with local buffers; reusable by concurrent replay tests."""
    name = NAMES[row.number]
    function, layout = CALLS[name]
    values = arguments(layout, row.args)
    # Match Rust's scratch capacities, including its 64-entry factor buffer.
    parameters = inspect.signature(function).parameters
    buffers = {
        key: [0] * (64 if "factor" in name else 65 if key == "rows" else 129)
        for key in ("out", "q", "r", "rows")
        if key in parameters and key not in values
    }
    try:
        result = function(**(values | buffers))
    except api.FiniteFieldsCodesError as error:
        got = (error.status, (), error.name or "-")
    else:
        encoded = (
            buffer_result(name, result, values, buffers) if buffers else scalar_result(name, result)
        )
        got = (0, encoded, "-")
    same(got, (row.status, row.results, row.field))


def test_fixture_rows_replay() -> None:
    """Given native rows, when replayed, then every result and diagnostic agrees."""
    rows, _ = read_rows()
    differences = []
    for row in rows:
        try:
            compare_call(row)
        except (AssertionError, ValueError, TypeError, IndexError) as error:
            if len(differences) < MAX_DIFFERENCES:
                differences.append(f"function {row.number} [{row.case}]: {error}")
    if differences:
        pytest.fail("\n".join(differences))


def test_every_function_covered() -> None:
    """Given native rows, when counted, then all functions and END are covered."""
    rows, count = read_rows()
    same(len(rows), count)
    same({row.number for row in rows}, set(range(len(CALLS))))
    skipped = {"ntt", "intt", "convolve_mod", "convolve_cyclic_mod", "ntt_root"}
    gf2m = {name for name in api.__all__ if name.startswith(("gf2m_", "rs2m_"))}
    same(set(CALLS), set(api.__all__) - skipped - gf2m)


def test_results_variable_required(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given no results variable, when reading, then fail and name the variable."""
    monkeypatch.delenv("RICEMATH_FINITE_FIELDS_CODES_RESULTS", raising=False)
    with pytest.raises(pytest.fail.Exception, match="RICEMATH_FINITE_FIELDS_CODES_RESULTS"):
        read_rows()


def test_backend_is_the_expected_one() -> None:
    """Given PYRMATHFINITEFIELDSCODES_BACKEND, when the package loads, then it serves calls.

    For "pyo3" every public function must come from the compiled `_native_pyo3` extension module.
    """
    expected = os.environ.get("PYRMATHFINITEFIELDSCODES_BACKEND")
    if expected is None:
        pytest.skip("PYRMATHFINITEFIELDSCODES_BACKEND is not set")
    same(api.BACKEND, expected)
    if expected == "pyo3":
        native = importlib.import_module("pyrmathfinitefieldscodes._native_pyo3")
        loader = native.__spec__.loader if native.__spec__ else None
        same(type(loader), importlib.machinery.ExtensionFileLoader)
        for name in api.__all__:
            if name.startswith(("gf2m_", "rs2m_")):
                continue  # served by the C library through ctypes, tested in test_gf2m_replay.py
            same(getattr(api, name), getattr(native, name))
