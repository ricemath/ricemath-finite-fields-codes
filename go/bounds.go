package finitefieldscodes

import "math/big"

func boundInputs(names string, bad ...bool) error {
	reasons := map[byte]string{'q': "must be at least 2", 'n': "must be at least 1", 'k': "must be at least 1", 'D': "must be at least 1", 'd': "must be in 1..=n", 'r': "must be at most n"}
	for i, invalid := range bad {
		if invalid {
			return &InvalidInputError{Name: string(names[i] | 32), Reason: reasons[names[i]]}
		}
	}
	return nil
}

func boundPower(q, n uint32) (*big.Int, error) {
	v := new(big.Int).Exp(new(big.Int).SetUint64(uint64(q)), big.NewInt(int64(min(n, 128))), nil)
	if v.BitLen() > 128 {
		return nil, &OverflowError{Reason: "bound"}
	}
	return v, nil
}

// SphereVolume returns sum C(n,i)*(q-1)^i for i=0..r, in words, limited to uint128. Errors: InvalidInputError for q<2 or r>n; OverflowError for a term or sum above uint128.
func SphereVolume(q, n, r uint32) (*big.Int, error) {
	if e := boundInputs("qr", q < 2, r > n); e != nil {
		return nil, e
	}
	choose, power, sum := big.NewInt(1), big.NewInt(1), big.NewInt(1)
	for i := uint32(1); i <= r; i++ {
		choose.Binomial(int64(n), int64(i))
		power.Mul(power, new(big.Int).SetUint64(uint64(q-1)))
		term := new(big.Int).Mul(choose, power)
		sum.Add(sum, term)
		if sum.BitLen() > 128 {
			return nil, &OverflowError{Reason: "sphere volume"}
		}
	}
	return sum, nil
}

// SingletonBound returns q^(n-d+1), an upper bound in words limited to uint128. Errors: InvalidInputError for q, n, then d; OverflowError when the bound exceeds uint128.
func SingletonBound(q, n, d uint32) (*big.Int, error) { return sphereBound(q, n, d, 's') }

func sphereBound(q, n, d uint32, kind byte) (*big.Int, error) {
	if e := boundInputs("qnd", q < 2, n == 0, d == 0 || d > n); e != nil {
		return nil, e
	}
	if kind == 's' {
		return boundPower(q, n-d+1)
	}
	words, e := boundPower(q, n)
	if e != nil {
		return nil, e
	}
	r := (d - 1) / 2
	if kind == 'g' {
		r = d - 1
	}
	volume, e := SphereVolume(q, n, r)
	if e != nil {
		return nil, e
	}
	remainder := new(big.Int)
	words.QuoRem(words, volume, remainder)
	if kind == 'g' && remainder.Sign() != 0 {
		words.Add(words, big.NewInt(1))
	}
	return words, nil
}

// HammingBound returns floor(q^n/V(q,n,(d-1)/2)), in words limited to uint128. Errors: InvalidInputError for q, n, then d; OverflowError for q^n or the sphere volume.
func HammingBound(q, n, d uint32) (*big.Int, error) { return sphereBound(q, n, d, 'h') }

// GilbertVarshamovBound returns ceil(q^n/V(q,n,d-1)), in words limited to uint128. Errors: InvalidInputError for q, n, then d; OverflowError for q^n or the sphere volume.
func GilbertVarshamovBound(q, n, d uint32) (*big.Int, error) { return sphereBound(q, n, d, 'g') }

// PlotkinBound returns 2*floor(d/(2d-n)) for even d, or its odd-distance variant, in words. At equality it returns 4d (even) or 4d+4 (odd); errors: InvalidInputError for n/d, OverflowError, NoValueError.
func PlotkinBound(n, d uint32) (*big.Int, error) {
	if e := boundInputs("nd", n == 0, d == 0 || d > n); e != nil {
		return nil, e
	}
	if d%2 == 0 && d > ^uint32(0)/2 {
		return nil, &OverflowError{Reason: "bound"}
	}
	distance, length := uint64(d), uint64(n)
	threshold, numerator := 2*distance+uint64(d%2), distance+uint64(d%2)
	switch {
	case length < threshold:
		return new(big.Int).SetUint64(2 * (numerator / (threshold - length))), nil
	case length == threshold:
		return new(big.Int).SetUint64(4 * numerator), nil
	default:
		return nil, &NoValueError{Reason: "Plotkin bound condition does not hold"}
	}
}

// GriesmerLength returns sum ceil(d/q^i), i=0..k-1, in symbols. Errors: InvalidInputError for q<2, k=0, then d=0; OverflowError when length exceeds uint64.
func GriesmerLength(q, k uint32, d uint64) (uint64, error) {
	if e := boundInputs("qkD", q < 2, k == 0, d == 0); e != nil {
		return 0, e
	}
	var total uint64
	for i := uint32(0); i < k; i++ {
		if total > ^uint64(0)-d {
			return 0, &OverflowError{Reason: "length"}
		}
		total += d
		d = (d-1)/uint64(q) + 1
	}
	return total, nil
}
