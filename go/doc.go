// Package finitefieldscodes calculates in finite fields and with error-correcting codes.
//
// It is a port of the Rust crate ricemath-finite-fields-codes. The package is pure Go.
// It uses the standard library only. It needs no cgo and no other module.
//
// # What it calculates
//
// The package has prime fields ([Fp]) and extension fields ([ExtField]).
// It has polynomials over GF(p), irreducibility tests and factoring.
// It has Hamming, Reed-Muller, Reed-Solomon and binary BCH codes.
// It has weight distributions, the MacWilliams identity and code bounds.
//
// # Types
//
// The types are [Fp], [ExtField], [Factor] and [BinaryDecoded].
// Polynomial coefficients are lowest degree first.
// All values are exact integers. There are no floats and no tolerances.
//
// # Errors
//
// A function that can reject its input returns an error.
// The errors are typed. Use [errors.Is] with a sentinel such as [ErrInvalidInput].
// Use [errors.As] with a type such as [InvalidInputError] to read the details.
//
// # Examples
//
// See the examples of this package in example_test.go and the files
// README.md and INSTALL.md in the module folder.
package finitefieldscodes
