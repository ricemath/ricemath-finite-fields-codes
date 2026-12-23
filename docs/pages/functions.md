# ricemath-finite-fields-codes

**Languages:** [Rust](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/cobol/README.md)

## In plain words

This library calculates exact answers in small number systems that wrap around.
It also adds extra information to data so that a receiver can repair a limited amount of damage.

**What you can do with it**

- [Add, multiply and divide numbers that wrap around](#prime-fields) in a <abbr title="A finite field is a fixed-size number system with addition, subtraction, multiplication and division by non-zero elements.">finite field</abbr>.
- [Calculate with lists that describe powers of x](#polynomials-over-a-prime-field), called <abbr title="A polynomial is a sum of powers of a variable, each multiplied by a number.">polynomials</abbr>.
- [Build a larger number system](#extension-fields), called an <abbr title="An extension field is a larger finite field containing the starting field.">extension field</abbr>.
- [Split a polynomial into smaller parts](#factoring-and-irreducible-polynomials), or <abbr title="To factor a polynomial is to write it as a product of smaller polynomials.">factor</abbr> it.
- [Repair a wrong bit with a <abbr title="A Hamming code adds check bits that let a decoder repair one wrong bit.">Hamming code</abbr>](#hamming-codes), or use [<abbr title="A BCH code uses a polynomial to add checks for repairing a chosen number of bit errors.">BCH</abbr>](#bch-codes), [<abbr title="A Reed-Solomon code adds field symbols that let a decoder repair wrong symbols.">Reed-Solomon</abbr>](#reed-solomon-codes) and [<abbr title="A Reed-Muller code forms binary words by evaluating products of variables.">Reed-Muller</abbr>](#reed-muller-codes) <abbr title="A code adds extra symbols to data so that damage can be found and repaired within its limits.">codes</abbr> for other supported sizes.
- [Count non-zero <abbr title="A symbol is one entry in a word, either a bit or a number below the field prime.">symbols</abbr>](#weights-and-duals) and [check limits on code size](#bounds-on-codes).

**Who uses it**

- Communications engineers study how extra symbols can repair damage on a radio link.
- Storage engineers test small examples of recovery from damaged data on a disc.
- Coding-theory researchers compare small codes and their limits.
- Mathematics instructors show students exact calculations without rounding.

These are small examples for study and testing.
The functions do not read discs, scan QR codes or send radio signals.

**Main topics**

The English Wikipedia links below are reading aids, not mathematical citations for this library.

- [Finite fields](https://en.wikipedia.org/wiki/Finite_field) keep arithmetic within a fixed set of numbers.
- [Polynomials](https://en.wikipedia.org/wiki/Polynomial) describe sums of powers using lists of numbers.
- [Field extensions](https://en.wikipedia.org/wiki/Field_extension) build larger number systems from smaller ones.
- [Polynomial factorization](https://en.wikipedia.org/wiki/Factorization_of_polynomials_over_finite_fields) splits a polynomial into pieces that multiply back to the original.
- [Error correction](https://en.wikipedia.org/wiki/Error_correction_code) adds information that helps repair damaged data.
- [Hamming codes](https://en.wikipedia.org/wiki/Hamming_code) repair one wrong bit in the supported <abbr title="Binary means using only the symbols 0 and 1.">binary</abbr> words.
- [BCH codes](https://en.wikipedia.org/wiki/BCH_code) use a polynomial to protect a chosen number of bits.
- [Reed-Solomon codes](https://en.wikipedia.org/wiki/Reed%E2%80%93Solomon_error_correction) protect lists of symbols rather than just individual bits.
- [Reed-Muller codes](https://en.wikipedia.org/wiki/Reed%E2%80%93Muller_code) build binary words by evaluating products of variables.
- [<abbr title="A code bound limits possible code size or length, or guarantees that some code reaches a stated size.">Code bounds</abbr>](https://en.wikipedia.org/wiki/Singleton_bound) put limits on how many protected words can fit at a chosen separation.
- [<abbr title="A weight enumerator records how many codewords have each weight, also called the weight distribution.">Weight enumerators</abbr>](https://en.wikipedia.org/wiki/Enumerator_polynomial) count protected words by their numbers of non-zero symbols, called their <abbr title="Weight is the number of non-zero symbols in a word.">weight</abbr>.
- [<abbr title="A dual code contains the words whose dot product with every original codeword is zero in the field.">Dual codes</abbr>](https://en.wikipedia.org/wiki/Dual_code) describe the checks that every protected word must satisfy.

For example, Hamming encoding turns 4 data bits into 7 bits.
If one of those 7 bits is wrong, the decoder recovers the original 4 bits.
Students and teachers can use this example to study coding theory.

**Worked example**

In the field of 7, `5 + 4` wraps from 9 to 2.
This is the same example as `Fp::add` in the implementation:

```rust
use ricemath_finite_fields_codes::Fp;
let field = Fp::new(7).unwrap();
assert_eq!(field.add(5, 4), 2);
```

All answers are exact integers.
There is no rounding or <abbr title="Floating-point arithmetic stores numbers with a limited number of significant digits.">floating-point arithmetic</abbr>.
The library uses fixed small sizes and <abbr title="Output space is memory that the caller supplies for a function to write its answer.">caller-provided output space</abbr>.
It needs no other library and can run without an <abbr title="An operating system manages a computer and runs its programs.">operating system</abbr>.
See each function below for its inputs, limits and failure conditions.

## Words to know

These links are reading aids, separate from the library's mathematical citations.

- **[Prime](https://en.wikipedia.org/wiki/Prime_number):** a whole number above 1 that only 1 and itself divide, such as 2, 3, 5 and 7.
- **[Finite field](https://en.wikipedia.org/wiki/Finite_field):** a set of numbers with a fixed size in which you can add, subtract, multiply and divide by non-zero numbers, and the results stay in the set.
- **[Modulus](https://en.wikipedia.org/wiki/Modular_arithmetic):** the prime `p` where the numbers wrap around, so that in the field of 7 the number 7 is the same as 0; for polynomial remainders, it is the polynomial you divide by.
- **[Extension field](https://en.wikipedia.org/wiki/Field_extension):** a larger finite field that you build from a small field and a polynomial.
- **[Polynomial](https://en.wikipedia.org/wiki/Polynomial):** a sum of powers of `x` with a number in front of each power, for example `1 + 2x + 3x^2`. Here you write it as a list of numbers, lowest power first.
- **[Coefficient](https://en.wikipedia.org/wiki/Coefficient):** one number in front of a power of `x`.
- **[Degree](https://en.wikipedia.org/wiki/Degree_of_a_polynomial):** the highest power of `x` that has a coefficient that is not zero.
- **[Monic](https://en.wikipedia.org/wiki/Monic_polynomial):** having highest coefficient 1.
- **[Root](https://en.wikipedia.org/wiki/Polynomial):** a value that makes a polynomial zero.
- **[Irreducible polynomial](https://en.wikipedia.org/wiki/Irreducible_polynomial):** a polynomial that you cannot write as a product of two polynomials of smaller positive degree, like a prime number.
- **[Primitive polynomial](https://en.wikipedia.org/wiki/Primitive_polynomial_(field_theory)):** an irreducible polynomial whose root makes all non-zero elements of the extension field by repeated multiplication.
- **[Primitive root](https://en.wikipedia.org/wiki/Primitive_root_modulo_n):** a field element whose powers give every non-zero element of a prime field.
- **[Order](https://en.wikipedia.org/wiki/Order_(group_theory)):** the least positive power of a non-zero element that gives 1.
- **[Inverse](https://en.wikipedia.org/wiki/Multiplicative_inverse):** the element that you multiply by the input to get 1.
- **[Factor](https://en.wikipedia.org/wiki/Factorization_of_polynomials_over_finite_fields):** to split a polynomial into a product of smaller polynomials.
- **[Multiplicity](https://en.wikipedia.org/wiki/Multiplicity_(mathematics)):** the number of times a factor occurs in a product.
- **[Square-free](https://en.wikipedia.org/wiki/Square-free_polynomial):** having no repeated polynomial factor.
- **[Distinct-degree factorization](https://en.wikipedia.org/wiki/Factorization_of_polynomials_over_finite_fields):** grouping polynomial factors by their degree.
- **[Equal-degree factorization](https://en.wikipedia.org/wiki/Factorization_of_polynomials_over_finite_fields):** splitting a product whose irreducible factors all have the same degree.
- **[Greatest common divisor (gcd)](https://en.wikipedia.org/wiki/Polynomial_greatest_common_divisor):** the largest-degree polynomial that divides both inputs, scaled here to be monic.
- **[Quotient and remainder](https://en.wikipedia.org/wiki/Polynomial_long_division):** the two results of division, with dividend equal to divisor times quotient plus remainder.
- **[Formal derivative](https://en.wikipedia.org/wiki/Formal_derivative):** the polynomial obtained by multiplying each coefficient by its power and lowering that power by one.
- **[Frobenius map](https://en.wikipedia.org/wiki/Frobenius_endomorphism):** raising an element to the power of the prime `p`.
- **[Conjugates](https://en.wikipedia.org/wiki/Conjugate_element_(field_theory)):** the related roots of an element's smallest polynomial over the starting field.
- **[Trace](https://en.wikipedia.org/wiki/Field_trace):** the sum of the conjugates in a finite field extension, counted with their repetitions.
- **[Norm](https://en.wikipedia.org/wiki/Field_norm):** the product of those conjugates.
- **[Minimal polynomial](https://en.wikipedia.org/wiki/Minimal_polynomial_(field_theory)):** the monic polynomial of smallest positive degree over the starting field that has the element as a root.
- **[Code](https://en.wikipedia.org/wiki/Error_correction_code):** a rule that adds extra symbols to data, so that damage can be found and repaired.
- **<abbr title="A codeword is one valid word of a code, made of the data and its extra symbols.">Codeword</abbr>:** one valid word of a code, that is, the data together with its extra symbols.
- **[Message](https://en.wikipedia.org/wiki/Coding_theory):** the data before you encode it.
- **[Symbol](https://en.wikipedia.org/wiki/Coding_theory):** one entry in a word; here it is a bit or a number below `p`.
- **[Binary](https://en.wikipedia.org/wiki/Binary_number):** using only the symbols 0 and 1.
- **[Parity](https://en.wikipedia.org/wiki/Parity_bit):** an extra check on a group of symbols; for bits it records whether the number of 1s is odd or even.
- **[Systematic encoding](https://en.wikipedia.org/wiki/Systematic_code):** adding checks while keeping the message symbols in the codeword.
- **[Generator polynomial](https://en.wikipedia.org/wiki/Cyclic_code):** a polynomial that divides every codeword polynomial in the cyclic code.
- **[Generator matrix](https://en.wikipedia.org/wiki/Generator_matrix):** rows whose linear combinations make all codewords.
- **[Syndrome](https://en.wikipedia.org/wiki/Decoding_methods):** a short check value that is zero when a word is a valid codeword, and that points to the damage when it is not.
- **[Decode](https://en.wikipedia.org/wiki/Decoding_methods):** to find the original message in a word that may have damage.
- **[Hamming code](https://en.wikipedia.org/wiki/Hamming_code):** a binary code that repairs one wrong bit.
- **[BCH code](https://en.wikipedia.org/wiki/BCH_code):** a polynomial-based code; this library supports binary primitive narrow-sense BCH codes.
- **[Reed-Solomon code](https://en.wikipedia.org/wiki/Reed%E2%80%93Solomon_error_correction):** a code on field symbols; this library supports prime fields.
- **[Reed-Muller code](https://en.wikipedia.org/wiki/Reed%E2%80%93Muller_code):** a binary code built from products of variables.
- **[Dimension](https://en.wikipedia.org/wiki/Linear_code):** the number of independent message symbols in a linear code.
- **[Distance](https://en.wikipedia.org/wiki/Hamming_distance):** the number of positions where two words differ.
- **[Correction radius](https://en.wikipedia.org/wiki/Decoding_methods):** the maximum number of wrong symbols that a decoder is designed to repair.
- **[Erasure](https://en.wikipedia.org/wiki/Binary_erasure_channel):** a symbol whose location is known but whose value is missing.
- **[Bound](https://en.wikipedia.org/wiki/Singleton_bound):** a limit that says how good a code can be at best; a lower existence bound instead guarantees that some code reaches a given size.
- **[Sphere](https://en.wikipedia.org/wiki/Hamming_space):** the words within a chosen distance of one word.
- **[Weight](https://en.wikipedia.org/wiki/Hamming_weight):** the number of symbols in a word that are not zero.
- **[Weight distribution](https://en.wikipedia.org/wiki/Enumerator_polynomial):** how many codewords have each weight.
- **[Dual code](https://en.wikipedia.org/wiki/Dual_code):** the words whose dot product with every word of the original code is zero in the field.
- **[Krawtchouk values](https://en.wikipedia.org/wiki/Kravchuk_polynomials):** values of polynomials used to transform weight counts.
- **[MacWilliams identity](https://en.wikipedia.org/wiki/Enumerator_polynomial):** a relation that gives the weight distribution of the dual code from the original code's distribution.
- **[Output buffer](https://en.wikipedia.org/wiki/Data_buffer):** space supplied by the caller for a function to write its result.
- **[Overflow](https://en.wikipedia.org/wiki/Integer_overflow):** a result that does not fit the integer type used for it.

## How the parts fit together

Choose the branch that matches your problem.
You do not need to call every group in sequence.

![Function map: prime-field arithmetic feeds polynomials; polynomials feed factoring and extension arithmetic; code encoders feed received words and decoders.](../images/function-map.svg)

The drawing is an illustration, not to scale.
Arrows show data or mathematical building blocks, not mandatory calls to every function.

- **Start with numbers:** call [Fp::new](#fpnew) with a prime, then use its arithmetic methods. Pass that field to [polynomial functions](#polynomials-over-a-prime-field) with coefficients lowest power first. Supply output space before the call; use the returned length to read polynomial results.
- **Split a polynomial:** call [factor](#factor) for the complete result. As an alternative, call [squarefree_factorization](#squarefree_factorization), then [distinct_degree_factorization](#distinct_degree_factorization) on each square-free part, then [equal_degree_factorization](#equal_degree_factorization) on each degree group. The output factors and their multiplicities rebuild the input after scaling its highest coefficient to 1.
- **Build a larger field:** use [first_irreducible](#first_irreducible), or check a chosen polynomial with [is_irreducible](#is_irreducible), then pass it to [ExtField::new](#extfieldnew). Use a monic polynomial of degree 1 to 32. The constructor also accepts reducible polynomials; the result is then a <abbr title="A ring supports addition, subtraction and multiplication, but division by every non-zero element need not be possible.">ring</abbr> rather than a field. Check irreducibility yourself when you need field laws. The [primitive tests and searches](#first_primitive) are alternatives when powers of a root must visit every non-zero element.
- **Protect bits:** choose [Hamming](#hamming_encode) for one-bit repair, or [extended Hamming](#extended_hamming_encode) to also detect two wrong bits. Call encode, pass the resulting word through your data path, then call the matching decode function. A separate [syndrome call](#hamming_syndrome) is optional; the decoder computes its own checks.
- **Protect bits with BCH:** choose a primitive binary polynomial and the parameters, inspect [bch_generator](#bch_generator) or [bch_dimension](#bch_dimension) if needed, then call [bch_encode](#bch_encode) and [bch_decode](#bch_decode). The encoder and decoder build their own generator and checks; you do not pass a generator result to them. BCH uses extension-field arithmetic internally, with bits as its public word format.
- **Protect symbols with Reed-Solomon:** create the prime field, choose `n`, `k` and an `alpha` of order `n`, then call [rs_encode](#rs_encode) and [rs_decode](#rs_decode). Here `n` divides `p - 1` and is at most 64. [rs_generator](#rs_generator) and [rs_syndromes](#rs_syndromes) expose intermediate results for inspection. They are optional before encoding or decoding. Extension-field Reed-Solomon is outside this library's supported subset.
- **Use Reed-Muller instead:** get the message size from [rm_dimension](#rm_dimension), then call [rm_encode](#rm_encode) and [rm_decode](#rm_decode). [rm_generator](#rm_generator) exposes the rows used by the encoder. Binary words are packed in whole numbers; bit `i` is coordinate `i`.
- **Compare codes:** use [sphere_volume](#sphere_volume) and the [bounds](#bounds-on-codes) to compare lengths, sizes and distances. These functions do not build an encoder. Feed a prime-field generator matrix to [weight_distribution](#weight_distribution); feed the counts to [macwilliams](#macwilliams) for the dual counts. [krawtchouk](#krawtchouk) exposes values used in that transform. Expand packed binary rows into individual 0 or 1 entries before using them as a matrix.

The supplied output space is an <abbr title="An output buffer is space supplied by the caller for a function to write its result.">output buffer</abbr>.
Invalid inputs and short buffers return errors.
Decoding can fail when damage is outside the correction radius.
A zero syndrome alone does not prove that the received word is the one that was sent.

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
