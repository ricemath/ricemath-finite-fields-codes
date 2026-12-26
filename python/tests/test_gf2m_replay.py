# Copyright (c) 2026 Kevin J. Rice
# ruff: noqa: S101, PLR2004, PLR0913, PLR0917, FBT001, INP001
"""Given the rs_gf2m reference rows, the GF(2^m) and Reed-Solomon functions replay exactly."""

from pathlib import Path

import pyrmathfinitefieldscodes as api
import pytest

DATA = Path(__file__).resolve().parents[2] / "tests/data/rs_gf2m.tsv"
ROWS = [
    line.split("\t") for line in DATA.read_text().splitlines() if line and not line.startswith("#")
][1:]


def numbers(text: str) -> list[int]:
    """Read a comma list, where `-` is empty."""
    return [] if text == "-" else [int(x) for x in text.split(",")]


def check_row(row: list[str]) -> None:
    """Replay one reference row through the long form and, for m = 8, the byte form."""
    kind, m, poly, root, n, k, x, y, want = row
    m, poly, root, n, k = int(m), int(poly), int(root), int(n), int(k)
    if kind in ("mul", "inv", "pow"):
        a = int(x)
        if kind == "mul":
            got = api.gf2m_mul(m, poly, a, int(y))
            assert api.gf2m_add(m, poly, a, int(y)) == a ^ int(y)
            exp, log = [0] * (1 << m), [0] * (1 << m)
            api.gf2m_fill_tables(m, poly, exp, log)
            assert api.gf2m_mul_tables(m, poly, exp, log, a, int(y)) == int(want)
        else:
            got = (api.gf2m_inv if kind == "inv" else api.gf2m_pow)(
                m,
                poly,
                a,
                *([int(y)] if kind == "pow" else []),
            )
        assert got == int(want)
    elif kind == "gen":
        out = [0] * 300
        count = api.rs2m_generator(m, poly, n - k, root, out)
        assert out[:count] == numbers(want)
    elif kind in ("enc", "syn"):
        out = [0] * 300
        name = "rs2m_encode" if kind == "enc" else "rs2m_syndromes"
        count = getattr(api, name)(m, poly, n, k, root, numbers(x), out)
        assert out[:count] == numbers(want)
        if m == 8:
            got = getattr(api, name + "_bytes")(m, poly, n, k, root, bytes(numbers(x)))
            assert list(got) == numbers(want)
    elif kind == "dec":
        for byte in (False, True) if m == 8 else (False,):
            if want == "FAIL":
                with pytest.raises(ArithmeticError):
                    decode(byte, m, poly, n, k, root, x, y)
            else:
                assert decode(byte, m, poly, n, k, root, x, y) == numbers(want)


def decode(
    byte: bool,
    m: int,
    poly: int,
    n: int,
    k: int,
    root: int,
    x: str,
    y: str,
) -> list[int]:
    """Run the list or byte decoder and return the corrected word."""
    if byte:
        return list(
            api.rs2m_decode_bytes(m, poly, n, k, root, bytes(numbers(x)), numbers(y))[0],
        )
    out = [0] * n
    api.rs2m_decode(m, poly, n, k, root, numbers(x), numbers(y), out)
    return out


def test_every_reference_row() -> None:
    """Each reference row gives the exact fixture result (the primitive check rows are skipped)."""
    rows = [r for r in ROWS if r[0] != "prim"]
    assert len(rows) > 1000
    for row in rows:
        check_row(row)


def test_primitive_rows() -> None:
    """A field polynomial that is not primitive for the field gives the row result."""
    for kind, m, poly, *_, want in ROWS:
        if kind == "prim":
            try:
                api.gf2m_mul(int(m), int(poly), 1, 1)
                got = 1
            except ValueError:
                got = 0
            assert got == int(want)


def test_one_corrected_error_is_counted() -> None:
    """Given a word with one wrong byte, when decoded, then one error is counted."""
    word = bytearray(api.rs2m_encode_bytes(8, 285, 255, 239, 0, bytes(range(239))))
    word[3] ^= 0x55
    fixed, errors = api.rs2m_decode_bytes(8, 285, 255, 239, 0, bytes(word), [])
    assert errors == 1
    assert fixed[16:] == bytes(range(239))


@pytest.mark.parametrize(
    "call",
    [
        lambda: api.gf2m_inv(4, 19, 0),
        lambda: api.gf2m_add(1, 19, 1, 1),
        lambda: api.gf2m_mul(4, 19, 16, 1),
        lambda: api.gf2m_pow(4, 19, 1, -1),
        lambda: api.gf2m_fill_tables(4, 19, [0] * 2, [0] * 2),
        lambda: api.gf2m_mul_tables(4, 19, [0] * 15, [0] * 16, 99, 1),
        lambda: api.rs2m_generator(4, 19, 4, 0, [0] * 2),
        lambda: api.rs2m_encode(4, 19, 15, 11, 0, [0] * 10, [0] * 15),
        lambda: api.rs2m_syndromes(4, 19, 15, 11, 0, [0] * 14, [0] * 4),
        lambda: api.rs2m_decode(4, 19, 15, 11, 0, [0] * 15, [20], [0] * 15),
        lambda: api.rs2m_encode_bytes(4, 19, 15, 11, 0, bytes(11)),
        lambda: api.rs2m_syndromes_bytes(4, 19, 15, 11, 0, bytes(15)),
        lambda: api.rs2m_decode_bytes(4, 19, 15, 11, 0, bytes(15), []),
    ],
)
def test_invalid_input_is_an_error(call: object) -> None:
    """Given one invalid input for each function, when it runs, then an error is raised."""
    with pytest.raises((ValueError, ArithmeticError)):
        call()  # type: ignore[operator]
