#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Print the same lines as capi/examples/example.c, through the Python package."""

import sys

import ricemath_finite_fields_codes as api


def line(text: str) -> None:
    """Write one output line."""
    sys.stdout.write(text + "\n")


def main() -> int:
    """Run the calls of the C example and print each result and the error."""
    line(f"is_prime(17) = {int(api.is_prime(17))}")
    line(f"poly_eval([1,2,3], 2, GF(5)) = {api.poly_eval(5, [1, 2, 3], 2)}")
    line(f"hamming_encode(3, 5) = {api.hamming_encode(3, 5)}")
    line(f"rm_dimension(1, 3) = {api.rm_dimension(1, 3)}")
    line(f"griesmer_length(2, 3, 4) = {api.griesmer_length(2, 3, 4)}")
    try:
        api.hamming_encode(1, 0)
    except api.FiniteFieldsCodesError as error:
        line(
            f"error: code={error.status} kind={int(error.kind)} name={error.kind_name}"
            f" position={error.position} field={error.name} reason={error.reason}",
        )
        return 0
    return 1


sys.exit(main())
