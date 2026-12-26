package finitefieldscodes

import "math/bits"

// nttCheckLength checks that n is a power of two that divides p-1; n is a count of entries.
func nttCheckLength(f Fp, n int, name string) (uint64, error) {
	if n <= 0 || n&(n-1) != 0 {
		return 0, &InvalidInputError{Name: name, Reason: "length must be a power of two"}
	}
	n64 := uint64(n)
	if (uint64(f.p)-1)%n64 != 0 {
		return 0, &InvalidInputError{Name: name, Reason: "length does not divide p - 1"}
	}
	return n64, nil
}

// nttCheckValues checks that every value is below the modulus.
func nttCheckValues(f Fp, name string, data []uint32) error {
	for _, x := range data {
		if x >= f.p {
			return &InvalidInputError{Name: name, Reason: "every value must be below the modulus"}
		}
	}
	return nil
}

// nttCheckRoot checks that root has order exactly n: root^(n/2) = -1, or root = 1 for n = 1.
func nttCheckRoot(f Fp, n uint64, root uint32) error {
	ok := false
	if root < f.p {
		if n == 1 {
			ok = root == 1
		} else {
			ok = f.Pow(root, n/2) == f.Neg(1)
		}
	}
	if root >= f.p {
		return &InvalidInputError{Name: "root", Reason: "must be below the modulus"}
	}
	if !ok {
		return &InvalidInputError{Name: "root", Reason: "is not a primitive root of unity of the length"}
	}
	return nil
}

// nttTransform runs the in-place radix-2 transform; all values are below p, so every product is exact in uint64.
func nttTransform(f Fp, data []uint32, root uint32) {
	n := len(data)
	shift := bits.UintSize - bits.Len(uint(n-1))
	if n > 1 {
		for i := range data {
			j := int(bits.Reverse(uint(i)) >> shift)
			if i < j {
				data[i], data[j] = data[j], data[i]
			}
		}
	}
	for size := 2; size <= n; size <<= 1 {
		wLen := f.Pow(root, uint64(n/size))
		half := size / 2
		for start := 0; start < n; start += size {
			w := uint32(1)
			for k := 0; k < half; k++ {
				u, v := data[start+k], f.Mul(data[start+k+half], w)
				data[start+k], data[start+k+half] = f.Add(u, v), f.Sub(u, v)
				w = f.Mul(w, wLen)
			}
		}
	}
}

// nttRoot finds the primitive n-th root of unity g^((p-1)/n); n is a count of entries.
func nttRoot(f Fp, n int) (uint32, error) {
	n64, err := nttCheckLength(f, n, "n")
	if err != nil {
		return 0, &InvalidInputError{Name: "n", Reason: "must be a power of two that divides p - 1"}
	}
	return f.Pow(f.PrimitiveRoot(), (uint64(f.p)-1)/n64), nil
}

// Ntt replaces data by its transform in GF(p): data[k] = sum of data[j]*root^(j*k) mod p.
// data holds n values below p (unitless), n a power of two that divides p-1; root has order n.
// It returns InvalidInputError named "data" or "root" for bad input. Every value is exact.
func Ntt(f Fp, data []uint32, root uint32) error {
	if _, err := nttCheckAll(f, data, root); err != nil {
		return err
	}
	nttTransform(f, data, root)
	return nil
}

// Intt undoes Ntt in place; give it the same root. Inputs and errors are as for Ntt. Every value is exact.
func Intt(f Fp, data []uint32, root uint32) error {
	n, err := nttCheckAll(f, data, root)
	if err != nil {
		return err
	}
	return nttInverse(f, data, root, n)
}

// nttCheckAll checks the length, the values and the root of an in-place transform and returns the length.
func nttCheckAll(f Fp, data []uint32, root uint32) (uint64, error) {
	n, err := nttCheckLength(f, len(data), "data")
	if err != nil {
		return 0, err
	}
	valuesErr := nttCheckValues(f, "data", data)
	if valuesErr != nil {
		return 0, valuesErr
	}
	rootErr := nttCheckRoot(f, n, root)
	if rootErr != nil {
		return 0, rootErr
	}
	return n, nil
}

// nttInverse applies the transform with the inverse of root, then divides every entry by n.
func nttInverse(f Fp, data []uint32, root uint32, n uint64) error {
	inverse, err := f.Inv(root)
	if err != nil {
		return err
	}
	nttTransform(f, data, inverse)
	scale, err := f.Inv(narrow(n))
	if err != nil {
		return err
	}
	for i, x := range data {
		data[i] = f.Mul(x, scale)
	}
	return nil
}

// ConvolveMod writes the product of polynomials a and b (coefficients below p, unitless) to out and returns its length len(a)+len(b)-1.
// out and scratch need room for n entries, n the power of two at or above that length; n must divide p-1.
// Errors: InvalidInputError named "a", "b" or "n"; BufferTooSmallError named "out" or "scratch". Every value is exact.
func ConvolveMod(f Fp, a, b, out, scratch []uint32) (int, error) {
	if len(a) == 0 {
		return 0, &InvalidInputError{Name: "a", Reason: "must not be empty"}
	}
	if len(b) == 0 {
		return 0, &InvalidInputError{Name: "b", Reason: "must not be empty"}
	}
	if err := nttCheckValues(f, "a", a); err != nil {
		return 0, err
	}
	if err := nttCheckValues(f, "b", b); err != nil {
		return 0, err
	}
	m := len(a) + len(b) - 1
	if m < len(a) || m > 1<<30 {
		return 0, &OverflowError{Reason: "product length does not fit"}
	}
	n := 1 << bits.Len(uint(m-1))
	n64, err := nttCheckLength(f, n, "n")
	if err != nil {
		return 0, &InvalidInputError{Name: "n", Reason: "transform length must divide p - 1"}
	}
	if outErr := checkRoom("out", out, n); outErr != nil {
		return 0, outErr
	}
	if scratchErr := checkRoom("scratch", scratch, n); scratchErr != nil {
		return 0, scratchErr
	}
	root, rootErr := nttRoot(f, n)
	if rootErr != nil {
		return 0, rootErr
	}
	x, y := out[:n], scratch[:n]
	clear(x)
	clear(y)
	copy(x, a)
	copy(y, b)
	nttTransform(f, x, root)
	nttTransform(f, y, root)
	for i := range x {
		x[i] = f.Mul(x[i], y[i])
	}
	if invErr := nttInverse(f, x, root, n64); invErr != nil {
		return 0, invErr
	}
	return m, nil
}

// ConvolveCyclicMod writes the cyclic convolution of a and b mod p to out: out[k] is the sum of a[i]*b[j] over i+j = k mod n (values unitless).
// a and b both have length n, a power of two that divides p-1; out and scratch need room for n entries. The root is found by the function.
// Errors: InvalidInputError named "a", "b" or "p"; BufferTooSmallError named "out" or "scratch". Every value is exact.
func ConvolveCyclicMod(f Fp, a, b, out, scratch []uint32) error {
	n := len(a)
	n64, err := nttCheckLength(f, n, "a")
	if err != nil {
		return &InvalidInputError{Name: "a", Reason: "length must be a power of two that divides p - 1"}
	}
	if len(b) != n {
		return &InvalidInputError{Name: "b", Reason: "length must equal the length of a"}
	}
	if err = nttCheckValues(f, "a", a); err != nil {
		return err
	}
	if err = nttCheckValues(f, "b", b); err != nil {
		return err
	}
	if err = checkRoom("out", out, n); err != nil {
		return err
	}
	if err = checkRoom("scratch", scratch, n); err != nil {
		return err
	}
	root, err := nttRoot(f, n)
	if err != nil {
		return err
	}
	x, y := out[:n], scratch[:n]
	copy(x, a)
	copy(y, b)
	nttTransform(f, x, root)
	nttTransform(f, y, root)
	for i := range x {
		x[i] = f.Mul(x[i], y[i])
	}
	return nttInverse(f, x, root, n64)
}
