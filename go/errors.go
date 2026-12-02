package finitefieldscodes

import (
	"errors"
	"fmt"
)

// Error categories match the Rust Error variants.
var (
	ErrInvalidInput    = errors.New("invalid input")
	ErrBufferTooSmall  = errors.New("output buffer too small")
	ErrNoInverse       = errors.New("no inverse")
	ErrNoValue         = errors.New("no value")
	ErrOverflow        = errors.New("overflow")
	ErrDecodingFailure = errors.New("no codeword within the correction radius")
)

// InvalidInputError identifies an invalid argument and its reason.
type (
	InvalidInputError struct{ Name, Reason string }
	// BufferTooSmallError identifies an output slice and its required length.
	BufferTooSmallError struct {
		Name   string
		Needed int
	}
	// NoInverseError reports an element or polynomial without an inverse.
	NoInverseError struct{}
	// NoValueError reports a quantity undefined for valid inputs.
	NoValueError struct{ Reason string }
	// OverflowError reports an exact result or intermediate outside its integer range.
	OverflowError struct{ Reason string }
	// DecodingFailureError reports no codeword within the correction radius.
	DecodingFailureError struct{}
)

func (e *InvalidInputError) Error() string {
	return fmt.Sprintf("invalid input %s: %s", e.Name, e.Reason)
}

func (e *BufferTooSmallError) Error() string {
	return fmt.Sprintf("output %s is too short: %d entries needed", e.Name, e.Needed)
}
func (*NoInverseError) Error() string       { return "no inverse" }
func (e *NoValueError) Error() string       { return "no value: " + e.Reason }
func (e *OverflowError) Error() string      { return "overflow: " + e.Reason }
func (*DecodingFailureError) Error() string { return "no codeword within the correction radius" }

// Is reports whether target is the corresponding sentinel.
func (*InvalidInputError) Is(target error) bool { return target == ErrInvalidInput }

// Is reports whether target is the corresponding sentinel.
func (*BufferTooSmallError) Is(target error) bool { return target == ErrBufferTooSmall }

// Is reports whether target is the corresponding sentinel.
func (*NoInverseError) Is(target error) bool { return target == ErrNoInverse }

// Is reports whether target is the corresponding sentinel.
func (*NoValueError) Is(target error) bool { return target == ErrNoValue }

// Is reports whether target is the corresponding sentinel.
func (*OverflowError) Is(target error) bool { return target == ErrOverflow }

// Is reports whether target is the corresponding sentinel.
func (*DecodingFailureError) Is(target error) bool { return target == ErrDecodingFailure }
