package finitefieldscodes

import (
	"errors"
	"testing"
)

func TestFactorAndBinaryDecoded(t *testing.T) {
	f := Factor{}
	if len(f.Poly()) != 0 {
		t.Fatal("empty factor")
	}
	f.Len = MaxLen + 1
	if len(f.Poly()) != 0 {
		t.Fatal("oversized factor")
	}
	f.Len = 2
	if list(f.Poly()) != "[0,0]" {
		t.Fatal("coefficient count")
	}
	if decoded(BinaryDecoded{Codeword: 1, Message: 2}) != "codeword=1;message=2;errors=0" {
		t.Fatal("decoded")
	}
	if err := checkRoom("out", []uint32{0, 0}, 3); !errors.Is(err, ErrBufferTooSmall) {
		t.Fatal(err)
	}
	if err := checkRoom("out", []uint32{0, 0, 0}, 3); err != nil {
		t.Fatal(err)
	}
}
