#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the transform fixtures, ntt, intt and convolve_mod replay to the fixture result."""

import re
from pathlib import Path

import pyrmathfinitefieldscodes as api
import pytest

DATA = Path(__file__).resolve().parents[2] / "tests/data/ntt.tsv"
ROWS = [
    line.split("\t") for line in DATA.read_text().splitlines() if line and not line.startswith("#")
][1:]


def squash(text: str) -> str:
    """Keep the letters of an error kind in lower case."""
    return re.sub("[^a-z]", "", text.lower())


def parse(text: str) -> dict[str, list[int] | int]:
    """Read `k=v;k=[a,b]` fixture arguments."""
    pairs = (part.split("=", 1) for part in text.split(";"))
    return {
        k: [int(x) for x in v[1:-1].split(",") if x] if v.startswith("[") else int(v)
        for k, v in pairs
    }


def call(name: str, a: dict) -> list[int]:
    """Run one function with output buffers of the size that its page states."""
    if name == "convolve_mod":
        size = 1 << max(0, len(a["a"]) + len(a["b"]) - 2).bit_length()
        out, scratch = [0] * size, [0] * size
        count = api.convolve_mod(a["p"], a["a"], a["b"], out, scratch)
    else:
        out = [0] * len(a["data"])
        count = getattr(api, name)(a["p"], a["data"], a["root"], out)
    return out[:count]


@pytest.mark.parametrize("row", ROWS, ids=lambda r: f"{r[0]}-{r[1]}")
def test_ntt_fixture_row(row: list[str]) -> None:
    """Each row gives the fixture result, or an error of the fixture kind."""
    name = row[0].removeprefix("ntt::")
    args = parse(row[2])
    if row[3] != "-":
        with pytest.raises(api.FiniteFieldsCodesError) as caught:
            call(name, args)
        if squash(caught.value.kind_name) != squash(row[3].split(":")[0]):
            pytest.fail(f"error kind {caught.value.kind_name}")
        return
    text = "out=[" + ",".join(map(str, call(name, args))) + "]"
    if text != row[4]:
        pytest.fail(f"got {text}, want {row[4]}")


def test_ntt_root_has_exact_order() -> None:
    """Given p = 17 and n = 4, when ntt_root runs, then root^n is 1 and root^(n/2) is not."""
    root = api.ntt_root(17, 4)
    if pow(root, 4, 17) != 1 or pow(root, 2, 17) == 1:
        pytest.fail(f"root {root} has the wrong order")
    with pytest.raises(api.FiniteFieldsCodesError):
        api.ntt_root(17, 3)


def test_convolve_cyclic_mod_wraps() -> None:
    """Given two length-4 sequences, when convolved, then each slot sums the wrapped products."""
    p, a, b = 17, [1, 2, 3, 4], [5, 6, 7, 8]
    out, scratch = [0] * 4, [0] * 4
    count = api.convolve_cyclic_mod(p, a, b, out, scratch)
    want = [sum(a[i] * b[(k - i) % 4] for i in range(4)) % p for k in range(4)]
    if count != len(a) or out != want:
        pytest.fail(f"got {out}, want {want}")
