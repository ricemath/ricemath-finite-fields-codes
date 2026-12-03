package finitefieldscodes_test

import (
	"errors"
	"fmt"

	finitefieldscodes "github.com/ricemath/ricemath-finite-fields-codes-rust/go"
)

func ExampleIsPrime() {
	// docs:start
	fmt.Printf("IsPrime(0) = %t\n", finitefieldscodes.IsPrime(0))
	// docs:end

	// Output:
	// IsPrime(0) = false
}

func ExampleDegree() {
	fmt.Printf("Degree([]) = %d\n", finitefieldscodes.Degree([]uint32{}))
	// Output:
	// Degree([]) = -1
}

func ExampleBchDecode() {
	decoded, err := finitefieldscodes.BchDecode(2, 7, 1, 7)
	if err != nil {
		fmt.Printf("decode: %v\n", err)
		return
	}
	fmt.Printf("codeword=%d message=%d errors=%d\n", decoded.Codeword, decoded.Message, decoded.Errors)
	// Output:
	// codeword=7 message=1 errors=0
}

func ExampleHammingEncode() {
	word, err := finitefieldscodes.HammingEncode(2, 0)
	if err != nil {
		fmt.Printf("encode: %v\n", err)
		return
	}
	fmt.Printf("HammingEncode(2, 0) = %d\n", word)
	// Output:
	// HammingEncode(2, 0) = 0
}

func Example_errors() {
	// docs:start
	_, err := finitefieldscodes.NewFp(0)
	fmt.Printf("invalid input: %t\n", errors.Is(err, finitefieldscodes.ErrInvalidInput))
	var input *finitefieldscodes.InvalidInputError
	if errors.As(err, &input) {
		fmt.Printf("argument=%s reason=%s\n", input.Name, input.Reason)
	}
	fmt.Printf("error: %v\n", err)
	// docs:end

	// Output:
	// invalid input: true
	// argument=p reason=must be a prime
	// error: invalid input p: must be a prime
}
