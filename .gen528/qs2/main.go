// Command qs prints the errors that NewFp returns for a modulus that is not prime.
package main

import (
	"errors"
	"fmt"

	finitefieldscodes "ricemath.com/finite-fields-codes"
)

func main() {
	_, err := finitefieldscodes.NewFp(4)
	show(err)
	show(errors.Is(err, finitefieldscodes.ErrInvalidInput))
	var bad *finitefieldscodes.InvalidInputError
	if errors.As(err, &bad) {
		show(bad.Name)
	}
}

func show(a ...any) {
	_, _ = fmt.Println(a...)
}
