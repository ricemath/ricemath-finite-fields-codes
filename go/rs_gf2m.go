package finitefieldscodes

import "math"

// Reed-Solomon codes over the fields with 2^m elements (m in 2..16), for example bytes.
// A word has n symbols c_0..c_(n-1), the coefficients of c(x); the highest power is the last
// entry. A systematic word has the n-k parity symbols first, then the k message symbols.
// The generator is g(x) = prod (x - alpha^(firstRoot+i)), and S_i = c(alpha^(firstRoot+i)).
// Go allocates the work memory, so there is no scratch argument.

// Gf2m is the field with 2^m elements; x is a primitive element.
type Gf2m struct {
	m    uint
	poly uint32
}

func gf2mMulRaw(m uint, poly, a, b uint32) uint32 {
	var r uint32
	for b != 0 {
		if b&1 == 1 {
			r ^= a
		}
		b >>= 1
		a <<= 1
		if (a>>m)&1 == 1 {
			a ^= poly
		}
	}
	return r
}

func gf2mPowRaw(m uint, poly, a uint32, e uint64) uint32 {
	base, r := a, uint32(1)
	for ; e != 0; e >>= 1 {
		if e&1 == 1 {
			r = gf2mMulRaw(m, poly, r, base)
		}
		base = gf2mMulRaw(m, poly, base, base)
	}
	return r
}

// NewGf2m builds the field with 2^m elements and checks that x is primitive. m is in 2..16;
// polynomial has bit m set, no higher bit and constant term 1 (0x11D for m = 8).
// Errors: InvalidInputError for m or polynomial.
func NewGf2m(m int, polynomial uint32) (Gf2m, error) {
	if m < 2 || m > 16 {
		return Gf2m{}, &InvalidInputError{Name: "m", Reason: "must be in 2..=16"}
	}
	um := uint(m)
	if polynomial>>um != 1 || polynomial&1 == 0 {
		return Gf2m{}, &InvalidInputError{Name: "polynomial", Reason: "must have bit m set, no higher bit, and constant term 1"}
	}
	order := uint64(1)<<um - 1
	bad := &InvalidInputError{Name: "polynomial", Reason: "x is not primitive"}
	if gf2mPowRaw(um, polynomial, 2, order) != 1 {
		return Gf2m{}, bad
	}
	rest := order
	for q := uint64(2); rest > 1; q++ {
		if rest%q == 0 {
			for rest%q == 0 {
				rest /= q
			}
			if gf2mPowRaw(um, polynomial, 2, order/q) == 1 {
				return Gf2m{}, bad
			}
		}
	}
	return Gf2m{m: um, poly: polynomial}, nil
}

// M returns the number of bits of an element.
func (f Gf2m) M() int { return int(f.m) }

// Polynomial returns the reduction polynomial with its top bit.
func (f Gf2m) Polynomial() uint32 { return f.poly }

// Order returns 2^m - 1, the longest code length.
func (f Gf2m) Order() int { return 1<<f.m - 1 }

func (f Gf2m) check(name string, a uint16) error {
	if uint32(a)>>f.m != 0 {
		return &InvalidInputError{Name: name, Reason: "must be below 2^m"}
	}
	return nil
}

func (f Gf2m) mulu(a, b uint32) uint16 { return gf2mU16(gf2mMulRaw(f.m, f.poly, a, b)) }

// Add returns the sum (XOR) of two elements. Errors: InvalidInputError for a or b not below 2^m.
func (f Gf2m) Add(a, b uint16) (uint16, error) {
	if e := f.check("a", a); e != nil {
		return 0, e
	}
	if e := f.check("b", b); e != nil {
		return 0, e
	}
	return a ^ b, nil
}

// Mul returns the product of two elements. Errors: InvalidInputError for a or b not below 2^m.
func (f Gf2m) Mul(a, b uint16) (uint16, error) {
	if e := f.check("a", a); e != nil {
		return 0, e
	}
	if e := f.check("b", b); e != nil {
		return 0, e
	}
	return f.mulu(uint32(a), uint32(b)), nil
}

// Pow returns a^e with 0^0 = 1. Errors: InvalidInputError for a not below 2^m.
func (f Gf2m) Pow(a uint16, e uint64) (uint16, error) {
	if err := f.check("a", a); err != nil {
		return 0, err
	}
	return gf2mU16(gf2mPowRaw(f.m, f.poly, uint32(a), e)), nil
}

// Inv returns the inverse of a nonzero element. Errors: InvalidInputError for a not below 2^m,
// NoInverseError for a = 0.
func (f Gf2m) Inv(a uint16) (uint16, error) {
	if err := f.check("a", a); err != nil {
		return 0, err
	}
	if a == 0 {
		return 0, &NoInverseError{}
	}
	return f.Pow(a, uint64(1)<<f.m-2)
}

func (f Gf2m) alpha(e uint64) uint32 {
	return gf2mPowRaw(f.m, f.poly, 2, e%(uint64(1)<<f.m-1))
}

// FillTables fills exp[i] = alpha^i for i in 0..2^m-1 and log[a] for nonzero a (log[0] is 0).
// Errors: BufferTooSmallError for exp (2^m - 1 entries) or log (2^m entries).
func (f Gf2m) FillTables(exp, log []uint16) error {
	n := f.Order()
	if len(exp) < n {
		return &BufferTooSmallError{Name: "exp", Needed: n}
	}
	if len(log) < n+1 {
		return &BufferTooSmallError{Name: "log", Needed: n + 1}
	}
	v := uint32(1)
	for i := range n {
		exp[i] = uint16(v)
		log[v] = uint16(i)
		v = gf2mMulRaw(f.m, f.poly, v, 2)
	}
	log[0] = 0
	return nil
}

// MulTables returns the product by the tables of FillTables. Errors: InvalidInputError for a or b
// not below 2^m, or for a table that is too short.
func (f Gf2m) MulTables(exp, log []uint16, a, b uint16) (uint16, error) {
	if e := f.check("a", a); e != nil {
		return 0, e
	}
	if e := f.check("b", b); e != nil {
		return 0, e
	}
	n := f.Order()
	if len(exp) < n || len(log) <= n {
		return 0, &InvalidInputError{Name: "exp", Reason: "tables are too short"}
	}
	if a == 0 || b == 0 {
		return 0, nil
	}
	return exp[(int(log[a])+int(log[b]))%n], nil
}

func (f Gf2m) checkCode(n, k, firstRoot int) (int, error) {
	switch {
	case n < 2 || n > f.Order():
		return 0, &InvalidInputError{Name: "n", Reason: "must be in 2..=2^m - 1"}
	case k < 1 || k >= n:
		return 0, &InvalidInputError{Name: "k", Reason: "must be in 1..n"}
	case firstRoot < 0 || firstRoot >= f.Order():
		return 0, &InvalidInputError{Name: "first_root", Reason: "must be below 2^m - 1"}
	}
	return n - k, nil
}

func (f Gf2m) checkSymbols(name string, s []uint16) error {
	for _, x := range s {
		if uint32(x)>>f.m != 0 {
			return &InvalidInputError{Name: name, Reason: "symbols must be below 2^m"}
		}
	}
	return nil
}

func (f Gf2m) checkBytes() error {
	if f.m != 8 {
		return &InvalidInputError{Name: "field", Reason: "the byte functions need m = 8"}
	}
	return nil
}

func (f Gf2m) generator(parity, firstRoot int) []uint16 {
	g := make([]uint16, parity+1)
	g[0] = 1
	for i := range parity {
		root := f.alpha(gf2mU64(firstRoot + i))
		for j := i + 1; j >= 0; j-- {
			var low uint16
			if j > 0 {
				low = g[j-1]
			}
			g[j] = low ^ f.mulu(root, uint32(g[j]))
		}
	}
	return g
}

// Rs2mGenerator writes g(x), lowest coefficient first, into out and returns parity + 1.
// parity is in 1..2^m-2 and firstRoot in 0..2^m-2. Errors: InvalidInputError for parity or
// firstRoot, BufferTooSmallError for out (parity + 1 entries).
func Rs2mGenerator(field Gf2m, parity, firstRoot int, out []uint16) (int, error) {
	if parity < 1 || parity >= field.Order() {
		return 0, &InvalidInputError{Name: "parity", Reason: "must be in 1..2^m - 1"}
	}
	if firstRoot < 0 || firstRoot >= field.Order() {
		return 0, &InvalidInputError{Name: "first_root", Reason: "must be below 2^m - 1"}
	}
	if len(out) < parity+1 {
		return 0, &BufferTooSmallError{Name: "out", Needed: parity + 1}
	}
	clear(out)
	copy(out, field.generator(parity, firstRoot))
	return parity + 1, nil
}

func (f Gf2m) parity(parity, k, firstRoot int, message func(int) uint16) []uint16 {
	g := f.generator(parity, firstRoot)
	r := make([]uint16, parity)
	for i := k - 1; i >= 0; i-- {
		feedback := uint32(message(i) ^ r[parity-1])
		for j := parity - 1; j >= 0; j-- {
			var low uint16
			if j > 0 {
				low = r[j-1]
			}
			r[j] = low ^ f.mulu(feedback, uint32(g[j]))
		}
	}
	return r
}

// Rs2mEncode writes the n symbols of the systematic word (parity first, then message) to out.
// Errors: InvalidInputError for n, k, firstRoot or message, BufferTooSmallError for out.
func Rs2mEncode(field Gf2m, n, k, firstRoot int, message, out []uint16) error {
	parity, err := field.checkCode(n, k, firstRoot)
	if err != nil {
		return err
	}
	if len(message) != k {
		return &InvalidInputError{Name: "message", Reason: "must have exactly k symbols"}
	}
	if err := field.checkSymbols("message", message); err != nil {
		return err
	}
	if len(out) < n {
		return &BufferTooSmallError{Name: "out", Needed: n}
	}
	r := field.parity(parity, k, firstRoot, func(i int) uint16 { return message[i] })
	clear(out)
	copy(out, r)
	copy(out[parity:], message)
	return nil
}

// Rs2mEncodeBytes is Rs2mEncode with byte symbols; the field needs m = 8.
func Rs2mEncodeBytes(field Gf2m, n, k, firstRoot int, message, out []byte) error {
	if err := field.checkBytes(); err != nil {
		return err
	}
	parity, err := field.checkCode(n, k, firstRoot)
	if err != nil {
		return err
	}
	if len(message) != k {
		return &InvalidInputError{Name: "message", Reason: "must have exactly k symbols"}
	}
	if len(out) < n {
		return &BufferTooSmallError{Name: "out", Needed: n}
	}
	r := field.parity(parity, k, firstRoot, func(i int) uint16 { return uint16(message[i]) })
	clear(out)
	for i, v := range r {
		out[i] = gf2mU8(v)
	}
	copy(out[parity:], message)
	return nil
}

func (f Gf2m) syndromes(n, firstRoot int, word func(int) uint16, out []uint16) {
	for i := range out {
		x := f.alpha(gf2mU64(firstRoot + i))
		var acc uint16
		for j := n - 1; j >= 0; j-- {
			acc = f.mulu(uint32(acc), x) ^ word(j)
		}
		out[i] = acc
	}
}

// Rs2mSyndromes writes S_i = c(alpha^(firstRoot+i)) for i < n-k to out.
// Errors: InvalidInputError for n, k, firstRoot or word, BufferTooSmallError for out.
func Rs2mSyndromes(field Gf2m, n, k, firstRoot int, word, out []uint16) error {
	parity, err := field.checkCode(n, k, firstRoot)
	if err != nil {
		return err
	}
	if len(word) != n {
		return &InvalidInputError{Name: "word", Reason: "must have exactly n symbols"}
	}
	if err := field.checkSymbols("word", word); err != nil {
		return err
	}
	if len(out) < parity {
		return &BufferTooSmallError{Name: "out", Needed: parity}
	}
	clear(out)
	field.syndromes(n, firstRoot, func(j int) uint16 { return word[j] }, out[:parity])
	return nil
}

// Rs2mSyndromesBytes is Rs2mSyndromes with a byte word; the field needs m = 8.
func Rs2mSyndromesBytes(field Gf2m, n, k, firstRoot int, word []byte, out []uint16) error {
	if err := field.checkBytes(); err != nil {
		return err
	}
	parity, err := field.checkCode(n, k, firstRoot)
	if err != nil {
		return err
	}
	if len(word) != n {
		return &InvalidInputError{Name: "word", Reason: "must have exactly n symbols"}
	}
	if len(out) < parity {
		return &BufferTooSmallError{Name: "out", Needed: parity}
	}
	clear(out)
	field.syndromes(n, firstRoot, func(j int) uint16 { return uint16(word[j]) }, out[:parity])
	return nil
}

func (f Gf2m) eval(p []uint16, x uint32) uint16 {
	var acc uint16
	for i := len(p) - 1; i >= 0; i-- {
		acc = f.mulu(uint32(acc), x) ^ p[i]
	}
	return acc
}

func (f Gf2m) verify(firstRoot int, s, pos, val []uint16) bool {
	term := make([]uint16, len(pos))
	for j := range pos {
		x := f.alpha(uint64(pos[j]))
		term[j] = f.mulu(gf2mPowRaw(f.m, f.poly, x, gf2mU64(firstRoot)), uint32(val[j]))
	}
	for _, expected := range s[:len(s)-1] {
		acc := expected
		for j := range pos {
			acc ^= term[j]
			term[j] = f.mulu(f.alpha(uint64(pos[j])), uint32(term[j]))
		}
		if acc != 0 {
			return false
		}
	}
	return true
}

func (f Gf2m) locate(parity int, s []uint16, erasures []int) (poly []uint16, deg int, fail error) {
	size := parity + 1
	lam := make([]uint16, size)
	lam[0] = 1
	for fi, e := range erasures {
		x := f.alpha(gf2mU64(e))
		for j := fi + 1; j >= 1; j-- {
			lam[j] ^= f.mulu(x, uint32(lam[j-1]))
		}
	}
	prev := append([]uint16(nil), lam...)
	erased := len(erasures)
	length, shift, last := erased, 1, uint16(1)
	for i := erased; i < parity; i++ {
		d := s[i]
		for j := 1; j <= length; j++ {
			d ^= f.mulu(uint32(lam[j]), uint32(s[i-j]))
		}
		if d == 0 {
			shift++
			continue
		}
		tmp := append([]uint16(nil), lam...)
		invLast, err := f.Inv(last)
		if err != nil {
			return nil, 0, err
		}
		scale := uint32(f.mulu(uint32(d), uint32(invLast)))
		for j := range size {
			if degree := j + shift; degree < size {
				lam[degree] ^= f.mulu(scale, uint32(prev[j]))
			}
		}
		if 2*length <= i+erased {
			length = i + 1 + erased - length
			prev, last, shift = tmp, d, 1
		} else {
			shift++
		}
	}
	if 2*length > parity+erased || length >= size || lam[length] == 0 {
		return nil, 0, &DecodingFailureError{}
	}
	for _, c := range lam[length+1:] {
		if c != 0 {
			return nil, 0, &DecodingFailureError{}
		}
	}
	return lam, length, nil
}

func checkGf2mErasures(n, parity int, erasures []int) error {
	if len(erasures) > parity {
		return &InvalidInputError{Name: "erasures", Reason: "at most n - k places, each below n"}
	}
	for i, e := range erasures {
		if e < 0 || e >= n {
			return &InvalidInputError{Name: "erasures", Reason: "at most n - k places, each below n"}
		}
		for _, x := range erasures[i+1:] {
			if x == e {
				return &InvalidInputError{Name: "erasures", Reason: "places must be distinct"}
			}
		}
	}
	return nil
}

// decode returns the positions and values to XOR into the word.
func (f Gf2m) decode(n, parity, firstRoot int, word func(int) uint16, erasures []int) (pos, val []uint16, err error) {
	s := make([]uint16, parity+1)
	f.syndromes(n, firstRoot, word, s[:parity])
	clean := true
	for _, x := range s {
		clean = clean && x == 0
	}
	if clean {
		return nil, nil, nil
	}
	lam, length, err := f.locate(parity, s, erasures)
	if err != nil {
		return nil, nil, err
	}
	omega := f.omega(parity, length, lam, s)
	deriv := make([]uint16, parity+1)
	for j := range deriv {
		if j%2 == 0 && j+1 < len(lam) {
			deriv[j] = lam[j+1]
		}
	}
	order := f.Order()
	exponent := gf2mU64((order + 1 - firstRoot%order) % order)
	for i := range n {
		invX := f.alpha(gf2mU64((order - i%order) % order))
		if f.eval(lam, invX) != 0 {
			continue
		}
		if len(pos) >= length {
			return nil, nil, &DecodingFailureError{}
		}
		den := f.eval(deriv, invX)
		if den == 0 {
			return nil, nil, &DecodingFailureError{}
		}
		invDen, e := f.Inv(den)
		if e != nil {
			return nil, nil, e
		}
		ratio := f.mulu(uint32(f.eval(omega, invX)), uint32(invDen))
		scale := gf2mPowRaw(f.m, f.poly, f.alpha(gf2mU64(i)), exponent)
		pos = append(pos, uint16(i))
		val = append(val, f.mulu(scale, uint32(ratio)))
	}
	if len(pos) != length || !f.verify(firstRoot, s, pos, val) {
		return nil, nil, &DecodingFailureError{}
	}
	return pos, val, nil
}

// Rs2mDecode corrects errors and erasures (2v + e <= n-k), writes the corrected word to out and
// returns the number of changed symbols. out is written only on success. Errors:
// InvalidInputError, BufferTooSmallError, or DecodingFailureError.
func Rs2mDecode(field Gf2m, n, k, firstRoot int, word []uint16, erasures []int, out []uint16) (int, error) {
	parity, err := field.checkCode(n, k, firstRoot)
	if err != nil {
		return 0, err
	}
	if len(word) != n {
		return 0, &InvalidInputError{Name: "word", Reason: "must have exactly n symbols"}
	}
	err = field.checkSymbols("word", word)
	if err != nil {
		return 0, err
	}
	err = checkGf2mErasures(n, parity, erasures)
	if err != nil {
		return 0, err
	}
	if len(out) < n {
		return 0, &BufferTooSmallError{Name: "out", Needed: n}
	}
	pos, val, err := field.decode(n, parity, firstRoot, func(j int) uint16 { return word[j] }, erasures)
	if err != nil {
		return 0, err
	}
	clear(out)
	copy(out, word)
	changed := 0
	for i, p := range pos {
		if val[i] != 0 {
			changed++
		}
		out[p] = word[p] ^ val[i]
	}
	return changed, nil
}

// Rs2mDecodeBytes is Rs2mDecode with byte symbols; the field needs m = 8.
func Rs2mDecodeBytes(field Gf2m, n, k, firstRoot int, word []byte, erasures []int, out []byte) (int, error) {
	if err := field.checkBytes(); err != nil {
		return 0, err
	}
	parity, err := field.checkCode(n, k, firstRoot)
	if err != nil {
		return 0, err
	}
	if len(word) != n {
		return 0, &InvalidInputError{Name: "word", Reason: "must have exactly n symbols"}
	}
	err = checkGf2mErasures(n, parity, erasures)
	if err != nil {
		return 0, err
	}
	if len(out) < n {
		return 0, &BufferTooSmallError{Name: "out", Needed: n}
	}
	pos, val, err := field.decode(n, parity, firstRoot, func(j int) uint16 { return uint16(word[j]) }, erasures)
	if err != nil {
		return 0, err
	}
	clear(out)
	copy(out, word)
	changed := 0
	for i, p := range pos {
		if val[i] != 0 {
			changed++
		}
		out[p] = word[p] ^ gf2mU8(val[i])
	}
	return changed, nil
}

// gf2mU16 narrows a field value; values are below 2^16 by construction, larger ones are cut.
func gf2mU16(x uint32) uint16 {
	if x > math.MaxUint16 {
		x &= math.MaxUint16
	}
	return uint16(x)
}

// gf2mU8 narrows a symbol of a byte field; larger values are cut.
func gf2mU8(x uint16) byte {
	if x > math.MaxUint8 {
		x &= math.MaxUint8
	}
	return byte(x)
}

// gf2mU64 widens a non-negative int; a negative one gives 0.
func gf2mU64(x int) uint64 {
	if x < 0 {
		return 0
	}
	return uint64(x)
}

// omega returns the error evaluator polynomial, lam * s modulo x^parity.
func (f Gf2m) omega(parity, length int, lam, s []uint16) []uint16 {
	omega := make([]uint16, parity)
	for i := range parity {
		var acc uint16
		for j := 0; j <= min(i, length); j++ {
			acc ^= f.mulu(uint32(lam[j]), uint32(s[i-j]))
		}
		omega[i] = acc
	}
	return omega
}
