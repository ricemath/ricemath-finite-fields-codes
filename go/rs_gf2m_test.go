package finitefieldscodes

import (
	"bytes"
	"errors"
	"fmt"
	"math"
	"slices"
	"strconv"
	"strings"
	"testing"
)

func gf2mList(t *testing.T, s string) []uint16 {
	t.Helper()
	if s == "-" {
		return nil
	}
	var r []uint16
	for _, p := range strings.Split(s, ",") {
		v, err := strconv.ParseUint(p, 10, 16)
		if err != nil {
			t.Fatal(err)
		}
		r = append(r, uint16(v))
	}
	return r
}

func gf2mBytes(s []uint16) []byte {
	b := make([]byte, len(s))
	for i, v := range s {
		b[i] = byte(v & 0xFF)
	}
	return b
}

func gf2mAtoi(t *testing.T, s string) int {
	t.Helper()
	v, err := strconv.Atoi(s)
	if err != nil {
		t.Fatal(err)
	}
	return v
}

type gf2mRow struct {
	t        *testing.T
	line     string
	c        []string
	f        Gf2m
	fr, n, k int
}

func gf2mUint(t *testing.T, s string, bits int) uint64 {
	t.Helper()
	v, err := strconv.ParseUint(s, 10, bits)
	if err != nil {
		t.Fatal(err)
	}
	return v
}

func gf2mParse16(t *testing.T, s string) uint16 {
	t.Helper()
	v := gf2mUint(t, s, 16)
	if v > math.MaxUint16 {
		t.Fatal(s)
		return 0
	}
	return uint16(v)
}

func gf2mParse32(t *testing.T, s string) uint32 {
	t.Helper()
	v := gf2mUint(t, s, 32)
	if v > math.MaxUint32 {
		t.Fatal(s)
		return 0
	}
	return uint32(v)
}

func (r *gf2mRow) arith() {
	var got uint16
	var e error
	a := gf2mParse16(r.t, r.c[6])
	switch r.c[0] {
	case "mul":
		got, e = r.f.Mul(a, gf2mParse16(r.t, r.c[7]))
	case "inv":
		got, e = r.f.Inv(a)
	default:
		got, e = r.f.Pow(a, gf2mUint(r.t, r.c[7], 64))
	}
	if e != nil || strconv.Itoa(int(got)) != r.c[8] {
		r.t.Fatalf("%s: got %d %v", r.line, got, e)
	}
}

func (r *gf2mRow) gen() {
	out := make([]uint16, r.n-r.k+1)
	l, e := Rs2mGenerator(r.f, r.n-r.k, r.fr, out)
	if e != nil || l != r.n-r.k+1 || !slices.Equal(out, gf2mList(r.t, r.c[8])) {
		r.t.Fatalf("%s: %v %v", r.line, out, e)
	}
}

func (r *gf2mRow) enc() {
	out := make([]uint16, r.n)
	want := gf2mList(r.t, r.c[8])
	msg := gf2mList(r.t, r.c[6])
	if e := Rs2mEncode(r.f, r.n, r.k, r.fr, msg, out); e != nil || !slices.Equal(out, want) {
		r.t.Fatalf("%s: %v %v", r.line, out, e)
	}
	if r.f.M() == 8 {
		o8 := make([]byte, r.n)
		if e := Rs2mEncodeBytes(r.f, r.n, r.k, r.fr, gf2mBytes(msg), o8); e != nil || !slices.Equal(o8, gf2mBytes(want)) {
			r.t.Fatalf("%s: bytes %v", r.line, e)
		}
	}
}

func (r *gf2mRow) syn() {
	out := make([]uint16, r.n-r.k)
	word := gf2mList(r.t, r.c[6])
	if e := Rs2mSyndromes(r.f, r.n, r.k, r.fr, word, out); e != nil || !slices.Equal(out, gf2mList(r.t, r.c[8])) {
		r.t.Fatalf("%s: %v %v", r.line, out, e)
	}
	if r.f.M() == 8 {
		o2 := make([]uint16, r.n-r.k)
		if e := Rs2mSyndromesBytes(r.f, r.n, r.k, r.fr, gf2mBytes(word), o2); e != nil || !slices.Equal(o2, out) {
			r.t.Fatalf("%s: bytes %v", r.line, e)
		}
	}
}

func (r *gf2mRow) dec() {
	word := gf2mList(r.t, r.c[6])
	list := gf2mList(r.t, r.c[7])
	erasures := make([]int, 0, len(list))
	for _, v := range list {
		erasures = append(erasures, int(v))
	}
	out := make([]uint16, r.n)
	got, e := Rs2mDecode(r.f, r.n, r.k, r.fr, word, erasures, out)
	if r.c[8] == "FAIL" {
		if !errors.Is(e, ErrDecodingFailure) {
			r.t.Fatalf("%s: want failure, got %v", r.line, e)
		}
		return
	}
	if e != nil || !slices.Equal(out, gf2mList(r.t, r.c[8])) {
		r.t.Fatalf("%s: %v %v", r.line, out, e)
	}
	if r.f.M() == 8 {
		o8 := make([]byte, r.n)
		g8, e8 := Rs2mDecodeBytes(r.f, r.n, r.k, r.fr, gf2mBytes(word), erasures, o8)
		if e8 != nil || g8 != got || !slices.Equal(o8, gf2mBytes(out)) {
			r.t.Fatalf("%s: bytes %v", r.line, e8)
		}
	}
}

func (r *gf2mRow) run() {
	switch r.c[0] {
	case "mul", "inv", "pow":
		r.arith()
	case "gen":
		r.gen()
	case "enc":
		r.enc()
	case "syn":
		r.syn()
	case "dec":
		r.dec()
	default:
		r.t.Fatalf("unknown kind %s", r.c[0])
	}
}

// TestRs2mReplaysTheReferenceRows replays tests/data/rs_gf2m.tsv (exact, no tolerance).
func TestRs2mReplaysTheReferenceRows(t *testing.T) {
	text := repoFile(t, "tests/data/rs_gf2m.tsv")
	rows := 0
	for _, line := range strings.Split(string(text), "\n") {
		if line == "" || line[0] == '#' || strings.HasPrefix(line, "kind\t") {
			continue
		}
		c := strings.Split(line, "\t")
		if len(c) != 9 {
			t.Fatalf("bad row %q", line)
		}
		rows++
		f, ferr := NewGf2m(gf2mAtoi(t, c[1]), gf2mParse32(t, c[2]))
		if c[0] == "prim" {
			if (ferr == nil) != (c[8] == "1") {
				t.Fatalf("%s", line)
			}
			continue
		}
		if ferr != nil {
			t.Fatal(ferr)
		}
		(&gf2mRow{t, line, c, f, gf2mAtoi(t, c[3]), gf2mAtoi(t, c[4]), gf2mAtoi(t, c[5])}).run()
	}
	if rows < 1600 {
		t.Fatalf("only %d rows", rows)
	}
}

func TestRs2mInvalidInput(t *testing.T) {
	if _, err := NewGf2m(8, 0x11B); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("non-primitive polynomial: %v", err)
	}
	f, err := NewGf2m(8, 0x11D)
	if err != nil {
		t.Fatal(err)
	}
	if _, err := f.Mul(256, 1); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("symbol too large: %v", err)
	}
	if _, err := f.Inv(0); !errors.Is(err, ErrNoInverse) {
		t.Fatalf("inverse of zero: %v", err)
	}
	if err := Rs2mEncode(f, 255, 239, 0, make([]uint16, 3), make([]uint16, 255)); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("short message: %v", err)
	}
	if err := Rs2mEncode(f, 255, 239, 0, make([]uint16, 239), make([]uint16, 10)); !errors.Is(err, ErrBufferTooSmall) {
		t.Fatalf("short out: %v", err)
	}
	f4, ferr4 := NewGf2m(4, 0x13)
	if ferr4 != nil {
		t.Fatal(ferr4)
	}
	if err := Rs2mEncodeBytes(f4, 15, 11, 0, make([]byte, 11), make([]byte, 15)); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("bytes need m = 8: %v", err)
	}
	if _, err := Rs2mDecode(f4, 15, 11, 0, make([]uint16, 15), []int{1, 1}, make([]uint16, 15)); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("duplicate erasure: %v", err)
	}
}

func TestGf2mTables(t *testing.T) {
	f, ferr := NewGf2m(8, 0x11D)
	if ferr != nil {
		t.Fatal(ferr)
	}
	exp, log := make([]uint16, 255), make([]uint16, 256)
	if err := f.FillTables(exp, log); err != nil {
		t.Fatal(err)
	}
	want, merr := f.Mul(3, 7)
	if merr != nil {
		t.Fatal(merr)
	}
	if got, err := f.MulTables(exp, log, 3, 7); err != nil || got != want || want != 9 {
		t.Fatalf("got %d %v", got, err)
	}
	if err := f.FillTables(exp[:3], log); !errors.Is(err, ErrBufferTooSmall) {
		t.Fatal(err)
	}
	if s, err := f.Add(0xF0, 0x0F); err != nil || s != 0xFF {
		t.Fatal(s, err)
	}
	if f.Order() != 255 || f.Polynomial() != 0x11D {
		t.Fatal("accessors")
	}
}

// ExampleRs2mEncode encodes bytes, damages two symbols and repairs them.
func ExampleRs2mEncode() {
	f, err := NewGf2m(8, 0x11D)
	if err != nil {
		panic(err)
	}
	word := make([]byte, 255)
	message := bytes.Repeat([]byte{7}, 239)
	if err = Rs2mEncodeBytes(f, 255, 239, 0, message, word); err != nil {
		panic(err)
	}
	word[3] ^= 0x55
	word[200] ^= 0x01
	fixed := make([]byte, 255)
	changed, err := Rs2mDecodeBytes(f, 255, 239, 0, word, nil, fixed)
	fmt.Println(changed, err, bytes.Equal(fixed[16:], message))
	// Output: 2 <nil> true
}
