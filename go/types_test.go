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
	require(t, len((&Factor{}).Poly()) == 0 && len((&Factor{Len: MaxLen + 1}).Poly()) == 0 && list((&Factor{Len: 2}).Poly()) == "[0,0]", "factor lengths")
	require(t, decoded(BinaryDecoded{Codeword: 1, Message: 2}) == "codeword=1;message=2;errors=0", "decoded")
	require(t, errors.Is(checkRoom("out", []uint32{0, 0}, 3), ErrBufferTooSmall), "short buffer")
	require(t, checkRoom("out", []uint32{0, 0, 0}, 3) == nil, "exact buffer")
}
