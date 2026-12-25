# Copyright (c) 2026 Kevin J. Rice
"""Given the transform fixtures, ntt, intt and convolve_mod replay to the fixture result."""

import re
import unittest
from pathlib import Path

import pyrmathfinitefieldscodes as api

DATA = Path(__file__).resolve().parents[2] / "tests/data/ntt.tsv"
ROWS = [
    line.split("\t")
    for line in DATA.read_text().splitlines()
    if line and not line.startswith("#")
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


class NttReplay(unittest.TestCase):
    """Replay every row of the transform fixture."""

    def test_ntt_fixture_rows(self) -> None:
        """Each row gives the fixture result, or an error of the fixture kind."""
        for row in ROWS:
            with self.subTest(row=f"{row[0]}-{row[1]}"):
                name = row[0].removeprefix("ntt::")
                args = parse(row[2])
                if row[3] != "-":
                    with self.assertRaises(api.FiniteFieldsCodesError) as caught:
                        call(name, args)
                    self.assertEqual(
                        squash(caught.exception.kind_name), squash(row[3].split(":")[0])
                    )
                else:
                    text = "out=[" + ",".join(map(str, call(name, args))) + "]"
                    self.assertEqual(text, row[4])


if __name__ == "__main__":
    unittest.main()
