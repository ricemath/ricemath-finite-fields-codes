"""Generate RM(1,m) ML rows, comparing integer Hadamard and exhaustive scoring."""

from __future__ import annotations

import argparse
import importlib.util
import platform
from itertools import starmap
from pathlib import Path

# Load the existing route S encoder even when Python runs in isolated mode.
spec = importlib.util.spec_from_file_location("brute", Path(__file__).with_name("brute.py"))
assert spec is not None
assert spec.loader is not None
brute = importlib.util.module_from_spec(spec)
spec.loader.exec_module(brute)


def transformed(m: int, soft: list[int]) -> tuple[int, int]:
    """Route O: butterfly transform, then signed correlations and integer ties."""
    scores = soft.copy()
    for p in range(m):
        half = 1 << p
        for start in range(0, len(scores), 2 * half):
            for j in range(start, start + half):
                a, b = scores[j], scores[j + half]
                scores[j], scores[j + half] = a + b, a - b
    # Build coordinate masks rather than calling the route S evaluator.
    rows = [sum(1 << j for j in range(1 << m) if j & (1 << i)) for i in range(m)]
    candidates = []
    for u, score in enumerate(scores):
        word = 0
        for i, row in enumerate(rows):
            if u & (1 << i):
                word ^= row
        for constant in (0, 1):
            c = word ^ (((1 << (1 << m)) - 1) if constant else 0)
            candidates.append((-score if constant == 0 else score, c, (u << 1) | constant))
    _, c, message = min(candidates)
    return c, message


def exhaustive(m: int, soft: list[int]) -> tuple[int, int]:
    """Route S: enumerate every message and sum its coordinate scores directly."""
    candidates = []
    for message in range(1 << (m + 1)):
        c = brute.rm_encode(1, m, message)
        score = sum(value * (1 if c & (1 << j) == 0 else -1)
                    for j, value in enumerate(soft))
        candidates.append((-score, c, message))
    _, c, message = min(candidates)
    return c, message


def row(m: int, data: int | list[int], case: str) -> str:
    """Validate inputs and require identical independent results before emitting a row."""
    function = "rm1_decode_ml" if isinstance(data, int) else "rm1_decode_soft"
    argument = f"word={data}" if isinstance(data, int) else f"soft=[{','.join(map(str, data))}]"
    error = "-"
    if not 1 <= m <= 6:
        error = "InvalidInput:m"
    elif isinstance(data, int) and data >= 1 << (1 << m):
        error = "InvalidInput:word"
    elif isinstance(data, list) and (len(data) != 1 << m or any(abs(x) > 1 << 20 for x in data)):
        error = "InvalidInput:soft"
    out, routes = "-", "O"
    if error == "-":
        soft = [1 - 2 * (data >> j & 1) for j in range(1 << m)] if isinstance(data, int) else data
        c, message = transformed(m, soft)
        assert (c, message) == exhaustive(m, soft), (m, data)
        word = data if isinstance(data, int) else sum((x < 0) << j for j, x in enumerate(soft))
        out = f"codeword={c};message={message};errors={(c ^ word).bit_count()}"
        routes = "O,S"
    return f"reed_muller::{function}\t{case}\tm={m};{argument}\t{error}\t{out}\t{routes}"


def main() -> None:
    """Write reproducible rows with explicit generator, Python and date metadata."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    lines = [(f"# generator: tools/oracle/gen_rm1_ml.py; python: {platform.python_version()}; "
             f"date: {args.date}"), "function\tcase\targs\terror\tout\troutes"]
    for m in range(1, 7):
        n = 1 << m
        # Deterministic pseudorandom coordinates, without a shared oracle implementation.
        random_word = sum((((j * 37 + m * 11) ^ (j * j >> 1)).bit_count() % 2) << j
                          for j in range(n))
        lines.extend(row(m, data, case) for case, data in (
            ("codeword", brute.rm_encode(1, m, (1 << m) + 1)), ("random", random_word),
            ("midpoint", (1 << (1 << max(0, m - 2))) - 1),
            ("zeros", [0] * n), ("soft", [((j * 17 + m) % 23) - 11 for j in range(n)]),
            ("limit", [(-1 if j % 3 else 1) * (1 << 20) for j in range(n)])))
    lines.extend(starmap(row, (
        (0, 0, "bad_m"), (7, 0, "bad_m"), (0, [], "m_before_soft"),
        (7, [], "bad_m"), (1, 4, "high_word"), (5, 1 << 32, "high_word"),
        (1, [], "short"), (1, [0, 0, 0], "long"),
        (1, [1 << 20 | 1, 0], "positive_limit"),
        (1, [-(1 << 20) - 1, 0], "negative_limit"),
        (1, [-(1 << 31), 0], "minimum_i32"))))
    path = Path(__file__).resolve().parents[2] / "tests/data/rm1_ml.tsv"
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
