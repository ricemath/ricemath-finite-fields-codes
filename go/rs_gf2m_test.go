package finitefieldscodes

import (
	"bytes"
	"fmt"
	"errors"
	"os"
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
		b[i] = byte(v)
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

// TestRs2mReplaysTheReferenceRows replays tests/data/rs_gf2m.tsv (exact, no tolerance).
func TestRs2mReplaysTheReferenceRows(t *testing.T) {
	text, err := os.ReadFile("../tests/data/rs_gf2m.tsv")
	if err != nil {
		t.Fatal(err)
	}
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
		f, ferr := NewGf2m(gf2mAtoi(t, c[1]), uint32(gf2mAtoi(t, c[2])))
		if c[0] == "prim" {
			if (ferr == nil) != (c[8] == "1") {
				t.Fatalf("%s", line)
			}
			continue
		}
		if ferr != nil {
			t.Fatal(ferr)
		}
		fr, n, k := gf2mAtoi(t, c[3]), gf2mAtoi(t, c[4]), gf2mAtoi(t, c[5])
		switch c[0] {
		case "mul", "inv", "pow":
			var got uint16
			var e error
			switch c[0] {
			case "mul":
				got, e = f.Mul(uint16(gf2mAtoi(t, c[6])), uint16(gf2mAtoi(t, c[7])))
			case "inv":
				got, e = f.Inv(uint16(gf2mAtoi(t, c[6])))
			default:
				e64, _ := strconv.ParseUint(c[7], 10, 64)
				got, e = f.Pow(uint16(gf2mAtoi(t, c[6])), e64)
			}
			if e != nil || strconv.Itoa(int(got)) != c[8] {
				t.Fatalf("%s: got %d %v", line, got, e)
			}
		case "gen":
			out := make([]uint16, n-k+1)
			if l, e := Rs2mGenerator(f, n-k, fr, out); e != nil || l != n-k+1 || !slices.Equal(out, gf2mList(t, c[8])) {
				t.Fatalf("%s: %v %v", line, out, e)
			}
		case "enc":
			out := make([]uint16, n)
			want := gf2mList(t, c[8])
			msg := gf2mList(t, c[6])
			if e := Rs2mEncode(f, n, k, fr, msg, out); e != nil || !slices.Equal(out, want) {
				t.Fatalf("%s: %v %v", line, out, e)
			}
			if f.M() == 8 {
				o8 := make([]byte, n)
				if e := Rs2mEncodeBytes(f, n, k, fr, gf2mBytes(msg), o8); e != nil || !slices.Equal(o8, gf2mBytes(want)) {
					t.Fatalf("%s: bytes %v", line, e)
				}
			}
		case "syn":
			out := make([]uint16, n-k)
			word := gf2mList(t, c[6])
			if e := Rs2mSyndromes(f, n, k, fr, word, out); e != nil || !slices.Equal(out, gf2mList(t, c[8])) {
				t.Fatalf("%s: %v %v", line, out, e)
			}
			if f.M() == 8 {
				o2 := make([]uint16, n-k)
				if e := Rs2mSyndromesBytes(f, n, k, fr, gf2mBytes(word), o2); e != nil || !slices.Equal(o2, out) {
					t.Fatalf("%s: bytes %v", line, e)
				}
			}
		case "dec":
			word := gf2mList(t, c[6])
			var erasures []int
			for _, v := range gf2mList(t, c[7]) {
				erasures = append(erasures, int(v))
			}
			out := make([]uint16, n)
			got, e := Rs2mDecode(f, n, k, fr, word, erasures, out)
			if c[8] == "FAIL" {
				if !errors.Is(e, ErrDecodingFailure) {
					t.Fatalf("%s: want failure, got %v", line, e)
				}
				continue
			}
			if e != nil || !slices.Equal(out, gf2mList(t, c[8])) {
				t.Fatalf("%s: %v %v", line, out, e)
			}
			if f.M() == 8 {
				o8 := make([]byte, n)
				g8, e8 := Rs2mDecodeBytes(f, n, k, fr, gf2mBytes(word), erasures, o8)
				if e8 != nil || g8 != got || !slices.Equal(o8, gf2mBytes(out)) {
					t.Fatalf("%s: bytes %v", line, e8)
				}
			}
		default:
			t.Fatalf("unknown kind %s", c[0])
		}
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
	f4, _ := NewGf2m(4, 0x13)
	if err := Rs2mEncodeBytes(f4, 15, 11, 0, make([]byte, 11), make([]byte, 15)); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("bytes need m = 8: %v", err)
	}
	if _, err := Rs2mDecode(f4, 15, 11, 0, make([]uint16, 15), []int{1, 1}, make([]uint16, 15)); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("duplicate erasure: %v", err)
	}
}

func TestGf2mTables(t *testing.T) {
	f, _ := NewGf2m(8, 0x11D)
	exp, log := make([]uint16, 255), make([]uint16, 256)
	if err := f.FillTables(exp, log); err != nil {
		t.Fatal(err)
	}
	want, _ := f.Mul(3, 7)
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
	f, _ := NewGf2m(8, 0x11D)
	word := make([]byte, 255)
	_ = Rs2mEncodeBytes(f, 255, 239, 0, make([]byte, 239), word)
	message := bytes.Repeat([]byte{7}, 239)
	_ = Rs2mEncodeBytes(f, 255, 239, 0, message, word)
	word[3] ^= 0x55
	word[200] ^= 0x01
	fixed := make([]byte, 255)
	changed, err := Rs2mDecodeBytes(f, 255, 239, 0, word, nil, fixed)
	fmt.Println(changed, err, bytes.Equal(fixed[16:], message))
	// Output: 2 <nil> true
}
