# Methods: types.rs

## Factor::poly
Calculates: the polynomial of a `Factor` entry as a slice, lowest degree first.
Steps: returns `coeffs[..len]`, or the empty slice when `len` is above `MAX_LEN`. It cannot fail.
Source: definition (accessor).
