# ricemath-finite-fields-codes

**Languages:** [Rust](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/under-construction.md#java) | [Ada](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/under-construction.md#fortran) | [Fortran](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/cobol/README.md)

## In plain words

This library does exact arithmetic with small number systems that wrap around, and it builds codes that repair damaged data. Data on a disc, a QR code or a radio link can lose a few symbols. A code adds extra symbols to the data, so that the receiver can find the damage and put the data right again. For example, you can encode 4 data bits as 7 bits. If the receiver gets one of the 7 bits wrong, the library finds which bit is wrong and gives back the right 4 bits. Engineers, students and teachers of coding theory use it. So do people who need exact results and not rounded ones. All results are whole numbers, so they are always exact.

## Words to know

- **Prime:** a whole number above 1 that only 1 and itself divide, such as 2, 3, 5 and 7.
- **Finite field:** a set of numbers with a fixed size in which you can add, subtract, multiply and divide, and the results stay in the set.
- **Modulus:** the prime `p` where the numbers wrap around, so that in the field of 7 the number 7 is the same as 0.
- **Extension field:** a larger finite field that you build from a small field and a polynomial.
- **Polynomial:** a sum of powers of `x` with a number in front of each power, for example `1 + 2x + 3x^2`. Here you write it as a list of numbers, lowest power first.
- **Coefficient:** one number in front of a power of `x`.
- **Degree:** the highest power of `x` that has a coefficient that is not zero.
- **Irreducible polynomial:** a polynomial that you cannot write as a product of two smaller polynomials, like a prime number.
- **Primitive polynomial:** an irreducible polynomial whose root makes all non-zero elements of the extension field by repeated multiplication.
- **Factor:** to split a polynomial into a product of smaller polynomials.
- **Code:** a rule that adds extra symbols to data, so that damage can be found and repaired.
- **Codeword:** one valid word of a code, that is, the data together with its extra symbols.
- **Message:** the data before you encode it.
- **Syndrome:** a short check value that is zero when a word is a valid codeword, and that points to the damage when it is not.
- **Decode:** to find the original message in a word that may have damage.
- **Hamming code, BCH code, Reed-Solomon code, Reed-Muller code:** four common families of codes.
- **Bound:** a limit that says how good a code can be at best.
- **Weight:** the number of symbols in a word that are not zero.
- **Weight distribution:** how many codewords have each weight.

## Prime fields

### Fp::new

**In plain words:** Makes a number system that wraps around at a prime number. You need it first, before you do any other field work.

**Inputs:** `p`, a prime number from 2 to 4294967295 (it must fit in 32 bits).

**Result:** A field value for arithmetic modulo `p`.

**It fails when:** `p` is not a prime.

**Method:** It tests `p` with a primality test and stores it.

### Fp::modulus

**In plain words:** Tells you the prime that the field wraps around at. You need it when you must loop over all numbers of the field.

**Inputs:** A field.

**Result:** The prime `p`.

**It fails when:** It does not fail.

**Method:** It returns the stored value.

### Fp::reduce

**In plain words:** Brings any large whole number into the field. The answer is the remainder after you divide by the prime.

**Inputs:** `a`, a whole number from 0 to 2^64 - 1.

**Result:** A number from 0 to `p` - 1.

**It fails when:** It does not fail.

**Method:** It takes the remainder of `a` divided by `p`.

### Fp::add

**In plain words:** Adds two numbers of the field. The answer wraps around at the prime.

**Inputs:** `a` and `b`, each from 0 to `p` - 1.

**Result:** A number from 0 to `p` - 1.

**It fails when:** It does not fail.

**Method:** It adds with a wide integer and reduces the sum.

### Fp::sub

**In plain words:** Subtracts one number of the field from another. The answer wraps around at the prime, so it is never negative.

**Inputs:** `a` and `b`, each from 0 to `p` - 1.

**Result:** A number from 0 to `p` - 1.

**It fails when:** It does not fail.

**Method:** It adds `p` to `a`, subtracts `b` and reduces the result.

### Fp::neg

**In plain words:** Gives the number that you add to the input to get zero.

**Inputs:** `a`, from 0 to `p` - 1.

**Result:** A number from 0 to `p` - 1.

**It fails when:** It does not fail.

**Method:** It returns `p` - `a`, or 0 when `a` is 0.

### Fp::mul

**In plain words:** Multiplies two numbers of the field. The answer wraps around at the prime.

**Inputs:** `a` and `b`, each from 0 to `p` - 1.

**Result:** A number from 0 to `p` - 1.

**It fails when:** It does not fail.

**Method:** It multiplies with a wide integer and reduces the product.

### Fp::pow

**In plain words:** Multiplies a number by itself many times, and keeps the answer in the field. You need it for large powers that you cannot do by hand.

**Inputs:** `a`, from 0 to `p` - 1; `e`, the power, a whole number from 0 to 2^64 - 1.

**Result:** A number from 0 to `p` - 1. Any number to the power 0 gives 1.

**It fails when:** It does not fail.

**Method:** It uses repeated squaring.

### Fp::inv

**In plain words:** Finds the number that you multiply by the input to get 1. You need it when you want to divide.

**Inputs:** `a`, from 0 to `p` - 1.

**Result:** A number from 1 to `p` - 1.

**It fails when:** `a` is 0, because zero has no inverse.

**Method:** It uses the extended Euclidean algorithm.

### Fp::div

**In plain words:** Divides one number of the field by another. The answer is exact and it stays in the field.

**Inputs:** `a` and `b`, each from 0 to `p` - 1.

**Result:** A number from 0 to `p` - 1.

**It fails when:** `b` is 0.

**Method:** It multiplies `a` by the inverse of `b`.

### Fp::order

**In plain words:** Tells you how many times you must multiply a number by itself to get 1. It helps you to find numbers that make good codes.

**Inputs:** `a`, from 1 to `p` - 1.

**Result:** A whole number from 1 to `p` - 1 that divides `p` - 1.

**It fails when:** `a` is 0.

**Method:** It starts from `p` - 1 and removes each prime factor that it can.

### Fp::primitive_root

**In plain words:** Finds a number whose powers make every non-zero number of the field. You need it to build codes that use all the field.

**Inputs:** A field.

**Result:** The smallest primitive root, a number from 1 to `p` - 1.

**It fails when:** It does not fail.

**Method:** It tests the candidates in order with the prime factors of `p` - 1.

### is_prime

**In plain words:** Tells you if a number is a prime. You need it before you make a field.

**Inputs:** `n`, a whole number from 0 to 4294967295.

**Result:** True when `n` is a prime, and false if not.

**It fails when:** It does not fail.

**Method:** It uses a fixed set of bases in the Miller-Rabin test, which is exact for all 32-bit numbers.

## Polynomials over a prime field

All polynomial functions take a field and lists of coefficients, lowest power first. Each coefficient is below `p`. A polynomial has at most 65 coefficients (degree at most 64).

### poly::degree

**In plain words:** Tells you the highest power of `x` in a polynomial. The zero polynomial has no degree.

**Inputs:** `a`, a list of coefficients.

**Result:** The degree, or nothing for the zero polynomial.

**It fails when:** It does not fail.

**Method:** It finds the last coefficient that is not zero.

### poly::add

**In plain words:** Adds two polynomials.

**Inputs:** A field; `a` and `b`, lists of coefficients below `p`; `out`, a list to hold the answer.

**Result:** The length of the answer, written to `out`.

**It fails when:** An input is not valid, or `out` is too short.

**Method:** It adds the coefficients one by one.

### poly::sub

**In plain words:** Subtracts one polynomial from another.

**Inputs:** A field; `a` and `b`, lists of coefficients below `p`; `out`, a list to hold the answer.

**Result:** The length of the answer, written to `out`.

**It fails when:** An input is not valid, or `out` is too short.

**Method:** It subtracts the coefficients one by one.

### poly::scale

**In plain words:** Multiplies each coefficient of a polynomial by one number.

**Inputs:** A field; `a`, a list of coefficients below `p`; `c`, a number below `p`; `out`, a list to hold the answer.

**Result:** The length of the answer, written to `out`.

**It fails when:** An input is not valid, or `out` is too short.

**Method:** It multiplies each coefficient by `c`.

### poly::mul

**In plain words:** Multiplies two polynomials.

**Inputs:** A field; `a` and `b`, lists of coefficients below `p`; `out`, a list to hold the answer.

**Result:** The length of the answer, written to `out`.

**It fails when:** An input is not valid, the answer has a degree above 64, or `out` is too short.

**Method:** It uses the school method, with a sum for each power.

### poly::div_rem

**In plain words:** Divides one polynomial by another and gives the quotient and the remainder. You need it for long division, as with whole numbers.

**Inputs:** A field; `a`, the polynomial to divide; `b`, the divisor, not zero; `quotient` and `remainder`, lists to hold the answers.

**Result:** The lengths of the quotient and of the remainder.

**It fails when:** `b` is the zero polynomial, an input is not valid, or an output list is too short.

**Method:** It uses polynomial long division.

### poly::rem

**In plain words:** Gives the remainder when you divide one polynomial by another.

**Inputs:** A field; `a`, the polynomial to divide; `b`, the divisor, not zero; `out`, a list to hold the answer.

**Result:** The length of the remainder, written to `out`.

**It fails when:** `b` is the zero polynomial, an input is not valid, or `out` is too short.

**Method:** It does long division and keeps the remainder.

### poly::monic

**In plain words:** Scales a polynomial so that its highest coefficient is 1. You need it to compare polynomials in a standard form.

**Inputs:** A field; `a`, a list of coefficients below `p`; `out`, a list to hold the answer.

**Result:** The length of the answer, written to `out`.

**It fails when:** An input is not valid, or `out` is too short.

**Method:** It multiplies by the inverse of the highest coefficient.

### poly::gcd

**In plain words:** Finds the largest polynomial that divides two polynomials. You need it to find out if two polynomials share a factor.

**Inputs:** A field; `a` and `b`, lists of coefficients below `p`; `out`, a list to hold the answer.

**Result:** The length of the answer (a monic polynomial), written to `out`.

**It fails when:** An input is not valid, or `out` is too short.

**Method:** It uses the Euclidean algorithm.

### poly::eval

**In plain words:** Puts a number into a polynomial and gives the result. You need it to check if a number is a root.

**Inputs:** A field; `a`, a list of coefficients below `p`; `x`, a number below `p`.

**Result:** A number from 0 to `p` - 1.

**It fails when:** An input is not valid.

**Method:** It uses Horner's rule.

### poly::derivative

**In plain words:** Gives the slope polynomial of a polynomial, that is, its formal derivative. You need it to find repeated factors.

**Inputs:** A field; `a`, a list of coefficients below `p`; `out`, a list to hold the answer.

**Result:** The length of the answer, written to `out`.

**It fails when:** An input is not valid, or `out` is too short.

**Method:** It multiplies each coefficient by its power and lowers the power by 1.

### poly::mul_mod

**In plain words:** Multiplies two polynomials and keeps only the remainder after division by a third one. The answer stays small.

**Inputs:** A field; `a` and `b`, lists of coefficients below `p`; `m`, the modulus polynomial, not zero; `out`, a list to hold the answer.

**Result:** The length of the answer, written to `out`.

**It fails when:** `m` is the zero polynomial, an input is not valid, or `out` is too short.

**Method:** It multiplies and then takes the remainder.

### poly::pow_mod

**In plain words:** Raises a polynomial to a large power and keeps only the remainder after division by another polynomial.

**Inputs:** A field; `a`, a list of coefficients below `p`; `e`, the power, from 0 to 2^64 - 1; `m`, the modulus polynomial, not zero; `out`, a list to hold the answer.

**Result:** The length of the answer, written to `out`.

**It fails when:** `m` is the zero polynomial, an input is not valid, or `out` is too short.

**Method:** It uses repeated squaring with a remainder at each step.

## Extension fields

An extension field element is a list of coefficients below `p`. The list has the length of the degree `m` of the modulus, lowest power first. The degree is from 1 to 32.

### ExtField::new

**In plain words:** Makes a larger number system from a small field and a polynomial. You need it when a prime field is too small.

**Inputs:** A field; `modulus`, a monic polynomial (highest coefficient 1) of degree 1 to 32 with coefficients below `p`.

**Result:** An extension field value.

**It fails when:** The modulus is not monic, its degree is outside 1 to 32, a coefficient is not below `p`, or the polynomial is not irreducible.

**Method:** It checks the polynomial and stores it.

### ExtField::add

**In plain words:** Adds two elements of an extension field.

**Inputs:** `a` and `b`, elements of the field; `out`, a list of `m` places.

**Result:** The sum, written to `out`.

**It fails when:** An input has a wrong length or a coefficient that is not below `p`, or `out` is too short.

**Method:** It adds the coefficients one by one.

### ExtField::sub

**In plain words:** Subtracts one element of an extension field from another.

**Inputs:** `a` and `b`, elements of the field; `out`, a list of `m` places.

**Result:** The difference, written to `out`.

**It fails when:** An input has a wrong length or a coefficient that is not below `p`, or `out` is too short.

**Method:** It subtracts the coefficients one by one.

### ExtField::mul

**In plain words:** Multiplies two elements of an extension field.

**Inputs:** `a` and `b`, elements of the field; `out`, a list of `m` places.

**Result:** The product, written to `out`.

**It fails when:** An input has a wrong length or a coefficient that is not below `p`, or `out` is too short.

**Method:** It multiplies the polynomials and takes the remainder by the modulus.

### ExtField::inv

**In plain words:** Finds the element that you multiply by the input to get 1. You need it to divide.

**Inputs:** `a`, an element of the field; `out`, a list of `m` places.

**Result:** The inverse, written to `out`.

**It fails when:** `a` is zero, or an input is not valid.

**Method:** It uses the extended Euclidean algorithm for polynomials.

### ExtField::pow

**In plain words:** Multiplies an element by itself many times.

**Inputs:** `a`, an element of the field; `e`, the power, from 0 to 2^64 - 1; `out`, a list of `m` places.

**Result:** The power, written to `out`.

**It fails when:** An input is not valid, or `out` is too short.

**Method:** It uses repeated squaring.

### ExtField::frobenius

**In plain words:** Raises an element to the power `p`. This map keeps sums and products, and you need it to study roots of polynomials.

**Inputs:** `a`, an element of the field; `out`, a list of `m` places.

**Result:** The element to the power `p`, written to `out`.

**It fails when:** An input is not valid, or `out` is too short.

**Method:** It uses the power function with the exponent `p`.

### ExtField::trace

**In plain words:** Gives one number of the small field that sums up an element of the large field.

**Inputs:** `a`, an element of the field.

**Result:** A number from 0 to `p` - 1.

**It fails when:** An input is not valid.

**Method:** It adds the element and its images under the Frobenius map.

### ExtField::norm

**In plain words:** Gives one number of the small field that is the product of an element and its conjugates.

**Inputs:** `a`, an element of the field.

**Result:** A number from 0 to `p` - 1.

**It fails when:** An input is not valid.

**Method:** It multiplies the element by its images under the Frobenius map.

### ExtField::min_poly

**In plain words:** Finds the smallest polynomial over the small field that has the element as a root. You need it to build BCH codes.

**Inputs:** `a`, an element of the field; `out`, a list that holds the polynomial.

**Result:** The length of the polynomial, written to `out`.

**It fails when:** An input is not valid, or `out` is too short.

**Method:** It multiplies the factors `x` minus each conjugate of the element.

### ExtField::order

**In plain words:** Tells you how many times you must multiply an element by itself to get 1.

**Inputs:** `a`, a non-zero element of the field.

**Result:** A whole number.

**It fails when:** `a` is zero, or an input is not valid.

**Method:** It starts from the size of the group and removes each prime factor that it can.

## Factoring and irreducible polynomials

### is_irreducible

**In plain words:** Tells you if a polynomial can be split into smaller polynomials. You need it to check a modulus for an extension field.

**Inputs:** A field; `f`, a list of coefficients below `p`, with degree from 1 to 64.

**Result:** True or false.

**It fails when:** The degree of `f` is below 1, or a coefficient is not below `p`.

**Method:** It uses the test of Rabin with powers of `x`.

### order_of_x

**In plain words:** Tells you how many times you must multiply `x` by itself, modulo a polynomial, to get 1.

**Inputs:** A field; `f`, a polynomial with a non-zero constant coefficient.

**Result:** A whole number.

**It fails when:** An input is not valid, or `x` has no order modulo `f`.

**Method:** It finds the order from the prime factors of the size of the group.

### is_primitive

**In plain words:** Tells you if a polynomial is irreducible and if its root makes every non-zero element. You need it for the longest codes.

**Inputs:** A field; `f`, a list of coefficients below `p`, with degree `m` from 1 to 64.

**Result:** True or false.

**It fails when:** An input is not valid.

**Method:** It tests if `f` is irreducible and if `x` has the largest possible order.

### first_irreducible

**In plain words:** Finds the first irreducible polynomial of a given degree. You need it when you want some modulus and you do not mind which.

**Inputs:** A field; `m`, the degree, from 1 to 64; `out`, a list of at least `m` + 1 places.

**Result:** The length of the polynomial, written to `out`.

**It fails when:** `m` is outside 1 to 64, or `out` is too short.

**Method:** It tries monic polynomials in order and tests each one.

### first_primitive

**In plain words:** Finds the first primitive polynomial of a given degree.

**Inputs:** A field; `m`, the degree, from 1 to 64; `out`, a list of at least `m` + 1 places.

**Result:** The length of the polynomial, written to `out`.

**It fails when:** `m` is outside 1 to 64, or `out` is too short.

**Method:** It tries monic polynomials in order and tests each one.

### squarefree_factorization

**In plain words:** Splits a polynomial into parts that have no repeated factor. You need it as the first step of factoring.

**Inputs:** A field; `f`, a non-zero polynomial; `out`, a list of factor entries.

**Result:** The number of entries written to `out`. Each entry holds a polynomial and a multiplicity.

**It fails when:** An input is not valid, or `out` is too short.

**Method:** It uses the derivative and the gcd, and takes the p-th root when needed.

### distinct_degree_factorization

**In plain words:** Groups the factors of a polynomial by their degree. You need it as the second step of factoring.

**Inputs:** A field; `f`, a non-zero polynomial without a repeated factor; `out`, a list of factor entries.

**Result:** The number of entries written to `out`.

**It fails when:** `f` has a repeated factor, an input is not valid, or `out` is too short.

**Method:** It takes the gcd of `f` with `x` to the power `p^d` minus `x`, for each degree `d`.

### equal_degree_factorization

**In plain words:** Splits a polynomial whose factors all have the same degree into those factors. You need it as the last step of factoring.

**Inputs:** A field; `f`, a non-constant polynomial without a repeated factor; `d`, the degree of each factor, which divides the degree of `f`; `out`, a list of factor entries.

**Result:** The number of factors written to `out`.

**It fails when:** `f` is constant, `d` does not divide the degree of `f`, the factors do not all have degree `d`, or `out` is too short.

**Method:** It uses the Cantor-Zassenhaus method with powers and gcds.

### factor

**In plain words:** Splits a polynomial into its irreducible parts, with the number of times each part occurs. It answers the question: what is this polynomial made of?

**Inputs:** A field; `f`, a non-zero polynomial of degree at most 64; `out`, a list of factor entries.

**Result:** The number of entries written to `out`.

**It fails when:** An input is not valid, or `out` is too short.

**Method:** It runs the three steps in order: square-free, distinct-degree and equal-degree.

## Hamming codes

All Hamming functions work on bit patterns that you pass as a whole number. Bit 0 is the lowest bit. The size parameter `r` is from 2 to 6.

### hamming_encode

**In plain words:** Turns a short message into a longer word with check bits. It lets the receiver find and repair one wrong bit.

**Inputs:** `r`, the number of check bits, from 2 to 6; `message`, a number with `2^r - r - 1` bits.

**Result:** A codeword of `2^r - 1` bits.

**It fails when:** `r` is outside 2 to 6, or `message` has too many bits.

**Method:** It places the data bits and sets each check bit to the parity of its group.

### hamming_syndrome

**In plain words:** Computes a check number for a received word. A zero means no error was found. Any other number is the place of the wrong bit.

**Inputs:** `r`, from 2 to 6; `word`, a number with `2^r - 1` bits.

**Result:** A number from 0 to `2^r - 1`.

**It fails when:** `r` is outside 2 to 6, or `word` has too many bits.

**Method:** It adds, with exclusive or, the positions of all bits that are set.

### hamming_decode

**In plain words:** Repairs a received word that has at most one wrong bit, and gives back the message.

**Inputs:** `r`, from 2 to 6; `word`, a number with `2^r - 1` bits.

**Result:** The message, the repaired codeword and the number of repaired bits.

**It fails when:** `r` is outside 2 to 6, or `word` has too many bits.

**Method:** It computes the syndrome and flips the bit that it points to.

### extended_hamming_encode

**In plain words:** Like the Hamming encoder, but it adds one more check bit. The receiver can then also see that two bits are wrong.

**Inputs:** `r`, from 2 to 6; `message`, a number with `2^r - r - 1` bits.

**Result:** A codeword of `2^r` bits.

**It fails when:** `r` is outside 2 to 6, or `message` has too many bits.

**Method:** It encodes with Hamming and adds an overall parity bit.

### extended_hamming_decode

**In plain words:** Repairs one wrong bit and reports when two bits are wrong, which it cannot repair.

**Inputs:** `r`, from 2 to 6; `word`, a number with `2^r` bits.

**Result:** The message, the repaired codeword and the number of repaired bits.

**It fails when:** `r` is outside 2 to 6, `word` has too many bits, or two bits are wrong (a decoding failure).

**Method:** It compares the syndrome with the overall parity.

## BCH codes

BCH functions work on binary words. The length is `n = 2^m - 1`, and `m` is from 2 to 6.

### bch_generator

**In plain words:** Gives the polynomial that all words of a BCH code share. You need it to build the code.

**Inputs:** `m`, from 2 to 6; `prim`, a primitive polynomial of degree `m`, written as bits; `t`, the number of bit errors to repair.

**Result:** The generator polynomial, written as bits.

**It fails when:** `m` is outside 2 to 6, `prim` is not a primitive polynomial of degree `m`, or the generator degree is not below `n`.

**Method:** It multiplies the minimal polynomials of the first `2t` powers of the root.

### bch_dimension

**In plain words:** Tells you how many message bits one word of a BCH code holds.

**Inputs:** `m`, from 2 to 6; `prim`, a primitive polynomial of degree `m`; `t`, the number of errors to repair.

**Result:** The number of message bits, `n` minus the degree of the generator.

**It fails when:** The code is not valid, as for the generator.

**Method:** It subtracts the generator degree from `n`.

### bch_encode

**In plain words:** Turns a message into a BCH codeword that can survive a few wrong bits.

**Inputs:** `m`, from 2 to 6; `prim`; `t`; `message`, a number below `2^k`, where `k` is the dimension.

**Result:** A codeword of `n` bits.

**It fails when:** The code is not valid, or the message is too large.

**Method:** It shifts the message, divides by the generator and appends the remainder.

### bch_syndromes

**In plain words:** Computes the check values of a received word. They are all zero when the word is a codeword.

**Inputs:** `m`, from 2 to 6; `prim`; `t`; `word`, a number below `2^n`; `out`, a list for `2t` values.

**Result:** The values, written to `out`.

**It fails when:** The code is not valid, the word is too large, or `out` is too short.

**Method:** It puts the powers of the root into the word polynomial.

### bch_decode

**In plain words:** Repairs a received word that has up to `t` wrong bits, and gives back the message.

**Inputs:** `m`, from 2 to 6; `prim`; `t`; `word`, a number below `2^n`.

**Result:** The message, the repaired codeword and the number of repaired bits.

**It fails when:** The code is not valid, the word is too large, or there are more than `t` wrong bits.

**Method:** It finds the error positions from the syndromes and flips those bits.

## Reed-Solomon codes

Reed-Solomon functions work on lists of symbols. Each symbol is a number below the prime `p`. The length `n` is from 2 to 64, and `alpha` is a number whose order is exactly `n`.

### rs_generator

**In plain words:** Gives the polynomial that all words of a Reed-Solomon code share.

**Inputs:** A field; `n`, the length, from 2 to 64; `k`, the number of message symbols, from 1 to `n` - 1; `alpha`, a number of order `n`; `out`, a list of `n - k + 1` places.

**Result:** The generator polynomial, written to `out`.

**It fails when:** `n` or `k` is outside its range, `alpha` is 0 or does not have order `n`, or `out` is too short.

**Method:** It multiplies the factors `x` minus a power of `alpha`.

### rs_encode

**In plain words:** Turns a message into a Reed-Solomon codeword. The check symbols come first, then the message.

**Inputs:** A field; `n`; `k`; `alpha`; `message`, `k` symbols below `p`; `out`, a list of `n` places.

**Result:** The codeword, written to `out`.

**It fails when:** The code is not valid, a symbol is not below `p`, or `out` is too short.

**Method:** It divides the shifted message by the generator and subtracts the remainder.

### rs_syndromes

**In plain words:** Computes the check values of a received word. They are all zero when the word has no damage.

**Inputs:** A field; `n`; `k`; `alpha`; `word`, `n` symbols below `p`; `out`, a list of `n - k` places.

**Result:** The values, written to `out`.

**It fails when:** The code is not valid, the word has a wrong length or symbol, or `out` is too short.

**Method:** It puts the powers of `alpha` into the word polynomial.

### rs_decode

**In plain words:** Repairs a received word that has up to `(n - k) / 2` wrong symbols.

**Inputs:** A field; `n`; `k`; `alpha`; `word`, `n` symbols below `p`; `out`, a list of `n` places.

**Result:** The number of repaired symbols. The repaired word is in `out`.

**It fails when:** The code is not valid, the word is not valid, `out` is too short, or there are too many wrong symbols (a decoding failure).

**Method:** It finds the error locator with the Berlekamp-Massey method, and finds the error values with the Forney method.

## Reed-Muller codes

Reed-Muller functions work on binary words. The parameter `m` is from 1 to 6, and `r` is from 0 to `m`.

### rm_dimension

**In plain words:** Tells you how many message bits one word of a Reed-Muller code holds.

**Inputs:** `r`, from 0 to `m`; `m`, from 1 to 6.

**Result:** The number of message bits.

**It fails when:** `m` is outside 1 to 6, or `r` is above `m`.

**Method:** It adds the binomial numbers of `m` choose `i`, for `i` from 0 to `r`.

### rm_generator

**In plain words:** Gives the rows that make up the code. Any sum of rows is a codeword.

**Inputs:** `r`; `m`; `rows`, a list of places for the rows.

**Result:** The number of rows, written to `rows`. Each row is a number of `2^m` bits.

**It fails when:** `r` or `m` is outside its range, or `rows` is too short.

**Method:** It makes one row for each product of at most `r` variables.

### rm_encode

**In plain words:** Turns a message into a Reed-Muller codeword.

**Inputs:** `r`; `m`; `message`, a number below `2^k`.

**Result:** A codeword of `2^m` bits.

**It fails when:** `r` or `m` is outside its range, or the message is too large.

**Method:** It adds the rows of the generator that the message bits select.

### rm_decode

**In plain words:** Repairs a received word that has some wrong bits, and gives back the message.

**Inputs:** `r`; `m`; `word`, a number below `2^(2^m)`.

**Result:** The message, the repaired codeword and the number of repaired bits.

**It fails when:** `r` or `m` is outside its range, the word is too large, or there are too many wrong bits (a decoding failure).

**Method:** It uses majority votes, one level after the other.

## Bounds on codes

A bound tells you the best a code can do. The input `q` is the number of symbols (at least 2), `n` is the length and `d` is the least distance between two codewords.

### sphere_volume

**In plain words:** Counts the words that differ from a given word in at most `r` places.

**Inputs:** `q`, at least 2; `n`, a length from 0; `r`, from 0 to `n`.

**Result:** A whole number.

**It fails when:** `q` is below 2, `r` is above `n`, or the result is too large for a 128-bit number.

**Method:** It sums `n` choose `i` times `(q - 1)^i`, for `i` from 0 to `r`.

### singleton_bound

**In plain words:** Tells you the most codewords that a code of a given length and distance can have, by a simple rule.

**Inputs:** `q`, at least 2; `n`, at least 1; `d`, from 1 to `n`.

**Result:** The largest number of codewords, `q^(n - d + 1)`.

**It fails when:** An input is outside its range, or the result is too large.

**Method:** It computes the power.

### hamming_bound

**In plain words:** Tells you the most codewords that a code can have if the spheres around the codewords must not overlap.

**Inputs:** `q`, at least 2; `n`, at least 1; `d`, from 1 to `n`.

**Result:** The largest number of codewords.

**It fails when:** An input is outside its range, or the result is too large.

**Method:** It divides `q^n` by the sphere volume of radius `(d - 1) / 2`, rounded down.

### gilbert_varshamov_bound

**In plain words:** Tells you how many codewords a code can surely have. A code of this size always exists.

**Inputs:** `q`, at least 2; `n`, at least 1; `d`, from 1 to `n`.

**Result:** A whole number.

**It fails when:** An input is outside its range, or the result is too large.

**Method:** It divides `q^n` by the sphere volume of radius `d - 1`, rounded up.

### plotkin_bound

**In plain words:** Tells you the most codewords of a binary code when the distance is large.

**Inputs:** `n`, at least 1; `d`, from 1 to `n`.

**Result:** The largest number of codewords.

**It fails when:** An input is outside its range, or the bound does not hold for these values.

**Method:** It uses the Plotkin formula for `2d > n`.

### griesmer_length

**In plain words:** Tells you the shortest length that a code with `k` message symbols and distance `d` can have.

**Inputs:** `q`, at least 2; `k`, at least 1; `d`, at least 1.

**Result:** The least length.

**It fails when:** An input is outside its range, or the result is too large.

**Method:** It sums `d` divided by `q^i`, rounded up, for `i` from 0 to `k` - 1.

## Weights and duals

### weight_distribution

**In plain words:** Counts how many codewords have each number of non-zero symbols. It shows how good a code is.

**Inputs:** A field; `n`, from 1 to 64; `k`, from 1 to `n`; `generator`, `k` times `n` symbols below `p`; `out`, a list of `n + 1` places.

**Result:** The counts, written to `out`. Place `i` holds the number of codewords of weight `i`.

**It fails when:** An input is outside its range, there are too many codewords, or `out` is too short.

**Method:** It makes every codeword from the generator rows and counts its weight.

### krawtchouk

**In plain words:** Computes a number that you need to move between a code and its dual code.

**Inputs:** `q`, at least 2; `n`, from 0 to 64; `j`, from 0 to `n`; `x`, from 0 to `n`.

**Result:** A whole number, which can be negative.

**It fails when:** An input is outside its range, or the result is too large.

**Method:** It sums products of binomial numbers with signs.

### macwilliams

**In plain words:** Gives the weight counts of the dual code when you know the weight counts of the code.

**Inputs:** `q`, at least 2; `n`, from 0 to 64; `k`, the dimension; `a`, the counts of the code, `n + 1` places; `out`, a list of `n + 1` places.

**Result:** The counts of the dual code, written to `out`.

**It fails when:** An input is outside its range, `a` is not a valid count list, or `out` is too short.

**Method:** It applies the MacWilliams transform with Krawtchouk numbers.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
