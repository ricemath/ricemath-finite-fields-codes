package finitefieldscodes

import "math/big"

func boundInputs(q, n, d uint32) error {
	if q < 2 {
		return &InvalidInputError{Name: "q", Reason: "must be at least 2"}
	}
	if n == 0 {
		return &InvalidInputError{Name: "n", Reason: "must be at least 1"}
	}
	if d == 0 || d > n {
		return &InvalidInputError{Name: "d", Reason: "must be in 1..=n"}
	}
	return nil
}

func boundPower(q, n uint32) (*big.Int, error) {
	v, base := big.NewInt(1), new(big.Int).SetUint64(uint64(q))
	for i := uint32(0); i < n; i++ {
		v.Mul(v, base)
		if v.BitLen() > 128 {
			return nil, &OverflowError{Reason: "bound"}
		}
	}
	return v, nil
}

// SphereVolume returns sum C(n,i)*(q-1)^i for i=0..r, in words, limited to uint128.
// Errors: InvalidInputError for q<2 or r>n; OverflowError for a term or sum above uint128.
func SphereVolume(q, n, r uint32) (*big.Int, error) {
	if q < 2 {
		return nil, &InvalidInputError{Name: "q", Reason: "must be at least 2"}
	}
	if r > n {
		return nil, &InvalidInputError{Name: "r", Reason: "must be at most n"}
	}
	choose, power, sum := big.NewInt(1), big.NewInt(1), big.NewInt(1)
	for i := uint32(1); i <= r; i++ {
		divisor := new(big.Int).SetUint64(uint64(i))
		common := new(big.Int).GCD(nil, nil, choose, divisor)
		choose.Quo(choose, common)
		divisor.Quo(divisor, common)
		numerator := new(big.Int).SetUint64(uint64(n - i + 1))
		numerator.Quo(numerator, divisor)
		choose.Mul(choose, numerator)
		power.Mul(power, new(big.Int).SetUint64(uint64(q-1)))
		term := new(big.Int).Mul(choose, power)
		sum.Add(sum, term)
		if choose.BitLen() > 128 || power.BitLen() > 128 || term.BitLen() > 128 || sum.BitLen() > 128 {
			return nil, &OverflowError{Reason: "sphere volume"}
		}
	}
	return sum, nil
}

// SingletonBound returns q^(n-d+1), an upper bound in words limited to uint128.
// Errors: InvalidInputError for q, n, then d; OverflowError when the bound exceeds uint128.
func SingletonBound(q, n, d uint32) (*big.Int, error) {
	if e := boundInputs(q, n, d); e != nil {
		return nil, e
	}
	return boundPower(q, n-d+1)
}

func sphereBound(q, n, d uint32, lower bool) (*big.Int, error) {
	if e := boundInputs(q, n, d); e != nil {
		return nil, e
	}
	words, e := boundPower(q, n)
	if e != nil {
		return nil, e
	}
	r := (d - 1) / 2
	if lower {
		r = d - 1
	}
	volume, e := SphereVolume(q, n, r)
	if e != nil {
		return nil, e
	}
	remainder := new(big.Int)
	words.QuoRem(words, volume, remainder)
	if lower && remainder.Sign() != 0 {
		words.Add(words, big.NewInt(1))
	}
	return words, nil
}

// HammingBound returns floor(q^n/V(q,n,(d-1)/2)), in words limited to uint128.
// Errors: InvalidInputError for q, n, then d; OverflowError for q^n or the sphere volume.
func HammingBound(q, n, d uint32) (*big.Int, error) { return sphereBound(q, n, d, false) }

// GilbertVarshamovBound returns ceil(q^n/V(q,n,d-1)), in words limited to uint128.
// Errors: InvalidInputError for q, n, then d; OverflowError for q^n or the sphere volume.
func GilbertVarshamovBound(q, n, d uint32) (*big.Int, error) { return sphereBound(q, n, d, true) }

// PlotkinBound returns 2*floor(d/(2d-n)) for even d, or its odd-distance variant, in words.
// At equality it returns 4d (even) or 4d+4 (odd); errors: InvalidInputError for n/d, OverflowError, NoValueError.
func PlotkinBound(n, d uint32) (*big.Int, error) {
	if e := boundInputs(2, n, d); e != nil {
		return nil, e
	}
	if d%2 == 0 && d > ^uint32(0)/2 {
		return nil, &OverflowError{Reason: "bound"}
	}
	distance, length := uint64(d), uint64(n)
	threshold, numerator := 2*distance, distance
	if d%2 != 0 {
		threshold++
		numerator++
	}
	switch {
	case length < threshold:
		return new(big.Int).SetUint64(2 * (numerator / (threshold - length))), nil
	case length == threshold:
		return new(big.Int).SetUint64(4 * numerator), nil
	default:
		return nil, &NoValueError{Reason: "Plotkin bound condition does not hold"}
	}
}

// GriesmerLength returns sum ceil(d/q^i), i=0..k-1, in symbols.
// Errors: InvalidInputError for q<2, k=0, then d=0; OverflowError when length exceeds uint64.
func GriesmerLength(q, k uint32, d uint64) (uint64, error) {
	if q < 2 {
		return 0, &InvalidInputError{Name: "q", Reason: "must be at least 2"}
	}
	if k == 0 {
		return 0, &InvalidInputError{Name: "k", Reason: "must be at least 1"}
	}
	if d == 0 {
		return 0, &InvalidInputError{Name: "d", Reason: "must be at least 1"}
	}
	var total uint64
	for i := uint32(0); i < k; i++ {
		if total > ^uint64(0)-d {
			return 0, &OverflowError{Reason: "length"}
		}
		total += d
		d = d/uint64(q) + uint64(boolBit(d%uint64(q) != 0))
	}
	return total, nil
}

func boolBit(v bool) uint32 {
	if v {
		return 1
	}
	return 0
}
