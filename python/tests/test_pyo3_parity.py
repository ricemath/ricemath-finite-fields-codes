# Copyright (c) 2026 Kevin J. Rice
# ruff: noqa: INP001  # pytest file of a folder without __init__.py, as the other tests here
"""Given the ctypes layer and the pyo3 module, their public functions agree."""

import array
import ast
import importlib
import importlib.machinery
import importlib.util
import inspect
import os
import re
import sys
from pathlib import Path
from types import ModuleType

import pytest
from pyrmfinitefieldscodes import _functions, _types

NAME = "pyrmfinitefieldscodes._native_pyo3"
DONE = 27  # functions of the modules field, poly, bch, bch_decode and bounds
PYTHON = Path(__file__).resolve().parents[1]
DEFAULT = PYTHON / "pyo3/target/debug/lib_native_pyo3.so"
LIB = Path(os.environ.get("PYRMFINITEFIELDSCODES_PYO3_LIB", str(DEFAULT)))
needs_pyo3 = pytest.mark.skipif(not LIB.is_file(), reason="the pyo3 module is not built")

# (function, arguments); a list argument in an output position is copied for each layer.
CASES = [
    ("is_prime", (97,)),
    ("is_prime", (-1,)),
    ("is_prime", (1 << 32,)),
    ("is_prime", (2.0,)),
    ("poly_degree", ([1, 2, 0],)),
    ("poly_degree", ([],)),
    ("poly_add", (5, [1, 4], [4, 1], [0] * 4)),
    ("poly_add", (4, [1], [1], [0] * 4)),
    ("poly_add", (5, [1, 2], [3], [])),
    ("poly_sub", (7, [1, 2, 3], [1], [0] * 3)),
    ("poly_mul", (5, [1, 1], [1, 4], [0] * 1)),
    ("poly_mul", (5, [1, 1], [1, 4], [0] * 5)),
    ("poly_rem", (5, [1, 2, 3], [0], [0] * 4)),
    ("poly_rem", (5, [1, 2, 3], [1, 1], [0] * 4)),
    ("poly_gcd", (3, [2, 0, 1], [1, 1], [0] * 4)),
    ("poly_monic", (7, [3, 2], [0] * 2)),
    ("poly_derivative", (5, [1, 2, 3], [0] * 3)),
    ("poly_scale", (5, [1, 2], 3, [0] * 2)),
    ("poly_scale", (5, [1, 2], 1 << 32, [0] * 2)),
    ("poly_div_rem", (5, [1, 2, 3], [1, 1], [0] * 3, [0] * 3)),
    ("poly_div_rem", (5, [1, 2, 3], [], [0] * 3, [0] * 3)),
    ("poly_eval", (5, [1, 2, 3], 2)),
    ("poly_eval", (6, [1, 2, 3], 2)),
    ("poly_mul_mod", (5, [1, 2], [3, 4], [1, 0, 1], [0] * 3)),
    ("poly_mul_mod", (5, [1, 2], [3, 4], [], [0] * 3)),
    ("poly_pow_mod", (5, [0, 1], 7, [1, 0, 1], [0] * 3)),
    ("poly_pow_mod", (5, [0, 1], -1, [1, 0, 1], [0] * 3)),
    ("bch_generator", (4, 0b10011, 2)),
    ("bch_generator", (1, 0, 0)),
    ("bch_dimension", (4, 0b10011, 2)),
    ("bch_dimension", (0, 0, 0)),
    ("bch_encode", (4, 0b10011, 2, 0b1011)),
    ("bch_encode", (4, 0b10011, 2, 1 << 64)),
    ("bch_syndromes", (4, 0b10011, 2, 0b101, [0] * 4)),
    ("bch_syndromes", (4, 0b10011, 2, 0b101, [0])),
    ("qr_generators", (7,)),
    ("qr_generators", (8,)),
    ("cyclic_encode", (7, 0b1011, 0b1001)),
    ("cyclic_encode", (0, 0, 0)),
    ("bch_decode", (4, 0b10011, 2, 0b1)),
    ("bch_decode", (0, 0, 0, 0)),
    ("sphere_volume", (2, 7, 1)),
    ("sphere_volume", (0, 7, 1)),
    ("singleton_bound", (2, 7, 3)),
    ("singleton_bound", (2, 7, 9)),
    ("hamming_bound", (2, 7, 3)),
    ("hamming_bound", (1, 7, 3)),
    ("gilbert_varshamov_bound", (2, 7, 3)),
    ("gilbert_varshamov_bound", (2, 0, 0)),
    ("plotkin_bound", (8, 5)),
    ("plotkin_bound", (0, 0)),
    ("griesmer_length", (2, 4, 3)),
    ("griesmer_length", (0, 0, 0)),
]


def expect(condition: object) -> None:
    """Fail the test when the condition is false."""
    if not condition:
        raise AssertionError


def load() -> ModuleType:
    """Import the built extension module under its package name."""
    if NAME in sys.modules:
        return sys.modules[NAME]
    loader = importlib.machinery.ExtensionFileLoader(NAME, str(LIB))
    spec = importlib.util.spec_from_file_location(NAME, str(LIB), loader=loader)
    if spec is None:
        raise ImportError(NAME)
    module = importlib.util.module_from_spec(spec)
    sys.modules[NAME] = module
    loader.exec_module(module)
    return module


def outcome(function: object, args: tuple) -> tuple:
    """Return the result and the arguments after the call, or the error class, text and fields."""
    args = tuple(list(a) if isinstance(a, list) else a for a in args)
    try:
        result = function(*args)
    except Exception as error:  # noqa: BLE001 - every error class is compared
        values = {k: int(v) if k == "kind" else v for k, v in vars(error).items()}
        return ("error", type(error).__name__, str(error), values)
    return ("ok", result, args)


def implemented() -> list[str]:
    """Return the public names that the pyo3 module has."""
    module = load()
    return [name for name in _types.FUNCTIONS if hasattr(module, name)]


@needs_pyo3
def test_signatures_match() -> None:
    """Given both layers, each pyo3 name has the signature of the ctypes function."""
    module = load()
    names = implemented()
    expect(len(names) >= DONE)
    for name in names:
        ours, theirs = (
            inspect.signature(getattr(module, name)),
            inspect.signature(getattr(_functions, name)),
        )
        expect(
            [(p.name, p.kind, p.default) for p in ours.parameters.values()]
            == [(p.name, p.kind, p.default) for p in theirs.parameters.values()],
        )


@needs_pyo3
@pytest.mark.parametrize(("name", "args"), CASES)
def test_same_result_or_error(name: str, args: tuple) -> None:
    """Given the same input, both layers give the same result or the same error and fields."""
    module = load()
    expect(outcome(getattr(module, name), args) == outcome(getattr(_functions, name), args))


@needs_pyo3
def test_cases_raise_errors() -> None:
    """Given the error cases, at least one raises each of several error classes."""
    module = load()
    kinds = {
        outcome(getattr(module, n), a)[1]
        for n, a in CASES
        if outcome(getattr(module, n), a)[0] == "error"
    }
    expect({"InvalidInputError", "BufferTooSmallError", "ValueError"} <= kinds)


BUFFERS = [
    bytes([1, 2, 3]),
    bytearray([1, 2, 3]),
    array.array("I", [1, 2, 3]),
    memoryview(bytes([1, 2, 3])),
    memoryview(array.array("I", [4, 0, 1])),
    b"",
    array.array("d", [1.0, 2.0]),
    array.array("i", [-1, 2]),
]


@needs_pyo3
@pytest.mark.parametrize("buffer", BUFFERS, ids=range(len(BUFFERS)))
def test_buffer_inputs(buffer: object) -> None:
    """Given buffer inputs, the pyo3 results and errors equal the ctypes ones."""
    module = load()
    for name, args in (
        ("poly_degree", (buffer,)),
        ("poly_add", (5, buffer, [1], [0] * 4)),
        ("poly_eval", (5, buffer, 3)),
        ("poly_mul_mod", (5, buffer, buffer, [1, 0, 1], [0] * 3)),
    ):
        expect(outcome(getattr(module, name), args) == outcome(getattr(_functions, name), args))


def test_float_forms() -> None:
    """Given the ctypes layer, no function has f64 or f32 forms, so the pyo3 module needs none."""
    expect(not [n for n in _types.FUNCTIONS if re.search(r"_f(32|64)$", n)])


def test_source_has_no_unsafe_and_no_numpy() -> None:
    """Given python/pyo3, its source has no unsafe and Cargo.toml has no numpy dependency."""
    for path in (PYTHON / "pyo3/src").rglob("*.rs"):
        expect(not re.search(r"\bunsafe\b", path.read_text()))
    expect("numpy" not in (PYTHON / "pyo3/Cargo.toml").read_text())


def reload_package(fake: ModuleType | None) -> ModuleType:
    """Import the package again with the pyo3 module replaced by `fake` (None: absent)."""
    saved = {k: v for k, v in sys.modules.items() if k.startswith("pyrmfinitefieldscodes")}
    try:
        for key in saved:
            if key in ("pyrmfinitefieldscodes", NAME):
                del sys.modules[key]
        sys.modules[NAME] = fake  # None makes the import raise ImportError
        return importlib.import_module("pyrmfinitefieldscodes")
    finally:
        sys.modules.pop(NAME, None)
        sys.modules.update(saved)


def test_backend_pyo3_when_present() -> None:
    """Given a complete pyo3 module, the public functions come from it."""
    real = reload_package(None)
    fake = ModuleType(NAME)
    for name in _types.FUNCTIONS:
        setattr(fake, name, getattr(_functions, name))
    fake.ERRORS = ()
    fake.FiniteFieldsCodesError = real.FiniteFieldsCodesError
    fake.__version__ = "0.0.0"
    marker = object()
    fake.is_prime = marker
    package = reload_package(fake)
    expect(package.BACKEND == "pyo3")
    expect(package.is_prime is marker)


def test_backend_ctypes_when_absent() -> None:
    """Given no pyo3 module, the public functions come from the ctypes layer."""
    package = reload_package(None)
    expect(package.BACKEND == "ctypes")
    for name in _types.FUNCTIONS:
        expect(getattr(package, name) is getattr(_functions, name))


def test_stubs_match_signatures() -> None:
    """Given the .pyi stubs, every public function has a stub with the same parameters."""
    tree = ast.parse((PYTHON / "pyrmfinitefieldscodes/__init__.pyi").read_text())
    stubs = {
        node.name: [a.arg for a in node.args.args]
        for node in tree.body
        if isinstance(node, ast.FunctionDef)
    }
    for name, params in _types.FUNCTIONS.items():
        expect(stubs.get(name) == params.split())
