package finitefieldscodes

// MaxDegree is the maximum input polynomial degree, in coefficients minus one; no errors.
const (
	MaxDegree = 64
	// MaxLen is MaxDegree+1 coefficients per factor; no errors.
	MaxLen = MaxDegree + 1
)

// Factor represents Poly()^Multiplicity, lowest coefficient first; counts are unitless, no errors.
type Factor struct {
	// Multiplicity is the exponent, or the common irreducible degree; no errors.
	Multiplicity uint32
	// Len counts polynomial coefficients; invalid lengths give an empty Poly.
	Len int
	// Coeffs holds MaxLen coefficients, padded with zero; no errors.
	Coeffs [MaxLen]uint32
}

// Poly returns Coeffs[:Len], in field elements; invalid lengths return an empty slice, no errors.
func (f *Factor) Poly() []uint32 {
	if f.Len < 0 || f.Len > MaxLen {
		return f.Coeffs[:0]
	}
	return f.Coeffs[:f.Len]
}

// BinaryDecoded records a corrected binary word, its message, and Hamming distance; no errors.
type BinaryDecoded struct {
	// Codeword stores coordinate i in bit i; unitless, no errors.
	Codeword uint64
	// Message is the encoder input whose image is Codeword; unitless, no errors.
	Message uint64
	// Errors counts differing coordinates; unitless, no errors.
	Errors uint32
}

func checkRoom[T any](name string, out []T, needed int) error {
	if len(out) < needed {
		return &BufferTooSmallError{Name: name, Needed: needed}
	}
	return nil
}
