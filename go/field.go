package finitefieldscodes

import (
	"math/bits"
	"sort"
)

// Fp is GF(p), with unitless elements in [0,p); construct with NewFp; no errors on valid fields.
type Fp struct{ p uint32 }

// NewFp constructs GF(p); p is unitless; returns InvalidInputError for a nonprime p.
func NewFp(p uint32) (Fp, error) {
	if !IsPrime(p) {
		return Fp{}, &InvalidInputError{Name: "p", Reason: "must be a prime"}
	}
	return Fp{p: p}, nil
}

// Modulus returns the prime p, unitless; no errors.
func (f Fp) Modulus() uint32 { return f.p }

// Reduce returns a mod p, a unitless field element; no errors.
func (f Fp) Reduce(a uint64) uint32 { return uint32(a % uint64(f.p)) }

// Add returns (a+b) mod p, unitless; no errors.
func (f Fp) Add(a, b uint32) uint32 { return f.Reduce(uint64(a) + uint64(b)) }

// Sub returns (a-b) mod p, unitless; no errors.
func (f Fp) Sub(a, b uint32) uint32 { p := uint64(f.p); return f.Reduce(uint64(a)%p + p - uint64(b)%p) }

// Neg returns -a mod p, unitless; no errors.
func (f Fp) Neg(a uint32) uint32 { return f.Sub(0, a) }

// Mul returns a*b mod p, unitless; no errors.
func (f Fp) Mul(a, b uint32) uint32 { return f.Reduce(uint64(a) * uint64(b)) }

// Pow returns a^e mod p (including 0^0=1), unitless; no errors.
func (f Fp) Pow(a uint32, e uint64) uint32 { return uint32(powModU64(uint64(a), e, uint64(f.p))) }

// Inv returns a^(p-2) mod p, unitless; zero modulo p gives NoInverseError.
func (f Fp) Inv(a uint32) (uint32, error) {
	a = f.Reduce(uint64(a))
	if a == 0 {
		return 0, &NoInverseError{}
	}
	return f.Pow(a, uint64(f.p)-2), nil
}

// Div returns a*Inv(b) mod p, unitless; zero b modulo p gives NoInverseError.
func (f Fp) Div(a, b uint32) (uint32, error) {
	v, e := f.Inv(b)
	if e != nil {
		return 0, e
	}
	return f.Mul(a, v), nil
}

// Order returns the least e>=1 with a^e=1, in powers; zero modulo p gives InvalidInputError for a.
func (f Fp) Order(a uint32) (uint64, error) {
	a = f.Reduce(uint64(a))
	if a == 0 {
		return 0, &InvalidInputError{Name: "a", Reason: "zero has no multiplicative order"}
	}
	e := uint64(f.p) - 1
	var primes [maxPrimeFactors]uint64
	n := distinctPrimeFactors(e, &primes)
	for _, q := range primes[:n] {
		for e%q == 0 && f.Pow(a, e/q) == 1 {
			e /= q
		}
	}
	return e, nil
}

// PrimitiveRoot returns the least g with Order(g)=p-1 (1 when p=2), unitless; no errors.
func (f Fp) PrimitiveRoot() uint32 {
	for g := uint32(1); g < f.p; g++ {
		if e, err := f.Order(g); err == nil && e == uint64(f.p)-1 {
			return g
		}
	}
	return 1
}

// IsPrime reports whether n is prime, unitless, deterministically for every uint32; no errors.
func IsPrime(n uint32) bool { return isPrimeU64(uint64(n)) }

const maxPrimeFactors = 15

func mulModU64(a, b, n uint64) uint64 {
	n = max(n, 1)
	hi, lo := bits.Mul64(a, b)
	_, r := bits.Div64(hi%n, lo, n)
	return r
}
func powModU64(a, e, n uint64) uint64 {
	n = max(n, 1)
	base, acc := a%n, 1%n
	for e > 0 {
		if e&1 == 1 {
			acc = mulModU64(acc, base, n)
		}
		base = mulModU64(base, base, n)
		e >>= 1
	}
	return acc
}
func isPrimeU64(n uint64) bool {
	if n < 2 {
		return false
	}
	for _, q := range [...]uint64{2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53, 59, 61} {
		if n%q == 0 {
			return n == q
		}
	}
	if n < 64*64 {
		return true
	}
	s := bits.TrailingZeros64(n - 1)
	d := (n - 1) >> s
	for _, b := range [...]uint64{2, 325, 9375, 28178, 450775, 9780504, 1795265022} {
		if !strongProbablePrime(n, d, s, b) {
			return false
		}
	}
	return true
}
func strongProbablePrime(n, d uint64, s int, b uint64) bool {
	b %= n
	if b == 0 {
		return true
	}
	x := powModU64(b, d, n)
	if x == 1 || x == n-1 {
		return true
	}
	for i := 1; i < s; i++ {
		x = mulModU64(x, x, n)
		if x == n-1 {
			return true
		}
	}
	return false
}
func distinctPrimeFactors(n uint64, out *[maxPrimeFactors]uint64) int {
	rest := max(n, 1)
	found := make([]uint64, 0, maxPrimeFactors)
	for q := uint64(2); q < 1<<16 && q*q <= rest; q = nextTrial(q) {
		if rest%q == 0 {
			found = append(found, q)
			for rest%q == 0 {
				rest /= q
			}
		}
	}
	stack := []uint64{rest}
	for len(stack) > 0 {
		m := stack[len(stack)-1]
		stack = stack[:len(stack)-1]
		if m <= 1 {
			continue
		}
		if isPrimeU64(m) {
			found = append(found, m)
		} else {
			d := rhoDivisor(m)
			stack = append(stack, d, m/d)
		}
	}
	sort.Slice(found, func(i, j int) bool { return found[i] < found[j] })
	count := 0
	for _, q := range found {
		if count == 0 || out[count-1] != q {
			out[count] = q
			count++
		}
	}
	return count
}
func nextTrial(q uint64) uint64 {
	switch {
	case q == 2:
		return 3
	case q == 3:
		return 5
	case q%6 == 5:
		return q + 2
	default:
		return q + 4
	}
}
func gcdU64(a, b uint64) uint64 {
	for b != 0 {
		a, b = b, a%b
	}
	return a
}
func distance(a, b uint64) uint64 {
	if a > b {
		return a - b
	}
	return b - a
}
func rhoDivisor(n uint64) uint64 {
	for c := uint64(1); ; c++ {
		step := func(x uint64) uint64 {
			v := mulModU64(x, x, n)
			if v >= n-c {
				return v - (n - c)
			}
			return v + c
		}
		x, y, g, r, q, ys := uint64(2), uint64(2), uint64(1), uint64(1), uint64(1), uint64(2)
		for g == 1 {
			x = y
			for i := uint64(0); i < r; i++ {
				y = step(y)
			}
			for k := uint64(0); k < r && g == 1; k += 128 {
				ys = y
				for i := uint64(0); i < min(r-k, 128); i++ {
					y = step(y)
					q = mulModU64(q, distance(x, y), n)
				}
				g = gcdU64(q, n)
			}
			r *= 2
		}
		if g == n {
			g = 1
			for g == 1 {
				ys = step(ys)
				g = gcdU64(distance(x, ys), n)
			}
		}
		if g != n {
			return g
		}
	}
}
