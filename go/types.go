package finitefieldscodes

// MaxDegree bounds polynomial degree; unitless, no errors.
const (
	MaxDegree = 64
	// MaxLen bounds coefficient count (MaxDegree+1); unitless, no errors.
	MaxLen          = MaxDegree + 1
	maxPrimeFactors = 15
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
	// Codeword and Message hold coordinate bits and encoder input, respectively; unitless, no errors.
	Codeword, Message uint64
	// Errors counts differing coordinates; unitless, no errors.
	Errors uint32
}

func checkRoom[T any](name string, out []T, needed int) error {
	if len(out) < needed {
		return &BufferTooSmallError{Name: name, Needed: needed}
	}
	return nil
}
