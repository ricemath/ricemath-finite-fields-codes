# Copyright (c) 2026 Kevin J. Rice
"""Given the pyo3 module, its exception classes equal the classes of the ctypes layer."""

import importlib.machinery
import importlib.util
import os
import sys
from pathlib import Path
from types import ModuleType

import pytest
from pyrmathfinitefieldscodes import _errors, _native

NAME = "pyrmathfinitefieldscodes._native_pyo3"
DEFAULT = Path(__file__).resolve().parents[1] / "target/debug/lib_native_pyo3.so"
VARIANTS = ("InvalidInput", "BufferTooSmall", "NoInverse", "NoValue", "Overflow", "DecodingFailure")


def expect(condition: object) -> None:
    """Fail the test when the condition is false."""
    if not condition:
        raise AssertionError


def load() -> ModuleType:
    """Import the built extension module under its package name."""
    if NAME in sys.modules:
        return sys.modules[NAME]
    path = os.environ.get("PYRMATHFINITEFIELDSCODES_PYO3_LIB", str(DEFAULT))
    loader = importlib.machinery.ExtensionFileLoader(NAME, path)
    spec = importlib.util.spec_from_file_location(NAME, path, loader=loader)
    if spec is None:
        raise ImportError(NAME)
    module = importlib.util.module_from_spec(spec)
    sys.modules[NAME] = module
    loader.exec_module(module)
    return module


def ctypes_error(status: int, name: str, reason: str) -> _errors.FiniteFieldsCodesError:
    """Return the error that the ctypes layer raises for a C status and detail."""
    detail = _native.ErrorDetail(field=name.encode(), reason=reason.encode())
    with pytest.raises(_errors.FiniteFieldsCodesError) as caught:
        _errors.check(status, detail)
    return caught.value


def fields(error: BaseException) -> dict[str, object]:
    """Return the instance fields of an error, with the kind as a plain integer."""
    values = dict(vars(error))
    values["kind"] = int(values["kind"])
    return values


def test_module_imports() -> None:
    """Given the built module, when it is imported, then it imports with no error."""
    module = load()
    expect(module.__name__ == NAME)
    expect(sys.modules[NAME] is module)


@pytest.mark.parametrize("index", range(len(_errors.ERRORS)))
def test_class_matches_ctypes_class(index: int) -> None:
    """Given a ctypes class, the pyo3 class of the same name has its bases and status."""
    module = load()
    ctypes_class = _errors.ERRORS[index]
    pyo3_class = getattr(module, ctypes_class.__name__)
    expect(pyo3_class is module.ERRORS[index])
    expect(pyo3_class.status_kind == index + 1 == _errors.ErrorKind[_errors.KINDS[index]])
    expect(pyo3_class.__module__ == NAME)
    expect(pyo3_class.__doc__ == ctypes_class.__doc__)
    names = [base.__name__ for base in pyo3_class.__bases__]
    expect(names == [base.__name__ for base in ctypes_class.__bases__])
    expect(pyo3_class.__bases__[0] is module.FiniteFieldsCodesError)
    expect(pyo3_class.__bases__[1] is ctypes_class.__bases__[1])
    expect(module.FiniteFieldsCodesError.__bases__ == _errors.FiniteFieldsCodesError.__bases__)
    expect(len(module.ERRORS) == len(_errors.ERRORS))


@pytest.mark.parametrize("kind", range(1, len(_errors.ERRORS) + 1))
@pytest.mark.parametrize("position", [None, 0, 2])
def test_status_raises_ctypes_class_and_fields(kind: int, position: int | None) -> None:
    """Given a C status, the pyo3 error has the ctypes class name, fields and message."""
    module = load()
    status = kind if position is None else kind | (position + 1) << 8
    expected = ctypes_error(status, "p", "not prime")
    with pytest.raises(module.FiniteFieldsCodesError) as caught:
        module.raise_status(status, "p", "not prime")
    expect(type(caught.value).__name__ == type(expected).__name__)
    expect(fields(caught.value) == fields(expected))
    expect(caught.value.position == position)
    expect(str(caught.value) == str(expected))


def test_status_zero_and_unknown() -> None:
    """Given status 0 nothing is raised; given an unknown low byte, a plain ValueError."""
    module = load()
    expect(module.raise_status(0) is None)
    with pytest.raises(ValueError, match="not an error status") as caught:
        module.raise_status(10)
    expect(not isinstance(caught.value, module.FiniteFieldsCodesError))


@pytest.mark.parametrize("variant", VARIANTS)
def test_core_error_maps_to_ctypes_class(variant: str) -> None:
    """Given a core Rust error, the pyo3 class is the class ctypes raises for its C status."""
    module = load()
    status = module.core_error_status(variant)
    with pytest.raises(module.FiniteFieldsCodesError) as caught:
        module.raise_core_error(variant)
    expected = ctypes_error(status, caught.value.name, caught.value.reason)
    expect(type(caught.value).__name__ == type(expected).__name__)
    expect(caught.value.kind_name == expected.kind_name)
    expect(caught.value.status == expected.status == status)


def test_unknown_core_variant() -> None:
    """Given an unknown variant name, a ValueError names it."""
    with pytest.raises(ValueError, match="Bogus"):
        load().core_error_status("Bogus")
