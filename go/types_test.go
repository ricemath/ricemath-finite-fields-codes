package finitefieldscodes

import (
	"errors"
	"testing"
)

func require(t *testing.T, ok bool, detail any) {
	t.Helper()
	if !ok {
		t.Fatal(detail)
	}
}

func TestFactorAndBinaryDecoded(t *testing.T) {
	f := Factor{}
	require(t, len(f.Poly()) == 0, "empty factor")
	f.Len = MaxLen + 1
	require(t, len(f.Poly()) == 0, "oversized factor")
	f.Len = 2
	require(t, list(f.Poly()) == "[0,0]", "coefficient count")
	require(t, decoded(BinaryDecoded{Codeword: 1, Message: 2}) == "codeword=1;message=2;errors=0", "decoded")
	require(t, errors.Is(checkRoom("out", []uint32{0, 0}, 3), ErrBufferTooSmall), "short buffer")
	require(t, checkRoom("out", []uint32{0, 0, 0}, 3) == nil, "exact buffer")
}
