package main

import (
	"errors"
	"fmt"

	finitefieldscodes "ricemath.com/finite-fields-codes"
)

func main() {
	_, err := finitefieldscodes.NewFp(4)
	fmt.Println(err)
	fmt.Println(errors.Is(err, finitefieldscodes.ErrInvalidInput))
	var bad *finitefieldscodes.InvalidInputError
	if errors.As(err, &bad) {
		fmt.Println(bad.Name)
	}
}
