# ricemath-finite-fields-codes

**Languages:** [Rust](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/cobol/README.md)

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

Each function takes exact whole numbers and gives exact whole numbers back. There is no rounding, so a value that would need rounding is not accepted. There are no `_f32`, `_u` and `_ratio` forms, because a field element or a code symbol is not a measured value. The file `docs/number-forms.tsv` has the list of the number types of each function.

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

- **[Repeated squaring](https://en.wikipedia.org/wiki/Exponentiation_by_squaring):** computing a power by squaring and multiplying only the powers selected by the exponent's binary digits.
- **[Euclidean algorithm](https://en.wikipedia.org/wiki/Euclidean_algorithm):** finding a gcd by repeatedly replacing a pair with the divisor and remainder; the extended version also finds coefficients expressing that gcd.
- **[Horner's rule](https://en.wikipedia.org/wiki/Horner%27s_method):** evaluating a polynomial by repeatedly multiplying the current result by the input and adding the next coefficient.
- **[Miller-Rabin test](https://en.wikipedia.org/wiki/Miller%E2%80%93Rabin_primality_test):** checking primality by testing powers for chosen bases; the fixed bases here give an exact answer for 32-bit inputs.
- **[Rabin's irreducibility test](https://en.wikipedia.org/wiki/Factorization_of_polynomials_over_finite_fields):** deciding irreducibility using prime-th powers and polynomial gcds; it is different from the Miller-Rabin primality test.
- **[Cantor-Zassenhaus method](https://en.wikipedia.org/wiki/Factorization_of_polynomials_over_finite_fields):** splitting a product of equal-degree irreducible factors using trial polynomials, powers and gcds.
- **[Berlekamp-Massey method](https://en.wikipedia.org/wiki/Berlekamp%E2%80%93Massey_algorithm):** finding a shortest recurrence, a rule expressing each term from previous terms; decoders use its coefficients to locate errors.
- **[Chien search](https://en.wikipedia.org/wiki/Chien_search):** finding error positions by testing a locator polynomial at each possible position's field value.
- **[Forney's formula](https://en.wikipedia.org/wiki/Forney_algorithm):** calculating error values from a syndrome polynomial, an error locator and its derivative.
- **[Majority logic](https://en.wikipedia.org/wiki/Reed%E2%80%93Muller_code):** recovering a message coefficient by choosing the value supported by most of several parity checks.
- **[Binomial coefficient](https://en.wikipedia.org/wiki/Binomial_coefficient):** the number of ways to choose a given number of positions from a larger set, without regard to order.
- **[Matrix](https://en.wikipedia.org/wiki/Matrix_(mathematics)):** a rectangular array of numbers; its entries can describe how input coordinates contribute to output coordinates, or hold the rows that generate a code.
- **[Matrix trace](https://en.wikipedia.org/wiki/Trace_(linear_algebra)):** the sum of a square matrix's diagonal entries, whose row and column positions match.
- **[Determinant](https://en.wikipedia.org/wiki/Determinant):** a number calculated from a square matrix; it is zero exactly when that matrix is not invertible over the field.
- **[Gaussian elimination](https://en.wikipedia.org/wiki/Gaussian_elimination):** using row operations to remove matrix entries and expose pivots, the non-zero entries used to remove other entries in their columns.
- **[Quotient ring](https://en.wikipedia.org/wiki/Quotient_ring):** here, polynomial arithmetic in which polynomials differing by a multiple of the modulus represent the same element.
- **[Zero divisor](https://en.wikipedia.org/wiki/Zero_divisor):** a non-zero element that multiplies another non-zero element to zero; such an element has no inverse.
- **[Linear code](https://en.wikipedia.org/wiki/Linear_code):** a set of words closed under addition and multiplication by field elements.
- **[Independent rows](https://en.wikipedia.org/wiki/Linear_independence):** rows for which no non-trivial linear combination is zero; dependent rows can describe the same codeword using different messages.
- **[Exclusive or](https://en.wikipedia.org/wiki/Exclusive_or):** addition of bits modulo two; equal bits give zero and different bits give one.
- **[Recurrence](https://en.wikipedia.org/wiki/Recurrence_relation):** a rule for finding a sequence term from earlier terms.
- **[Locator polynomial](https://en.wikipedia.org/wiki/Chien_search):** a polynomial whose roots identify error positions through the code's chosen field element.
- **[Canonical form](https://en.wikipedia.org/wiki/Canonical_form):** a single standard representation chosen so that equivalent results compare equal.
- **[Upper and lower bounds](https://en.wikipedia.org/wiki/Upper_and_lower_bounds):** an upper bound limits a quantity from above, and a lower bound limits it from below; neither alone proves that equality is attainable.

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

**More detail:** The result stores the checked prime for later arithmetic. The [Miller-Rabin test](https://en.wikipedia.org/wiki/Miller%E2%80%93Rabin_primality_test) uses fixed trial bases that give an exact decision throughout the supported 32-bit range.

**How it fits:** Use [is_prime](#is_prime) to ask only for a yes or no answer, or keep this field for [Fp::add](#fpadd).

**Inputs:** `p`, a prime number from 2 to 4294967295 (it must fit in 32 bits).

**Result:** A field value for arithmetic modulo `p`.

**It fails when:** `p` is not a prime.

**Method:** It tests `p` with a primality test and stores it.

**Sources:** no outside source needed. Method: `docs/methods/field.md#fpnew`. Complete.

### Fp::modulus

**In plain words:** Tells you the prime that the field wraps around at. You need it when you must loop over all numbers of the field.

**More detail:** The result is the same prime passed to the constructor. This is a stored-value lookup, with no new [primality test](https://en.wikipedia.org/wiki/Primality_test) or arithmetic search.

**How it fits:** Use the prime when preparing coefficients for [poly::add](#polyadd).

**Inputs:** A field.

**Result:** The prime `p`.

**It fails when:** It does not fail.

**Method:** It returns the stored value.

**Sources:** no outside source needed. Method: `docs/methods/field.md#fpmodulus`. Complete.

### Fp::reduce

**In plain words:** Brings any large whole number into the field. The answer is the remainder after you divide by the prime.

**More detail:** The result is the representative between zero and one less than the prime. [Modular reduction](https://en.wikipedia.org/wiki/Modular_arithmetic) divides by the prime and keeps the remainder, without rounding.

**How it fits:** Use this to prepare numbers for [Fp::mul](#fpmul).

**Inputs:** `a`, a whole number from 0 to 2^64 - 1.

**Result:** A number from 0 to `p` - 1.

**It fails when:** It does not fail.

**Method:** It takes the remainder of `a` divided by `p`.

**Sources:** no outside source needed. Method: `docs/methods/field.md#fpreduce`. Complete.

### Fp::add

**In plain words:** Adds two numbers of the field. The answer wraps around at the prime.

**More detail:** The result represents the sum in the field. [Modular addition](https://en.wikipedia.org/wiki/Modular_arithmetic) forms the integer sum in a wider type and keeps its remainder after division by the prime.

**How it fits:** Use [Fp::sub](#fpsub) to undo an addition.

**Inputs:** `a` and `b`, each from 0 to `p` - 1.

**Result:** A number from 0 to `p` - 1.

**It fails when:** It does not fail.

**Method:** It adds with a wide integer and reduces the sum.

**Sources:** no outside source needed. Method: `docs/methods/field.md#fpadd`. Complete.

### Fp::sub

**In plain words:** Subtracts one number of the field from another. The answer wraps around at the prime, so it is never negative.

**More detail:** The result represents the difference in the field. [Modular subtraction](https://en.wikipedia.org/wiki/Modular_arithmetic) adds the prime before subtracting, then reduces to a non-negative representative.

**How it fits:** Use [Fp::add](#fpadd) to add the subtracted value back.

**Inputs:** `a` and `b`, each from 0 to `p` - 1.

**Result:** A number from 0 to `p` - 1.

**It fails when:** It does not fail.

**Method:** It adds `p` to `a`, subtracts `b` and reduces the result.

**Sources:** no outside source needed. Method: `docs/methods/field.md#fpsub`. Complete.

### Fp::neg

**In plain words:** Gives the number that you add to the input to get zero.

**More detail:** The result is the additive inverse: adding it to the input gives zero. [Modular negation](https://en.wikipedia.org/wiki/Modular_arithmetic) keeps zero unchanged and otherwise subtracts the reduced input from the prime.

**How it fits:** Combine this with [Fp::add](#fpadd) as an alternative to [Fp::sub](#fpsub).

**Inputs:** `a`, from 0 to `p` - 1.

**Result:** A number from 0 to `p` - 1.

**It fails when:** It does not fail.

**Method:** It returns `p` - `a`, or 0 when `a` is 0.

**Sources:** no outside source needed. Method: `docs/methods/field.md#fpneg`. Complete.

### Fp::mul

**In plain words:** Multiplies two numbers of the field. The answer wraps around at the prime.

**More detail:** The result represents the product in the field. [Modular multiplication](https://en.wikipedia.org/wiki/Modular_arithmetic) uses a wide integer for the product before reducing it, so there is no rounding.

**How it fits:** Use [Fp::pow](#fppow) when multiplying the same number repeatedly.

**Inputs:** `a` and `b`, each from 0 to `p` - 1.

**Result:** A number from 0 to `p` - 1.

**It fails when:** It does not fail.

**Method:** It multiplies with a wide integer and reduces the product.

**Sources:** no outside source needed. Method: `docs/methods/field.md#fpmul`. Complete.

### Fp::pow

**In plain words:** Multiplies a number by itself many times, and keeps the answer in the field. You need it for large powers that you cannot do by hand.

**More detail:** The result is the chosen power reduced into the field. [Repeated squaring](https://en.wikipedia.org/wiki/Exponentiation_by_squaring) reads the exponent in binary, squares the running power and multiplies the selected powers. A zero exponent returns one, including for a zero base.

**How it fits:** Use [Fp::mul](#fpmul) for a single product.

**Inputs:** `a`, from 0 to `p` - 1; `e`, the power, a whole number from 0 to 2^64 - 1.

**Result:** A number from 0 to `p` - 1. Any number to the power 0 gives 1.

**It fails when:** It does not fail.

**Method:** It uses repeated squaring. Odd primes use Montgomery multiplication for the repeated products; the even prime 2 uses ordinary modular multiplication. It uses a fixed number of temporary integers and no heap memory.

**Sources:** Montgomery 1985 (not read). Method: `docs/methods/field.md#fppow`. Still a gap: no source was read for it.

### Fp::inv

**In plain words:** Finds the number that you multiply by the input to get 1. You need it when you want to divide.

**More detail:** The result multiplies the input to one in the field. The [extended Euclidean algorithm](https://en.wikipedia.org/wiki/Extended_Euclidean_algorithm) finds integer coefficients expressing the gcd of the input and the prime. A non-zero field element has gcd one and therefore has an inverse.

**How it fits:** Use [Fp::div](#fpdiv) when you want a quotient directly.

**Inputs:** `a`, from 0 to `p` - 1.

**Result:** A number from 1 to `p` - 1.

**It fails when:** `a` is 0, because zero has no inverse.

**Method:** It uses the extended Euclidean algorithm.

**Sources:** Lidl and Niederreiter 1997 (not read). Method: `docs/methods/field.md#fpinv`. Still a gap: no source was read for it.

### Fp::div

**In plain words:** Divides one number of the field by another. The answer is exact and it stays in the field.

**More detail:** The result is the numerator multiplied by the denominator's inverse. This [finite-field division](https://en.wikipedia.org/wiki/Finite_field) solves multiplication by the denominator exactly, rather than returning an ordinary fraction.

**How it fits:** Use [Fp::inv](#fpinv) if the same inverse will be reused.

**Inputs:** `a` and `b`, each from 0 to `p` - 1.

**Result:** A number from 0 to `p` - 1.

**It fails when:** `b` is 0.

**Method:** It multiplies `a` by the inverse of `b`.

**Sources:** no outside source needed. Method: `docs/methods/field.md#fpdiv`. Complete.

### Fp::order

**In plain words:** Tells you how many times you must multiply a number by itself to get 1. It helps you to find numbers that make good codes.

**More detail:** The result is the smallest positive exponent that returns one. The [multiplicative-order method](https://en.wikipedia.org/wiki/Order_(group_theory)) starts with the number of non-zero field elements and removes prime factors when a smaller exponent still works.

**How it fits:** Compare the result with one less than [Fp::modulus](#fpmodulus), or request a generator with [Fp::primitive_root](#fpprimitive_root).

**Inputs:** `a`, from 1 to `p` - 1.

**Result:** A whole number from 1 to `p` - 1 that divides `p` - 1.

**It fails when:** `a` is 0.

**Method:** It starts from `p` - 1 and removes each prime factor that it can.

**Sources:** Lidl and Niederreiter 1997 (not read). Method: `docs/methods/field.md#fporder`. Still a gap: no source was read for it.

### Fp::primitive_root

**In plain words:** Finds a number whose powers make every non-zero number of the field. You need it to build codes that use all the field.

**More detail:** The result is the smallest element that generates every non-zero field element by taking powers. The [primitive-root test](https://en.wikipedia.org/wiki/Primitive_root_modulo_n) rejects candidates whose powers return one too early, using the prime divisors of one less than the field prime.

**How it fits:** Use [Fp::order](#fporder) to check an element chosen for [rs_generator](#rs_generator).

**Inputs:** A field.

**Result:** The smallest primitive root, a number from 1 to `p` - 1.

**It fails when:** It does not fail.

**Method:** It tests the candidates in order with the prime factors of `p` - 1.

**Sources:** no outside source needed. Method: `docs/methods/field.md#fpprimitive_root`. Complete.

### is_prime

**In plain words:** Tells you if a number is a prime. You need it before you make a field.

**More detail:** The boolean result says whether the integer is prime. The [Miller-Rabin test](https://en.wikipedia.org/wiki/Miller%E2%80%93Rabin_primality_test) checks a fixed set of bases, so the result is deterministic and exact for every supported 32-bit input.

**How it fits:** Call [Fp::new](#fpnew) when you also need a field value.

**Inputs:** `n`, a whole number from 0 to 4294967295.

**Result:** True when `n` is a prime, and false if not.

**It fails when:** It does not fail.

**Method:** It uses a fixed set of bases in the Miller-Rabin test, which is exact for all 32-bit numbers.

**Sources:** Lidl and Niederreiter 1997 (not read). Method: `docs/methods/field.md#is_prime`. Still a gap: no source was read for it.

## Polynomials over a prime field

All polynomial functions take a field and lists of coefficients, lowest power first. Each coefficient is below `p`. A polynomial has at most 65 coefficients (degree at most 64).

### poly::degree

**In plain words:** Tells you the highest power of `x` in a polynomial. The zero polynomial has no degree.

**More detail:** The result locates the last non-zero coefficient, whose position is the highest power. This [polynomial degree](https://en.wikipedia.org/wiki/Degree_of_a_polynomial) scan ignores trailing zeros and returns no degree when all coefficients are zero.

**How it fits:** Use it to inspect an answer from [poly::mul](#polymul).

**Inputs:** `a`, a list of coefficients.

**Result:** The degree, or nothing for the zero polynomial.

**It fails when:** It does not fail.

**Method:** It finds the last coefficient that is not zero.

### poly::add

**In plain words:** Adds two polynomials.

**More detail:** The output contains the coefficient of each power in the sum. [Polynomial addition](https://en.wikipedia.org/wiki/Polynomial) adds matching coefficients in the prime field and treats missing higher coefficients as zero. The returned length omits trailing zeros.

**How it fits:** Use [poly::sub](#polysub) to subtract a polynomial again.

**Inputs:** A field; `a` and `b`, lists of coefficients below `p`; `out`, a list to hold the answer.

**Result:** The length of the answer, written to `out`.

**It fails when:** An input is not valid, or `out` is too short.

**Method:** It adds the coefficients one by one.

### poly::sub

**In plain words:** Subtracts one polynomial from another.

**More detail:** The output contains the coefficient of each power in the difference. [Polynomial subtraction](https://en.wikipedia.org/wiki/Polynomial) subtracts matching coefficients in the prime field and treats missing higher coefficients as zero. The returned length omits trailing zeros.

**How it fits:** Use [poly::add](#polyadd) to add the subtracted polynomial back.

**Inputs:** A field; `a` and `b`, lists of coefficients below `p`; `out`, a list to hold the answer.

**Result:** The length of the answer, written to `out`.

**It fails when:** An input is not valid, or `out` is too short.

**Method:** It subtracts the coefficients one by one.

### poly::scale

**In plain words:** Multiplies each coefficient of a polynomial by one number.

**More detail:** The output multiplies every coefficient by the same field element. This [scalar multiplication](https://en.wikipedia.org/wiki/Polynomial) changes coefficient values without introducing higher powers. Scaling by zero gives the zero polynomial.

**How it fits:** Use [poly::monic](#polymonic) when the desired scale makes the leading coefficient one.

**Inputs:** A field; `a`, a list of coefficients below `p`; `c`, a number below `p`; `out`, a list to hold the answer.

**Result:** The length of the answer, written to `out`.

**It fails when:** An input is not valid, or `out` is too short.

**Method:** It multiplies each coefficient by `c`.

### poly::mul

**In plain words:** Multiplies two polynomials.

**More detail:** Each output coefficient adds all input products whose powers have the same sum. This is [schoolbook polynomial multiplication](https://en.wikipedia.org/wiki/Polynomial), with every coefficient calculated in the prime field. The final degree must fit the limit of 64.

**How it fits:** Use [poly::mul_mod](#polymul_mod) when you need only a remainder after multiplication.

**Inputs:** A field; `a` and `b`, lists of coefficients below `p`; `out`, a list to hold the answer.

**Result:** The length of the answer, written to `out`.

**It fails when:** An input is not valid, the answer has a degree above 64, or `out` is too short.

**Method:** It uses the school method, with a sum for each power.

### poly::div_rem

**In plain words:** Divides one polynomial by another and gives the quotient and the remainder. You need it for long division, as with whole numbers.

**More detail:** The outputs satisfy dividend equals divisor times quotient plus remainder. [Polynomial long division](https://en.wikipedia.org/wiki/Polynomial_long_division) cancels the highest remaining term at each step. A non-zero remainder has smaller degree than the divisor.

**How it fits:** Use [poly::rem](#polyrem) when you do not need the quotient.

**Inputs:** A field; `a`, the polynomial to divide; `b`, the divisor, not zero; `quotient` and `remainder`, lists to hold the answers.

**Result:** The lengths of the quotient and of the remainder.

**It fails when:** `b` is the zero polynomial, an input is not valid, or an output list is too short.

**Method:** It uses polynomial long division.

### poly::rem

**In plain words:** Gives the remainder when you divide one polynomial by another.

**More detail:** The output is the part left after division by the divisor. [Polynomial long division](https://en.wikipedia.org/wiki/Polynomial_long_division) removes leading terms until the remainder is zero or has smaller degree than the divisor.

**How it fits:** Use [poly::div_rem](#polydiv_rem) when you also need the quotient.

**Inputs:** A field; `a`, the polynomial to divide; `b`, the divisor, not zero; `out`, a list to hold the answer.

**Result:** The length of the remainder, written to `out`.

**It fails when:** `b` is the zero polynomial, an input is not valid, or `out` is too short.

**Method:** It does long division and keeps the remainder.

### poly::monic

**In plain words:** Scales a polynomial so that its highest coefficient is 1. You need it to compare polynomials in a standard form.

**More detail:** The output has leading coefficient one unless the input is zero, which stays zero. [Monic normalization](https://en.wikipedia.org/wiki/Monic_polynomial) multiplies all coefficients by the inverse of the leading coefficient.

**How it fits:** Use this to compare the normalized result of [poly::gcd](#polygcd).

**Inputs:** A field; `a`, a list of coefficients below `p`; `out`, a list to hold the answer.

**Result:** The length of the answer, written to `out`.

**It fails when:** An input is not valid, or `out` is too short.

**Method:** It multiplies by the inverse of the highest coefficient.

### poly::gcd

**In plain words:** Finds the largest polynomial that divides two polynomials. You need it to find out if two polynomials share a factor.

**More detail:** The result is a common divisor of greatest degree, normalized to leading coefficient one. The [Euclidean algorithm](https://en.wikipedia.org/wiki/Polynomial_greatest_common_divisor) replaces each pair by the divisor and remainder until the remainder vanishes. Two zero inputs give the zero polynomial.

**How it fits:** Use [poly::div_rem](#polydiv_rem) to check that the result divides each input.

**Inputs:** A field; `a` and `b`, lists of coefficients below `p`; `out`, a list to hold the answer.

**Result:** The length of the answer (a monic polynomial), written to `out`.

**It fails when:** An input is not valid, or `out` is too short.

**Method:** It uses the Euclidean algorithm.

### poly::eval

**In plain words:** Puts a number into a polynomial and gives the result. You need it to check if a number is a root.

**More detail:** The result is the field value obtained by substituting the input number for the variable. [Horner's rule](https://en.wikipedia.org/wiki/Horner%27s_method) starts at the highest coefficient and repeatedly multiplies by the input value and adds the next coefficient.

**How it fits:** Use it to test roots of a result from [poly::mul](#polymul).

**Inputs:** A field; `a`, a list of coefficients below `p`; `x`, a number below `p`.

**Result:** A number from 0 to `p` - 1.

**It fails when:** An input is not valid.

**Method:** It uses Horner's rule.

### poly::derivative

**In plain words:** Gives the slope polynomial of a polynomial, that is, its formal derivative. You need it to find repeated factors.

**More detail:** The output is a formal derivative, defined by the coefficient rule rather than by taking a limit. The [formal-derivative method](https://en.wikipedia.org/wiki/Formal_derivative) multiplies each coefficient by its power in the prime field and lowers that power. A non-constant polynomial can have zero derivative in a finite field.

**How it fits:** Pass the derivative and original polynomial to [poly::gcd](#polygcd) to investigate repeated factors.

**Inputs:** A field; `a`, a list of coefficients below `p`; `out`, a list to hold the answer.

**Result:** The length of the answer, written to `out`.

**It fails when:** An input is not valid, or `out` is too short.

**Method:** It multiplies each coefficient by its power and lowers the power by 1.

### poly::mul_mod

**In plain words:** Multiplies two polynomials and keeps only the remainder after division by a third one. The answer stays small.

**More detail:** The result is the remainder of the product after division by the modulus polynomial. This [polynomial remainder calculation](https://en.wikipedia.org/wiki/Polynomial_long_division) can use an intermediate product larger than the public polynomial degree limit, then reduce it before returning.

**How it fits:** Use [poly::pow_mod](#polypow_mod) to repeat multiplication modulo the same polynomial.

**Inputs:** A field; `a` and `b`, lists of coefficients below `p`; `m`, the modulus polynomial, not zero; `out`, a list to hold the answer.

**Result:** The length of the answer, written to `out`.

**It fails when:** `m` is the zero polynomial, an input is not valid, or `out` is too short.

**Method:** It multiplies and then takes the remainder.

### poly::pow_mod

**In plain words:** Raises a polynomial to a large power and keeps only the remainder after division by another polynomial.

**More detail:** The output is the polynomial power reduced modulo the chosen polynomial. [Repeated squaring](https://en.wikipedia.org/wiki/Exponentiation_by_squaring) reduces after each multiplication, keeping intermediate remainders small. The answer is exact even for the largest supported exponent.

**How it fits:** Use [poly::mul_mod](#polymul_mod) for one multiplication with the same reduction.

**Inputs:** A field; `a`, a list of coefficients below `p`; `e`, the power, from 0 to 2^64 - 1; `m`, the modulus polynomial, not zero; `out`, a list to hold the answer.

**Result:** The length of the answer, written to `out`.

**It fails when:** `m` is the zero polynomial, an input is not valid, or `out` is too short.

**Method:** It uses repeated squaring with a remainder at each step.

## Extension fields

An extension field element is a list of coefficients below `p`. The list has the length of the degree `m` of the modulus, lowest power first. The degree is from 1 to 32.

### ExtField::new

**In plain words:** Makes a larger number system from a small field and a polynomial. You need it when a prime field is too small.

**More detail:** The result stores a prime field and a monic modulus of degree 1 to 32. The [quotient-ring construction](https://en.wikipedia.org/wiki/Quotient_ring) accepts reducible moduli too; only an irreducible modulus guarantees a field. With a reducible modulus, a non-zero element can lack an inverse.

**How it fits:** Check the modulus with [is_irreducible](#is_irreducible), or obtain one with [first_irreducible](#first_irreducible), before requiring field laws.

**Inputs:** A field; `modulus`, a monic polynomial (highest coefficient 1) of degree 1 to 32 with coefficients below `p`.

**Result:** An extension field value.

**It fails when:** The modulus is not monic, its degree is outside 1 to 32, or a coefficient is not below `p`.

**Method:** It checks the polynomial and stores it.

**Sources:** no outside source needed. Method: `docs/methods/ext.md#extfieldnew`. Complete.

### ExtField::add

**In plain words:** Adds two elements of an extension field.

**More detail:** The output gives the sum as exactly one coefficient for each power below the modulus degree. [Polynomial addition](https://en.wikipedia.org/wiki/Polynomial) adds matching coefficients in the starting prime field. No reduction by the modulus is needed because addition introduces no higher powers.

**How it fits:** Use [ExtField::sub](#extfieldsub) to undo an addition.

**Inputs:** `a` and `b`, elements of the field; `out`, a list of `m` places.

**Result:** The sum, written to `out`.

**It fails when:** An input has a wrong length or a coefficient that is not below `p`, or `out` is too short.

**Method:** It adds the coefficients one by one.

**Sources:** no outside source needed. Method: `docs/methods/ext.md#extfieldadd`. Complete.

### ExtField::sub

**In plain words:** Subtracts one element of an extension field from another.

**More detail:** The output gives the difference in the same fixed-length representation as the inputs. [Polynomial subtraction](https://en.wikipedia.org/wiki/Polynomial) subtracts matching coefficients in the starting prime field, so each coefficient stays below the prime.

**How it fits:** Use [ExtField::add](#extfieldadd) to add the subtracted element back.

**Inputs:** `a` and `b`, elements of the field; `out`, a list of `m` places.

**Result:** The difference, written to `out`.

**It fails when:** An input has a wrong length or a coefficient that is not below `p`, or `out` is too short.

**Method:** It subtracts the coefficients one by one.

**Sources:** no outside source needed. Method: `docs/methods/ext.md#extfieldsub`. Complete.

### ExtField::mul

**In plain words:** Multiplies two elements of an extension field.

**More detail:** The output represents the product with degree below that of the modulus. [Quotient-ring multiplication](https://en.wikipedia.org/wiki/Quotient_ring) multiplies the polynomial representatives and keeps their remainder after division by the modulus.

**How it fits:** Use [ExtField::pow](#extfieldpow) for repeated products of one element.

**Inputs:** `a` and `b`, elements of the field; `out`, a list of `m` places.

**Result:** The product, written to `out`.

**It fails when:** An input has a wrong length or a coefficient that is not below `p`, or `out` is too short.

**Method:** It multiplies the polynomials and takes the remainder by the modulus.

**Sources:** no outside source needed. Method: `docs/methods/ext.md#extfieldmul`. Complete.

### ExtField::inv

**In plain words:** Finds the element that you multiply by the input to get 1. You need it to divide.

**More detail:** The output is an element whose product with the input is one. The polynomial [extended Euclidean algorithm](https://en.wikipedia.org/wiki/Extended_Euclidean_algorithm) finds such an element when the input and modulus have constant gcd. With a reducible modulus, some non-zero inputs have no inverse.

**How it fits:** Check products with [ExtField::mul](#extfieldmul), or test the modulus with [is_irreducible](#is_irreducible).

**Inputs:** `a`, an element of the field; `out`, a list of `m` places.

**Result:** The inverse, written to `out`.

**It fails when:** `a` is zero, or an input is not valid.

**Method:** It uses the extended Euclidean algorithm for polynomials.

**Sources:** von zur Gathen and Gerhard 2013 (not read). Method: `docs/methods/ext.md#extfieldinv`. Still a gap: no source was read for it.

### ExtField::pow

**In plain words:** Multiplies an element by itself many times.

**More detail:** The output is the chosen power represented below the modulus degree. [Repeated squaring](https://en.wikipedia.org/wiki/Exponentiation_by_squaring) uses the binary exponent and reduces every product by the modulus. A zero exponent returns one, including for the zero element.

**How it fits:** Use [ExtField::mul](#extfieldmul) for one product, or [ExtField::frobenius](#extfieldfrobenius) for the prime-th power.

**Inputs:** `a`, an element of the field; `e`, the power, from 0 to 2^64 - 1; `out`, a list of `m` places.

**Result:** The power, written to `out`.

**It fails when:** An input is not valid, or `out` is too short.

**Method:** It uses repeated squaring.

**Sources:** no outside source needed. Method: `docs/methods/ext.md#extfieldpow`. Complete.

### ExtField::frobenius

**In plain words:** Raises an element to the power `p`. This map keeps sums and products, and you need it to study roots of polynomials.

**More detail:** The output is the input raised to the starting prime. The [Frobenius map](https://en.wikipedia.org/wiki/Frobenius_endomorphism) preserves addition and multiplication, and the implementation computes it with the ordinary power routine. For an irreducible modulus, repeated applications visit the element's conjugates.

**How it fits:** Use [ExtField::trace](#extfieldtrace) or [ExtField::min_poly](#extfieldmin_poly) to summarize these related elements.

**Inputs:** `a`, an element of the field; `out`, a list of `m` places.

**Result:** The element to the power `p`, written to `out`.

**It fails when:** An input is not valid, or `out` is too short.

**Method:** It uses the power function with the exponent `p`.

**Sources:** no outside source needed. Method: `docs/methods/ext.md#extfieldfrobenius`. Complete.

### ExtField::trace

**In plain words:** Gives one number of the small field that sums up an element of the large field.

**More detail:** The result is a single coefficient in the starting field. The [matrix trace](https://en.wikipedia.org/wiki/Trace_(linear_algebra)) adds the diagonal entries of the matrix representing multiplication by the input. For an irreducible modulus this equals the sum of the Frobenius images; the matrix definition also works for reducible moduli.

**How it fits:** Use [ExtField::norm](#extfieldnorm) for the corresponding product-like summary.

**Inputs:** `a`, an element of the field.

**Result:** A number from 0 to `p` - 1.

**It fails when:** An input is not valid.

**Method:** It adds the diagonal entries of the multiplication matrix. For an irreducible modulus, this equals adding the element and its images under the Frobenius map.

**Sources:** Lidl and Niederreiter 1997 (not read). Method: `docs/methods/ext.md#extfieldtrace`. Still a gap: no source was read for it.

### ExtField::norm

**In plain words:** Gives one number of the small field that is the product of an element and its conjugates.

**More detail:** The result is a single coefficient in the starting field. The [determinant](https://en.wikipedia.org/wiki/Determinant) of the multiplication matrix is computed by eliminating entries with row operations in the prime field. For an irreducible modulus it equals the product of the Frobenius images; the matrix definition also works for reducible moduli.

**How it fits:** Use [ExtField::trace](#extfieldtrace) for the corresponding sum-like summary.

**Inputs:** `a`, an element of the field.

**Result:** A number from 0 to `p` - 1.

**It fails when:** An input is not valid.

**Method:** It computes the determinant of the multiplication matrix by Gaussian elimination. For an irreducible modulus, this equals multiplying the element by its images under the Frobenius map.

**Sources:** Lidl and Niederreiter 1997 (not read). Method: `docs/methods/ext.md#extfieldnorm`. Still a gap: no source was read for it.

### ExtField::min_poly

**In plain words:** Finds the smallest polynomial over the small field that has the element as a root. You need it to build BCH codes.

**More detail:** The result is the shortest monic polynomial over the starting field that vanishes at the element. The [minimal-polynomial method](https://en.wikipedia.org/wiki/Minimal_polynomial_(field_theory)) finds the first linear dependence among successive powers of the element by Gaussian elimination. It works for reducible moduli too; for a field, its result also equals the product over the distinct Frobenius conjugates.

**How it fits:** Use [ExtField::frobenius](#extfieldfrobenius) to inspect the images, or [poly::eval](#polyeval) for roots lying in the starting field.

**Inputs:** `a`, an element of the field; `out`, a list that holds the polynomial.

**Result:** The length of the polynomial, written to `out`.

**It fails when:** An input is not valid, or `out` is too short.

**Method:** It finds the first linear dependence among successive powers by Gaussian elimination. For an irreducible modulus, this equals multiplying the factors `x` minus each distinct conjugate of the element.

**Sources:** Lidl and Niederreiter 1997 (not read). Method: `docs/methods/ext.md#extfieldmin_poly`. Still a gap: no source was read for it.

### ExtField::order

**In plain words:** Tells you how many times you must multiply an element by itself to get 1.

**More detail:** The result is the least positive exponent that returns one. The [multiplicative-order method](https://en.wikipedia.org/wiki/Order_(group_theory)) removes prime factors from the number of non-zero elements while smaller powers still give one. The candidate size must fit in 64 bits. For a reducible modulus, a result exists here only when the element raised to that candidate size is one; otherwise it returns a no-value error.

**How it fits:** Compare with [order_of_x](#order_of_x), which asks specifically about the residue of the polynomial variable.

**Inputs:** `a`, a non-zero element of the field.

**Result:** A whole number.

**It fails when:** `a` is zero, or an input is not valid.

**Method:** It starts from the size of the group and removes each prime factor that it can.

**Sources:** Lidl and Niederreiter 1997 (not read). Method: `docs/methods/ext.md#extfieldorder`. Still a gap: no source was read for it.

## Factoring and irreducible polynomials

### is_irreducible

**In plain words:** Tells you if a polynomial can be split into smaller polynomials. You need it to check a modulus for an extension field.

**More detail:** True means the polynomial has no factor of smaller positive degree over the starting field. [Rabin's test](https://en.wikipedia.org/wiki/Factorization_of_polynomials_over_finite_fields) uses repeated prime-th powers and gcd checks, without constructing the enormous powers as integers. The decision is exact for the supported degree range.

**How it fits:** Use a successful modulus with [ExtField::new](#extfieldnew), or call [factor](#factor) to find factors when the answer is false.

**Inputs:** A field; `f`, a list of coefficients below `p`, with degree from 1 to 64.

**Result:** True or false.

**It fails when:** The degree of `f` is below 1, or a coefficient is not below `p`.

**Method:** It uses the test of Rabin with powers of `x`.

**Sources:** Rabin 1980 (not read), von zur Gathen and Gerhard 2013 (not read). Method: `docs/methods/irreducible.md#is_irreducible`. Still a gap: no source was read for it.

### order_of_x

**In plain words:** Tells you how many times you must multiply `x` by itself, modulo a polynomial, to get 1.

**More detail:** The result is the least positive power of the variable that equals one modulo the polynomial. The [multiplicative-order method](https://en.wikipedia.org/wiki/Order_(group_theory)) reduces the candidate exponent by its prime divisors. The modulus must be irreducible with non-zero constant term, and the group size must fit in 64 bits.

**How it fits:** Use [is_primitive](#is_primitive) to ask whether this order is the largest possible.

**Inputs:** A field; `f`, a polynomial with a non-zero constant coefficient.

**Result:** A whole number.

**It fails when:** An input is not valid, or `x` has no order modulo `f`.

**Method:** It finds the order from the prime factors of the size of the group.

**Sources:** Lidl and Niederreiter 1997 (not read). Method: `docs/methods/irreducible.md#order_of_x`. Still a gap: no source was read for it.

### is_primitive

**In plain words:** Tells you if a polynomial is irreducible and if its root makes every non-zero element. You need it for the longest codes.

**More detail:** True means the polynomial is irreducible and its root generates all non-zero elements. The [primitive-polynomial test](https://en.wikipedia.org/wiki/Primitive_polynomial_(field_theory)) combines irreducibility with an order check. Forming the group size can give an overflow error even within the allowed polynomial degree range.

**How it fits:** Use [first_primitive](#first_primitive) to search instead of testing a chosen polynomial.

**Inputs:** A field; `f`, a list of coefficients below `p`, with degree `m` from 1 to 64.

**Result:** True or false.

**It fails when:** An input is not valid.

**Method:** It tests if `f` is irreducible and if `x` has the largest possible order.

**Sources:** no outside source needed. Method: `docs/methods/irreducible.md#is_primitive`. Complete.

### first_irreducible

**In plain words:** Finds the first irreducible polynomial of a given degree. You need it when you want some modulus and you do not mind which.

**More detail:** The output is the first monic polynomial that passes [Rabin's irreducibility test](https://en.wikipedia.org/wiki/Factorization_of_polynomials_over_finite_fields) in this library's search order. Candidates are ordered first by their largest lower coefficient, then by the integer encoded by those coefficients in base equal to the prime. This is a construction search, with no promise of a short running time for every input.

**How it fits:** Pass a result of degree at most 32 to [ExtField::new](#extfieldnew), or use [is_irreducible](#is_irreducible) to check your own candidate.

**Inputs:** A field; `m`, the degree, from 1 to 64; `out`, a list of at least `m` + 1 places.

**Result:** The length of the polynomial, written to `out`.

**It fails when:** `m` is outside 1 to 64, or `out` is too short.

**Method:** It tries monic polynomials in order and tests each one.

**Sources:** no outside source needed. Method: `docs/methods/irreducible.md#first_irreducible`. Complete.

### first_primitive

**In plain words:** Finds the first primitive polynomial of a given degree.

**More detail:** The output is the first monic polynomial passing the [primitive-polynomial test](https://en.wikipedia.org/wiki/Primitive_polynomial_(field_theory)) in the library's search order. The order sorts first by the largest lower coefficient and then by the integer encoded by the lower coefficients. The search rejects a group size exceeding 64 bits before testing candidates, and has no general short runtime guarantee.

**How it fits:** Use [first_irreducible](#first_irreducible) when you need field arithmetic without a primitive root.

**Inputs:** A field; `m`, the degree, from 1 to 64; `out`, a list of at least `m` + 1 places.

**Result:** The length of the polynomial, written to `out`.

**It fails when:** `m` is outside 1 to 64, or `out` is too short.

**Method:** It tries monic polynomials in order and tests each one.

**Sources:** no outside source needed. Method: `docs/methods/irreducible.md#first_primitive`. Complete.

### squarefree_factorization

**In plain words:** Splits a polynomial into parts that have no repeated factor. You need it as the first step of factoring.

**More detail:** Each output groups irreducible factors with the same multiplicity. The [square-free factorization method](https://en.wikipedia.org/wiki/Square-free_polynomial) compares the polynomial with its derivative using gcds. In positive characteristic it also takes prime-th roots to recover repeated factors hidden by a zero derivative.

**How it fits:** Pass each square-free part to [distinct_degree_factorization](#distinct_degree_factorization), or use [factor](#factor) for the whole pipeline.

**Inputs:** A field; `f`, a non-zero polynomial; `out`, a list of factor entries.

**Result:** The number of entries written to `out`. Each entry holds a polynomial and a multiplicity.

**It fails when:** An input is not valid, or `out` is too short.

**Method:** It uses the derivative and the gcd, and takes the p-th root when needed.

**Sources:** von zur Gathen and Gerhard 2013 (not read). Method: `docs/methods/sqfree.md#squarefree_factorization`. Still a gap: no source was read for it.

### distinct_degree_factorization

**In plain words:** Groups the factors of a polynomial by their degree. You need it as the second step of factoring.

**More detail:** Each output groups irreducible factors of a single degree. The [distinct-degree method](https://en.wikipedia.org/wiki/Factorization_of_polynomials_over_finite_fields) compares the input with prime-power polynomials using gcds. Repeated Frobenius steps form the needed remainders without forming the prime powers as large integers.

**How it fits:** Start with a part from [squarefree_factorization](#squarefree_factorization), then split each degree group with [equal_degree_factorization](#equal_degree_factorization).

**Inputs:** A field; `f`, a non-zero polynomial without a repeated factor; `out`, a list of factor entries.

**Result:** The number of entries written to `out`.

**It fails when:** `f` has a repeated factor, an input is not valid, or `out` is too short.

**Method:** It takes the gcd of `f` with `x` to the power `p^d` minus `x`, for each degree `d`.

**Sources:** von zur Gathen and Gerhard 2013 (not read). Method: `docs/methods/sqfree.md#distinct_degree_factorization`. Still a gap: no source was read for it.

### equal_degree_factorization

**In plain words:** Splits a polynomial whose factors all have the same degree into those factors. You need it as the last step of factoring.

**More detail:** The outputs are the separate monic irreducible factors of the requested common degree. The [Cantor-Zassenhaus method](https://en.wikipedia.org/wiki/Factorization_of_polynomials_over_finite_fields) uses trial polynomials, powers and gcds to split the product. Trials come from a fixed sequence, and the returned factors have a canonical order.

**How it fits:** Supply a group from [distinct_degree_factorization](#distinct_degree_factorization), or call [factor](#factor) to manage all stages.

**Inputs:** A field; `f`, a non-constant polynomial without a repeated factor; `d`, the degree of each factor, which divides the degree of `f`; `out`, a list of factor entries.

**Result:** The number of factors written to `out`.

**It fails when:** `f` is constant, `d` does not divide the degree of `f`, the factors do not all have degree `d`, or `out` is too short.

**Method:** It uses the Cantor-Zassenhaus method with powers and gcds.

**Sources:** Cantor and Zassenhaus 1981 (not read), von zur Gathen and Gerhard 2013 (not read). Method: `docs/methods/factor.md#equal_degree_factorization`. Still a gap: no source was read for it.

### factor

**In plain words:** Splits a polynomial into its irreducible parts, with the number of times each part occurs. It answers the question: what is this polynomial made of?

**More detail:** Each output entry records a monic irreducible factor and how often it occurs. The [finite-field factorization pipeline](https://en.wikipedia.org/wiki/Factorization_of_polynomials_over_finite_fields) separates repeated factors, groups by degree and splits equal-degree groups. Factors are sorted by degree and then by their coefficient encoding, giving a reproducible result.

**How it fits:** Use [squarefree_factorization](#squarefree_factorization) if you need only the first stage, or rebuild the product with [poly::mul](#polymul).

**Inputs:** A field; `f`, a non-zero polynomial of degree at most 64; `out`, a list of factor entries.

**Result:** The number of entries written to `out`.

**It fails when:** An input is not valid, or `out` is too short.

**Method:** It runs the three steps in order: square-free, distinct-degree and equal-degree.

**Sources:** von zur Gathen and Gerhard 2013 (not read), Cantor and Zassenhaus 1981 (not read). Method: `docs/methods/factor.md#factor`. Still a gap: no source was read for it.

## Number-theoretic transform

The number-theoretic transform is the Fourier transform in a prime field. It gives exact whole-number results, so you can multiply long polynomials without rounding. The length `n` must be a power of two that divides `p - 1`. Every function works in buffers that you give it and allocates nothing.

Python, Fortran, R, Java and C# call the C library for [ntt](#ntt), [intt](#intt), [convolve_mod](#convolve_mod), [ntt_root](#ntt_root) and [convolve_cyclic_mod](#convolve_cyclic_mod) (Java: `ntt`, `intt`, `convolveMod`, `nttRoot`, `convolveCyclicMod`; C#: `Ntt`, `Intt`, `ConvolveMod`, `NttRoot`, `ConvolveCyclicMod`; R: `ntt`, `intt`, `convolve_mod`, `ntt_root`, `convolve_cyclic_mod`).

COBOL calls the C library for all five (`CALL STATIC "rm_finitefieldscodes_ntt"` and so on). MATLAB, Octave, Excel and the Excel XLL have all five as well (in the XLL: `FFCODES.NTT`, `FFCODES.INTT`, `FFCODES.CONVOLVE_MOD`, `FFCODES.NTT_ROOT`, `FFCODES.CONVOLVE_CYCLIC_MOD`).

Go, Ada and Perl have their own native code for [ntt](#ntt), [intt](#intt) and [convolve_mod](#convolve_mod). Perl, Go and Ada also have [convolve_cyclic_mod](#convolve_cyclic_mod); Perl also has [ntt_root](#ntt_root). It gives the same exact results as the Rust code, and it does not call C or WebAssembly. Go keeps the root finder private, so Go has no public [ntt_root](#ntt_root); pass a root that you know to `Ntt`. Ada does not have [ntt_root](#ntt_root): its transforms take a root from the caller, and its convolutions find their own root. In R a number above 2^53 must be written as text of digits, or the call stops with an error that names the 2^53 limit.

### ntt_root

**In plain words:** Finds a number that you can use as the root for a transform of a given length.

**More detail:** The root is a power of the smallest [primitive root](https://en.wikipedia.org/wiki/Primitive_root_modulo_n) of the field. It has order exactly `n`, so its powers are `n` different values. Call it once for each field and length.

**How it fits:** Pass the answer to [ntt](#ntt) and [intt](#intt).

**Inputs:** A field; `n`, the transform length.

**Result:** A number below `p` whose order is `n`.

**It fails when:** `n` is zero, is not a power of two, or does not divide `p - 1`.

**Method:** It raises the smallest primitive root to the power `(p - 1) / n`.

**Sources:** no outside source needed. Method: `docs/methods/ntt.md#ntt_root`. Complete.

**Example:** For `p = 17` and `n = 4` the result is 13.

### ntt

**In plain words:** Turns a list of numbers into its transform, in place.

**More detail:** Entry `k` of the result is the sum of `data[j]` times `root^(j*k)`, taken in the field. This is the [discrete Fourier transform](https://en.wikipedia.org/wiki/Discrete_Fourier_transform_over_a_ring) with exact arithmetic. The work is about `n log n` steps instead of `n * n`.

**How it fits:** Find the root with [ntt_root](#ntt_root) and undo the transform with [intt](#intt).

**Inputs:** A field; `data`, `n` values below `p`; `root`, a primitive `n`-th root of unity.

**Result:** `data` holds the transform.

**It fails when:** The length is not a power of two or does not divide `p - 1`, a value is not below `p`, or `root` does not have order `n`.

**Method:** It reorders the list by reversed bits, then combines pairs in `log n` rounds.

**Sources:** Cooley and Tukey 1965 (not read). Method: `docs/methods/ntt.md#ntt`. Still a gap: no source was read for it.

**Example:** For `p = 17`, `root = 4` and `data = [1, 2, 3, 4]` the result is `[10, 7, 15, 6]`.

### intt

**In plain words:** Undoes the forward transform and gives back the original list.

**More detail:** It runs the transform with the inverse root and divides each entry by `n`. The [inverse transform](https://en.wikipedia.org/wiki/Discrete_Fourier_transform_over_a_ring) of a transform is the first list, with no error. Give it the same root that you gave to the forward transform.

**How it fits:** Use it after [ntt](#ntt), or let [convolve_mod](#convolve_mod) call it for you.

**Inputs:** A field; `data`, `n` values below `p`; `root`, the same root as for the forward transform.

**Result:** `data` holds the inverse transform.

**It fails when:** The length is not a power of two or does not divide `p - 1`, a value is not below `p`, or `root` does not have order `n`.

**Method:** It runs the forward steps with the inverse root, then multiplies by the inverse of `n`.

**Sources:** Cooley and Tukey 1965 (not read), Lidl and Niederreiter 1997 (not read). Method: `docs/methods/ntt.md#intt`. Still a gap: no source was read for it.

**Example:** For `p = 17`, `root = 4` and `data = [10, 7, 15, 6]` the result is `[1, 2, 3, 4]`.

### convolve_mod

**In plain words:** Multiplies two polynomials exactly, mod a prime. The coefficients of the product are the linear convolution of the two lists.

**More detail:** The [convolution theorem](https://en.wikipedia.org/wiki/Convolution_theorem) says that the transform of a convolution is the product of the transforms. The function pads both lists with zeros to the next power of two, transforms them, multiplies them entry by entry, and transforms back. Each coefficient equals the direct sum of products, mod `p`.

**How it fits:** For short polynomials, [poly::mul](#polymul) is simpler. For a wrapped result use [convolve_cyclic_mod](#convolve_cyclic_mod).

**Inputs:** A field; `a` and `b`, non-empty lists of values below `p`; `out` and `scratch`, buffers with room for `n` values, where `n` is the power of two at or above `len(a) + len(b) - 1`.

**Result:** The length `len(a) + len(b) - 1`. The product is at the start of `out`.

**It fails when:** An input is empty or has a value not below `p`, `n` does not divide `p - 1`, or `out` or `scratch` is too short.

**Method:** It uses the transform, a product of entries, and the inverse transform.

**Sources:** von zur Gathen and Gerhard 2013 (not read). Method: `docs/methods/ntt.md#convolve_mod`. Still a gap: no source was read for it.

**Example:** For `p = 17`, `a = [1, 2]` and `b = [3, 4, 5]` the result is `[3, 10, 13, 10]`.

### convolve_cyclic_mod

**In plain words:** Multiplies two lists of the same length, where the powers that pass the end wrap round to the start.

**More detail:** Entry `k` is the sum of `a[i] * b[j]` for all pairs with `i + j` equal to `k` mod `n`. The [cyclic convolution](https://en.wikipedia.org/wiki/Circular_convolution) needs no padding, because the transform already wraps.

**How it fits:** For the full product without wrapping, use [convolve_mod](#convolve_mod).

**Inputs:** A field; `a` and `b`, lists of `n` values below `p`; `out` and `scratch`, buffers with room for `n` values.

**Result:** `out` holds the `n` entries of the cyclic convolution.

**It fails when:** The length is not a power of two that divides `p - 1`, `b` has another length than `a`, a value is not below `p`, or a buffer is too short.

**Method:** It uses the transform, a product of entries, and the inverse transform.

**Sources:** von zur Gathen and Gerhard 2013 (not read). Method: `docs/methods/ntt.md#convolve_cyclic_mod`. Still a gap: no source was read for it.

**Example:** For `p = 17`, `a = [1, 2]` and `b = [3, 4]` the result is `[11, 10]`.

## Hamming codes

All Hamming functions work on bit patterns that you pass as a whole number. Bit 0 is the lowest bit. The size parameter `r` is from 2 to 6.

### hamming_encode

**In plain words:** Turns a short message into a longer word with check bits. It lets the receiver find and repair one wrong bit.

**More detail:** The result packs message bits and parity bits into one integer. The [Hamming construction](https://en.wikipedia.org/wiki/Hamming_code) places parity bits at positions that are powers of two, counting positions from one. The parity groups identify any single wrong bit.

**How it fits:** Pass the received word to [hamming_decode](#hamming_decode), or use [extended_hamming_encode](#extended_hamming_encode) for an additional parity check.

**Inputs:** `r`, the number of check bits, from 2 to 6; `message`, a number with `2^r - r - 1` bits.

**Result:** A codeword of `2^r - 1` bits.

**It fails when:** `r` is outside 2 to 6, or `message` has too many bits.

**Method:** It places the data bits and sets each check bit to the parity of its group.

**Sources:** Hamming 1950 (not read). Method: `docs/methods/hamming.md#hamming_encode`. Still a gap: no source was read for it.

### hamming_syndrome

**In plain words:** Computes a check number for a received word. A zero means no error was found. Any other number is the place of the wrong bit.

**More detail:** The result combines the parity checks into a position number. The [Hamming syndrome method](https://en.wikipedia.org/wiki/Hamming_code) takes the exclusive or of the one-based positions of set bits. It identifies a wrong bit only under the one-error assumption; multiple wrong bits can imitate another position or produce zero.

**How it fits:** Use [hamming_decode](#hamming_decode) to apply the indicated correction.

**Inputs:** `r`, from 2 to 6; `word`, a number with `2^r - 1` bits.

**Result:** A number from 0 to `2^r - 1`.

**It fails when:** `r` is outside 2 to 6, or `word` has too many bits.

**Method:** It adds, with exclusive or, the positions of all bits that are set.

**Sources:** no outside source needed. Method: `docs/methods/hamming.md#hamming_syndrome`. Complete.

### hamming_decode

**In plain words:** Repairs a received word that has at most one wrong bit, and gives back the message.

**More detail:** The result includes the recovered message, corrected word and correction count. The [Hamming decoder](https://en.wikipedia.org/wiki/Hamming_code) flips the position indicated by the syndrome and extracts the data bits. Its guarantee covers at most one wrong bit; larger damage can silently give the wrong message.

**How it fits:** Use [hamming_encode](#hamming_encode) to create words, or [extended_hamming_decode](#extended_hamming_decode) to detect double-bit errors in extended words.

**Inputs:** `r`, from 2 to 6; `word`, a number with `2^r - 1` bits.

**Result:** The message, the repaired codeword and the number of repaired bits.

**It fails when:** `r` is outside 2 to 6, or `word` has too many bits.

**Method:** It computes the syndrome and flips the bit that it points to.

**Sources:** Hamming 1950 (not read). Method: `docs/methods/hamming.md#hamming_decode`. Still a gap: no source was read for it.

### extended_hamming_encode

**In plain words:** Like the Hamming encoder, but it adds one more check bit. The receiver can then also see that two bits are wrong.

**More detail:** The result is a Hamming word with an extra overall parity bit. The [extended Hamming construction](https://en.wikipedia.org/wiki/Hamming_code) makes the total parity even, so a receiver can distinguish a single wrong bit from two wrong bits.

**How it fits:** Use [extended_hamming_decode](#extended_hamming_decode) for the matching receiver, rather than [hamming_decode](#hamming_decode).

**Inputs:** `r`, from 2 to 6; `message`, a number with `2^r - r - 1` bits.

**Result:** A codeword of `2^r` bits.

**It fails when:** `r` is outside 2 to 6, or `message` has too many bits.

**Method:** It encodes with Hamming and adds an overall parity bit.

**Sources:** Hamming 1950 (not read), MacWilliams and Sloane 1977 (not read). Method: `docs/methods/hamming.md#extended_hamming_encode`. Still a gap: no source was read for it.

### extended_hamming_decode

**In plain words:** Repairs one wrong bit and reports when two bits are wrong, which it cannot repair.

**More detail:** The result includes the recovered message and any single-bit repair. The [extended Hamming decoder](https://en.wikipedia.org/wiki/Hamming_code) combines the ordinary syndrome with total parity to repair one wrong bit and report two wrong bits. Three or more wrong bits are outside that guarantee and can give misleading results.

**How it fits:** Create the matching word with [extended_hamming_encode](#extended_hamming_encode).

**Inputs:** `r`, from 2 to 6; `word`, a number with `2^r` bits.

**Result:** The message, the repaired codeword and the number of repaired bits.

**It fails when:** `r` is outside 2 to 6, `word` has too many bits, or two bits are wrong (a decoding failure).

**Method:** It compares the syndrome with the overall parity.

**Sources:** MacWilliams and Sloane 1977 (not read). Method: `docs/methods/hamming.md#extended_hamming_decode`. Still a gap: no source was read for it.

## BCH codes

BCH functions work on binary words. The length is `n = 2^m - 1`, and `m` is from 2 to 6.

### bch_generator

**In plain words:** Gives the polynomial that all words of a BCH code share. You need it to build the code.

**More detail:** The result is a binary polynomial represented by bits. The [BCH construction](https://en.wikipedia.org/wiki/BCH_code) combines the minimal polynomials for the required consecutive root powers, including each distinct factor once. This library uses primitive narrow-sense binary codes of length at most 63.

**How it fits:** Inspect message capacity with [bch_dimension](#bch_dimension), then encode with [bch_encode](#bch_encode).

**Inputs:** `m`, from 2 to 6; `prim`, a primitive polynomial of degree `m`, written as bits; `t`, the number of bit errors to repair.

**Result:** The generator polynomial, written as bits.

**It fails when:** `m` is outside 2 to 6, `prim` is not a primitive polynomial of degree `m`, or the generator degree is not below `n`.

**Method:** It multiplies the minimal polynomials of the first `2t` powers of the root.

**Sources:** MacWilliams and Sloane 1977 (not read), Lidl and Niederreiter 1997 (not read). Method: `docs/methods/bch.md#bch_generator`. Still a gap: no source was read for it.

### bch_dimension

**In plain words:** Tells you how many message bits one word of a BCH code holds.

**More detail:** The result is the number of freely chosen message bits. The [BCH dimension calculation](https://en.wikipedia.org/wiki/BCH_code) subtracts the generator degree from the word length because that many low positions hold checks.

**How it fits:** Use the returned size to prepare a message for [bch_encode](#bch_encode).

**Inputs:** `m`, from 2 to 6; `prim`, a primitive polynomial of degree `m`; `t`, the number of errors to repair.

**Result:** The number of message bits, `n` minus the degree of the generator.

**It fails when:** The code is not valid, as for the generator.

**Method:** It subtracts the generator degree from `n`.

**Sources:** no outside source needed. Method: `docs/methods/bch.md#bch_dimension`. Complete.

### bch_encode

**In plain words:** Turns a message into a BCH codeword that can survive a few wrong bits.

**More detail:** The result keeps the message in the high bit positions and puts check bits below it. This [systematic BCH encoding](https://en.wikipedia.org/wiki/BCH_code) shifts the message by the generator degree and appends its division remainder. The resulting word polynomial is divisible by the generator.

**How it fits:** Use [bch_decode](#bch_decode) after transmission, or [bch_syndromes](#bch_syndromes) to inspect the checks.

**Inputs:** `m`, from 2 to 6; `prim`; `t`; `message`, a number below `2^k`, where `k` is the dimension.

**Result:** A codeword of `n` bits.

**It fails when:** The code is not valid, or the message is too large.

**Method:** It shifts the message, divides by the generator and appends the remainder.

**Sources:** MacWilliams and Sloane 1977 (not read). Method: `docs/methods/bch.md#bch_encode`. Complete.

### bch_syndromes

**In plain words:** Computes the check values of a received word. They are all zero when the word is a codeword.

**More detail:** The output contains the received polynomial evaluated at the required root powers. This [BCH syndrome calculation](https://en.wikipedia.org/wiki/BCH_code) produces zero values for every valid codeword. Zero values cannot distinguish the transmitted word from another valid codeword.

**How it fits:** Pass the received word to [bch_decode](#bch_decode) for correction, or check an output of [bch_encode](#bch_encode).

**Inputs:** `m`, from 2 to 6; `prim`; `t`; `word`, a number below `2^n`; `out`, a list for `2t` values.

**Result:** The values, written to `out`.

**It fails when:** The code is not valid, the word is too large, or `out` is too short.

**Method:** It puts the powers of the root into the word polynomial.

**Sources:** no outside source needed. Method: `docs/methods/bch.md#bch_syndromes`. Complete.

### bch_decode

**In plain words:** Repairs a received word that has up to `t` wrong bits, and gives back the message.

**More detail:** The result includes the message, repaired word and number of changed bits. [Berlekamp-Massey](https://en.wikipedia.org/wiki/Berlekamp%E2%80%93Massey_algorithm) builds a polynomial whose roots locate errors, and a Chien search tests possible bit positions. Up to the chosen number of errors is guaranteed correct; larger damage may be rejected or decoded to another valid codeword.

**How it fits:** Use [bch_syndromes](#bch_syndromes) for diagnostic checks and [bch_encode](#bch_encode) to create compatible words.

**Inputs:** `m`, from 2 to 6; `prim`; `t`; `word`, a number below `2^n`.

**Result:** The message, the repaired codeword and the number of repaired bits.

**It fails when:** The code is not valid, the word is too large, or there are more than `t` wrong bits.

**Method:** It finds the error positions from the syndromes and flips those bits.

**Sources:** Massey 1969 (not read), Bose and Ray-Chaudhuri 1960 (not read). Method: `docs/methods/bch_decode.md#bch_decode`. Still a gap: no source was read for it.

## Reed-Solomon codes

Reed-Solomon functions work on lists of symbols. Each symbol is a number below the prime `p`. The length `n` is from 2 to 64, and `alpha` is a number whose order is exactly `n`.

### rs_generator

**In plain words:** Gives the polynomial that all words of a Reed-Solomon code share.

**More detail:** The output polynomial has the required consecutive powers of the chosen element as roots. The [Reed-Solomon construction](https://en.wikipedia.org/wiki/Reed%E2%80%93Solomon_error_correction) multiplies the corresponding linear factors. The chosen element must have exactly the word length as its order, so that length divides one less than the prime.

**How it fits:** Use [Fp::order](#fporder) to check the chosen element before calling [rs_encode](#rs_encode).

**Inputs:** A field; `n`, the length, from 2 to 64; `k`, the number of message symbols, from 1 to `n` - 1; `alpha`, a number of order `n`; `out`, a list of `n - k + 1` places.

**Result:** The generator polynomial, written to `out`.

**It fails when:** `n` or `k` is outside its range, `alpha` is 0 or does not have order `n`, or `out` is too short.

**Method:** It multiplies the factors `x` minus a power of `alpha`.

**Sources:** no outside source needed. Method: `docs/methods/reed_solomon.md#rs_generator`. Complete.

### rs_encode

**In plain words:** Turns a message into a Reed-Solomon codeword. The check symbols come first, then the message.

**More detail:** The output places check symbols before the unchanged message symbols. [Systematic Reed-Solomon encoding](https://en.wikipedia.org/wiki/Reed%E2%80%93Solomon_error_correction) shifts the message polynomial and subtracts the remainder after division by the generator. The resulting word has zero syndrome values.

**How it fits:** Check with [rs_syndromes](#rs_syndromes), or repair a received copy with [rs_decode](#rs_decode).

**Inputs:** A field; `n`; `k`; `alpha`; `message`, `k` symbols below `p`; `out`, a list of `n` places.

**Result:** The codeword, written to `out`.

**It fails when:** The code is not valid, a symbol is not below `p`, or `out` is too short.

**Method:** It divides the shifted message by the generator and subtracts the remainder.

**Sources:** no outside source needed. Method: `docs/methods/reed_solomon.md#rs_encode`. Complete.

### rs_syndromes

**In plain words:** Computes the check values of a received word. They are all zero when the word has no damage.

**More detail:** The output contains evaluations of the received polynomial at the generator roots. The [Reed-Solomon syndrome method](https://en.wikipedia.org/wiki/Reed%E2%80%93Solomon_error_correction) gives all zeros for any valid codeword. A damaged word can become another valid codeword, so zero checks alone do not prove that no damage occurred.

**How it fits:** Use [rs_decode](#rs_decode) to attempt correction of the received word.

**Inputs:** A field; `n`; `k`; `alpha`; `word`, `n` symbols below `p`; `out`, a list of `n - k` places.

**Result:** The values, written to `out`.

**It fails when:** The code is not valid, the word has a wrong length or symbol, or `out` is too short.

**Method:** It puts the powers of `alpha` into the word polynomial.

**Sources:** no outside source needed. Method: `docs/methods/reed_solomon.md#rs_syndromes`. Complete.

### rs_decode

**In plain words:** Repairs a received word that has up to `(n - k) / 2` wrong symbols.

**More detail:** The output is a nearby valid word, and the return value counts the changed symbols. [Berlekamp-Massey](https://en.wikipedia.org/wiki/Berlekamp%E2%80%93Massey_algorithm) finds the error-location polynomial, Chien search checks positions, and Forney's formula supplies error values. The guaranteed radius is half the number of check symbols, rounded down. Beyond it, the decoder may fail or return another valid codeword.

**How it fits:** Use [rs_encode](#rs_encode) to prepare compatible words, or [rs_syndromes](#rs_syndromes) to inspect their checks.

**Inputs:** A field; `n`; `k`; `alpha`; `word`, `n` symbols below `p`; `out`, a list of `n` places.

**Result:** The number of repaired symbols. The repaired word is in `out`.

**It fails when:** The code is not valid, the word is not valid, `out` is too short, or there are too many wrong symbols (a decoding failure).

**Method:** It finds the error locator with the Berlekamp-Massey method, and finds the error values with the Forney method.

**Sources:** Massey 1969 (not read). Method: `docs/methods/rs_decode.md#rs_decode`. Still a gap: no source was read for it.

## Reed-Solomon over GF(2^m) (Rust, C, Go, Ada, WebAssembly, R, Perl, Java, C#, Fortran, MATLAB, COBOL and the Excel XLL)

These functions are in the Rust module `rs_gf2m` and are not at the crate root. The C library has them now, as `gf2m_add`, `gf2m_mul`, `gf2m_pow`, `gf2m_inv`, `gf2m_fill_tables`, `gf2m_mul_tables`, `rs2m_generator`, `rs2m_encode`, `rs2m_syndromes`, `rs2m_decode` and the three byte versions; see the [C page](../c-api.md). The field is passed as the two arguments `m` and `polynomial`, and symbols are `uint16_t` (`uint8_t` for bytes). There is no `float` version, as the crate has no float type. Go (`go/rs_gf2m.go`) and Ada (`Rs_Gf2m`) have all 13 functions as native ports, named on the [Go page](../go.md) and the [Ada page](../ada.md); they have no `scratch` argument. WebAssembly and JavaScript have them as `gf2mAdd`, `gf2mMul`, `gf2mPow`, `gf2mInv`, `gf2mFillTables`, `gf2mMulTables`, `rs2mGenerator`, `rs2mEncode`, `rs2mSyndromes`, `rs2mDecode` and the three byte versions, with no `scratch` argument; see the [WebAssembly page](../wasm.md). `gf2mFillTables` gives `exp` of `2^m - 1` and `log` of `2^m` symbols. R, Perl and Java have all 13 functions: R and Perl by the same names (`gf2m_add`, `rs2m_encode` and so on; Perl in the module `Math::RiceMath::FiniteFieldsCodes::Gf2m`), Java as the methods `gf2mAdd`, `rs2mEncode` and so on; see the pages [R](../../r/README.md), [Perl](../perl.md) and [Java](../../java/README.md). C# has the methods `Gf2mAdd`, `Rs2mEncode` and so on, with the symbols as `ushort` (bytes as `byte`); see the [C# page](../../csharp/README.md). Fortran has `ffc_gf2m_add`, `ffc_rs2m_encode` and so on, with the symbols as `integer(c_int16_t)` that hold the same bits as the `uint16_t` of C (a symbol of 32768 or more is a negative number); see the [Fortran page](../../fortran/README.md). MATLAB and Octave have `gf2m_add`, `rs2m_encode` and so on in the package `ricemath.finitefieldscodes`, with `uint16` results; see the [MATLAB page](../matlab.md). COBOL has all 13 functions as `CALL STATIC "rm_finitefieldscodes_gf2m_add"` and so on, with the symbols as `BINARY-SHORT UNSIGNED` (bytes as `BINARY-CHAR UNSIGNED`) and the status as the `RETURNING` value; see the [COBOL page](../../cobol/README.md). The Excel XLL has all 13 functions as `FFCODES.GF2M_ADD`, `FFCODES.RS2M_ENCODE` and so on (a result of more than one value is a row of cells; `FFCODES.RS2M_DECODE` gives the count of corrected symbols first); see the [XLL page](../excel-xll.md). In those languages a bad input raises the error of the language, as for the other functions. Each section has the same labels as the sections above.

#### Gf2m

**In plain words:** The field with `2^m` elements (`m` from 2 to 16), for example the 256 elements of bytes. Its methods are `new`, `add`, `mul`, `pow`, `inv`, `fill_tables` and `mul_tables`.

**More detail:** `Gf2m::new(m, polynomial)` checks that `x` is a primitive element of the field made by the reduction polynomial (its order is `2^m - 1`). For bytes the usual polynomial is `0x11D`. Addition is XOR. The methods work without tables; `fill_tables` fills two caller lists (powers and logarithms) and `mul_tables` uses them for speed.

**How it fits:** Pass the field to [rs2m_generator](#rs2m_generator), [rs2m_encode](#rs2m_encode) and [rs2m_decode](#rs2m_decode).

**Inputs:** `m`, 2 to 16; `polynomial`, with bit `m` set and constant term 1; elements `a` and `b` below `2^m`; `e`, a power; `exp`, `2^m - 1` places; `log`, `2^m` places.

**Result:** A field value, or an element, or a power or inverse. `inv` of 0 has no result.

**It fails when:** `m` is outside 2 to 16, the polynomial has the wrong shape or `x` is not primitive for it, an element is not below `2^m`, the inverse of 0 is asked, or a table is too short.

**Method:** It tests that `x` has order `2^m - 1` by `x^((2^m - 1)/q) != 1` for each prime `q` that divides `2^m - 1`; products are shift-and-add with reduction.

**Sources:** Massey 1969 (not read). Method: `docs/methods/rs_decode.md#rs_decode`. Still a gap: no source was read for it.

**Example:**

```rust
use ricemath_finite_fields_codes::rs_gf2m::Gf2m;
let f = Gf2m::new(8, 0x11D).unwrap();
assert_eq!(f.mul(2, 0x80), Ok(0x1D));
assert_eq!(f.add(3, 5), Ok(6));
```

#### rs2m_generator

**In plain words:** Builds the generator polynomial of a Reed-Solomon code over `GF(2^m)`.

**More detail:** `g(x)` is the product of `(x + a^(first_root + i))` for `i` from 0 to `parity - 1`, with `a = x`. Symbols are numbers below `2^m`. A word has the lowest power first: the last entry of the slice is the highest power. A systematic word has the `n - k` check symbols first and then the `k` message symbols. These functions live in `ricemath_finite_fields_codes::rs_gf2m`; the field is a `Gf2m` value.

**How it fits:** Use it to inspect the code that [rs2m_encode](#rs2m_encode) uses.

**Inputs:** A field; `parity`, 1 to `2^m - 2`; `first_root`, 0 to `2^m - 2` (usually 0 or 1); `out`, at least `parity + 1` places.

**Result:** `parity + 1`, the number of coefficients written, lowest first. The last one is 1.

**It fails when:** `parity` or `first_root` is out of range, or `out` is too short.

**Method:** It multiplies the linear factors one by one.

**Sources:** Massey 1969 (not read). Method: `docs/methods/rs_decode.md#rs_decode`. Still a gap: no source was read for it.

**Example:**

```rust
use ricemath_finite_fields_codes::rs_gf2m::{Gf2m, rs2m_generator};
let f = Gf2m::new(4, 0x13).unwrap();
let mut g = [0; 3];
assert_eq!(rs2m_generator(f, 2, 1, &mut g), Ok(3));
assert_eq!(g, [8, 6, 1]);
```

#### rs2m_encode

**In plain words:** Turns `k` message symbols into a code word of `n` symbols over `GF(2^m)`, with check symbols in front.

**More detail:** The check symbols are the remainder of `message(x) * x^(n-k)` divided by `g(x)`. Shorter codes (`n` below `2^m - 1`) are allowed. Symbols are numbers below `2^m`. A word has the lowest power first: the last entry of the slice is the highest power. A systematic word has the `n - k` check symbols first and then the `k` message symbols. These functions live in `ricemath_finite_fields_codes::rs_gf2m`; the field is a `Gf2m` value.

**How it fits:** Use [rs2m_syndromes](#rs2m_syndromes) to test the word and [rs2m_decode](#rs2m_decode) to repair it.

**Inputs:** A field; `n`, 2 to `2^m - 1`; `k`, 1 to `n - 1`; `first_root`; `message`, `k` symbols; `out`, at least `n` places; `scratch`, at least `2 * (n - k) + 1` places.

**Result:** The code word is in `out`; places after `n` are 0.

**It fails when:** A number is out of range, the message has the wrong length or a symbol is not below `2^m`, or `out` or `scratch` is too short.

**Method:** Division by `g(x)` with a shift register.

**Sources:** Massey 1969 (not read). Method: `docs/methods/rs_decode.md#rs_decode`. Still a gap: no source was read for it.

**Example:**

```rust
use ricemath_finite_fields_codes::rs_gf2m::{Gf2m, rs2m_encode};
let f = Gf2m::new(4, 0x13).unwrap();
let (mut c, mut s) = ([0; 15], [0; 9]);
rs2m_encode(f, 15, 11, 1, &[1; 11], &mut c, &mut s).unwrap();
assert_eq!(&c[4..], &[1; 11]);
```

#### rs2m_encode_bytes

**In plain words:** The byte version of [rs2m_encode](#rs2m_encode), for the field with 256 elements.

**More detail:** Same layout, with `u8` symbols. The `scratch` list is still `u16`.

**How it fits:** Use [rs2m_decode_bytes](#rs2m_decode_bytes) to repair the word.

**Inputs:** As `rs2m_encode`, with `message` and `out` as bytes. The field must have `m = 8`.

**Result:** The code word is in `out`.

**It fails when:** As `rs2m_encode`, or the field does not have `m = 8`.

**Method:** As `rs2m_encode`.

**Sources:** Massey 1969 (not read). Method: `docs/methods/rs_decode.md#rs_decode`. Still a gap: no source was read for it.

**Example:**

```rust
use ricemath_finite_fields_codes::rs_gf2m::{Gf2m, rs2m_encode_bytes};
let f = Gf2m::new(8, 0x11D).unwrap();
let (mut c, mut s) = ([0_u8; 255], [0_u16; 33]);
rs2m_encode_bytes(f, 255, 239, 0, &[7; 239], &mut c, &mut s).unwrap();
assert_eq!(&c[16..20], &[7; 4]);
```

#### rs2m_syndromes

**In plain words:** Computes the check values `S_i = word(a^(first_root + i))` of a word over `GF(2^m)`.

**More detail:** A code word has all values 0. Symbols are numbers below `2^m`. A word has the lowest power first: the last entry of the slice is the highest power. A systematic word has the `n - k` check symbols first and then the `k` message symbols. These functions live in `ricemath_finite_fields_codes::rs_gf2m`; the field is a `Gf2m` value.

**How it fits:** Use it after [rs2m_encode](#rs2m_encode), or to see why [rs2m_decode](#rs2m_decode) fails.

**Inputs:** A field; `n`; `k`; `first_root`; `word`, `n` symbols below `2^m`; `out`, at least `n - k` places.

**Result:** The `n - k` values are in `out`; places after them are 0.

**It fails when:** A number is out of range, the word has the wrong length or a symbol is not below `2^m`, or `out` is too short.

**Method:** Horner's rule at each root.

**Sources:** Massey 1969 (not read). Method: `docs/methods/rs_decode.md#rs_decode`. Still a gap: no source was read for it.

**Example:**

```rust
use ricemath_finite_fields_codes::rs_gf2m::{Gf2m, rs2m_syndromes};
let f = Gf2m::new(4, 0x13).unwrap();
let mut s = [0; 4];
rs2m_syndromes(f, 15, 11, 0, &[0; 15], &mut s).unwrap();
assert_eq!(s, [0; 4]);
```

#### rs2m_syndromes_bytes

**In plain words:** The byte version of [rs2m_syndromes](#rs2m_syndromes), for the field with 256 elements.

**More detail:** The word has `u8` symbols; the values are `u16`.

**How it fits:** Use it with [rs2m_encode_bytes](#rs2m_encode_bytes).

**Inputs:** As `rs2m_syndromes`, with `word` as bytes. The field must have `m = 8`.

**Result:** The values are in `out`.

**It fails when:** As `rs2m_syndromes`, or the field does not have `m = 8`.

**Method:** As `rs2m_syndromes`.

**Sources:** Massey 1969 (not read). Method: `docs/methods/rs_decode.md#rs_decode`. Still a gap: no source was read for it.

**Example:**

```rust
use ricemath_finite_fields_codes::rs_gf2m::{Gf2m, rs2m_syndromes_bytes};
let f = Gf2m::new(8, 0x11D).unwrap();
let mut s = [9; 16];
rs2m_syndromes_bytes(f, 255, 239, 1, &[0; 255], &mut s).unwrap();
assert_eq!(s, [0; 16]);
```

#### rs2m_decode

**In plain words:** Repairs a word over `GF(2^m)` that has `v` wrong symbols at unknown places and `e` erased places, when `2v + e` is at most `n - k`.

**More detail:** The output is the code word, and the return value counts the changed symbols. It uses an erasure locator, Berlekamp-Massey, a root search over the used places, Forney's formula with the factor `X^(1 - first_root)`, and a last check that all check values of the result are 0. If no code word is in reach it returns a decoding failure, and `out` and `word` are not changed. Symbols are numbers below `2^m`. A word has the lowest power first: the last entry of the slice is the highest power. A systematic word has the `n - k` check symbols first and then the `k` message symbols. These functions live in `ricemath_finite_fields_codes::rs_gf2m`; the field is a `Gf2m` value.

**How it fits:** Use [rs2m_encode](#rs2m_encode) to prepare words.

**Inputs:** A field; `n`; `k`; `first_root`; `word`, `n` symbols; `erasures`, distinct places below `n`, at most `n - k`; `out`, at least `n` places; `scratch`, at least `8 * (n - k + 1)` places.

**Result:** The number of changed symbols. The repaired word is in `out`.

**It fails when:** An input is out of range, a place is repeated, a list is too short, or the word is not decodable (a decoding failure).

**Method:** Berlekamp-Massey seeded with the erasure locator, then a root search and Forney's formula.

**Sources:** Massey 1969 (not read). Method: `docs/methods/rs_decode.md#rs_decode`. Still a gap: no source was read for it.

**Example:**

```rust
use ricemath_finite_fields_codes::rs_gf2m::{Gf2m, rs2m_decode, rs2m_encode};
let f = Gf2m::new(4, 0x13).unwrap();
let (mut c, mut s) = ([0; 15], [0; 40]);
rs2m_encode(f, 15, 11, 1, &[3; 11], &mut c, &mut s).unwrap();
let mut w = c;
w[2] ^= 5;
let mut out = [0; 15];
assert_eq!(rs2m_decode(f, 15, 11, 1, &w, &[], &mut out, &mut s), Ok(1));
assert_eq!(out, c);
```

#### rs2m_decode_bytes

**In plain words:** The byte version of [rs2m_decode](#rs2m_decode), for the field with 256 elements.

**More detail:** The word and the result have `u8` symbols. The `scratch` list is `u16` and needs `8 * (n - k + 1)` places.

**How it fits:** Use it with [rs2m_encode_bytes](#rs2m_encode_bytes).

**Inputs:** As `rs2m_decode`, with `word` and `out` as bytes. The field must have `m = 8`.

**Result:** The number of changed symbols. The repaired word is in `out`.

**It fails when:** As `rs2m_decode`, or the field does not have `m = 8`.

**Method:** As `rs2m_decode`.

**Sources:** Massey 1969 (not read). Method: `docs/methods/rs_decode.md#rs_decode`. Still a gap: no source was read for it.

**Example:**

```rust
use ricemath_finite_fields_codes::rs_gf2m::{Gf2m, rs2m_decode_bytes, rs2m_encode_bytes};
let f = Gf2m::new(8, 0x11D).unwrap();
let (mut c, mut s) = ([0_u8; 255], [0_u16; 136]);
rs2m_encode_bytes(f, 255, 239, 0, &[7; 239], &mut c, &mut s).unwrap();
let mut w = c;
w[100] ^= 0x55;
let mut out = [0_u8; 255];
assert_eq!(rs2m_decode_bytes(f, 255, 239, 0, &w, &[], &mut out, &mut s), Ok(1));
assert_eq!(out, c);
```

## Reed-Muller codes

Reed-Muller functions work on binary words. The parameter `m` is from 1 to 6, and `r` is from 0 to `m`.

### rm_dimension

**In plain words:** Tells you how many message bits one word of a Reed-Muller code holds.

**More detail:** The result counts the independent message bits in the code. The [Reed-Muller dimension formula](https://en.wikipedia.org/wiki/Reed%E2%80%93Muller_code) adds the numbers of ways to choose up to the order parameter's number of variables. Each choice corresponds to one generator row.

**How it fits:** Prepare that many message bits for [rm_encode](#rm_encode), or inspect the rows with [rm_generator](#rm_generator).

**Inputs:** `r`, from 0 to `m`; `m`, from 1 to 6.

**Result:** The number of message bits.

**It fails when:** `m` is outside 1 to 6, or `r` is above `m`.

**Method:** It adds the binomial numbers of `m` choose `i`, for `i` from 0 to `r`.

**Sources:** no outside source needed. Method: `docs/methods/reed_muller.md#rm_dimension`. Complete.

### rm_generator

**In plain words:** Gives the rows that make up the code. Any sum of rows is a codeword.

**More detail:** Each output row records a product of selected binary variables evaluated at every binary input. The [Reed-Muller construction](https://en.wikipedia.org/wiki/Reed%E2%80%93Muller_code) includes all such products up to the requested order. Row sums use exclusive or, since the coefficients lie in the binary field.

**How it fits:** Use [rm_dimension](#rm_dimension) to size the row list, or [rm_encode](#rm_encode) to select and add rows.

**Inputs:** `r`; `m`; `rows`, a list of places for the rows.

**Result:** The number of rows, written to `rows`. Each row is a number of `2^m` bits.

**It fails when:** `r` or `m` is outside its range, or `rows` is too short.

**Method:** It makes one row for each product of at most `r` variables.

**Sources:** no outside source needed. Method: `docs/methods/reed_muller.md#rm_generator`. Complete.

### rm_encode

**In plain words:** Turns a message into a Reed-Muller codeword.

**More detail:** The result is the sum of the generator rows selected by set message bits. This [Reed-Muller encoding](https://en.wikipedia.org/wiki/Reed%E2%80%93Muller_code) adds rows with exclusive or and packs the evaluated symbols into an integer. The output has at most 64 bits.

**How it fits:** Use [rm_generator](#rm_generator) to inspect the selected building blocks and [rm_decode](#rm_decode) to recover a received message.

**Inputs:** `r`; `m`; `message`, a number below `2^k`.

**Result:** A codeword of `2^m` bits.

**It fails when:** `r` or `m` is outside its range, or the message is too large.

**Method:** It adds the rows of the generator that the message bits select.

**Sources:** no outside source needed. Method: `docs/methods/reed_muller.md#rm_encode`. Complete.

### rm_decode

**In plain words:** Repairs a received word that has some wrong bits, and gives back the message.

**More detail:** The result includes the recovered message and the distance to the corrected word. [Reed's majority-logic method](https://en.wikipedia.org/wiki/Reed%E2%80%93Muller_code) recovers coefficients from highest degree downward using repeated votes. The guaranteed radius is half of one less than the minimum distance, rounded down. Outside it, failure or an incorrect message is possible.

**How it fits:** Use [rm_encode](#rm_encode) for the matching sender and [rm_dimension](#rm_dimension) for the message size.

**Inputs:** `r`; `m`; `word`, a number below `2^(2^m)`.

**Result:** The message, the repaired codeword and the number of repaired bits.

**It fails when:** `r` or `m` is outside its range, the word is too large, or there are too many wrong bits (a decoding failure).

**Method:** It uses majority votes, one level after the other.

**Sources:** MacWilliams and Sloane 1977 (not read). Method: `docs/methods/reed_muller.md#rm_decode`. Still a gap: no source was read for it.

## Bounds on codes

A bound tells you the best a code can do. The input `q` is the number of symbols (at least 2), `n` is the length and `d` is the least distance between two codewords.

### sphere_volume

**In plain words:** Counts the words that differ from a given word in at most `r` places.

**More detail:** The result counts all words inside a Hamming sphere, including its centre. The [Hamming-space counting method](https://en.wikipedia.org/wiki/Hamming_space) chooses changed positions and then chooses a different symbol at each one. Checked integer arithmetic reports overflow rather than approximating an oversized count.

**How it fits:** Use [hamming_bound](#hamming_bound) or [gilbert_varshamov_bound](#gilbert_varshamov_bound) to turn volumes into code-size bounds.

**Inputs:** `q`, at least 2; `n`, a length from 0; `r`, from 0 to `n`.

**Result:** A whole number.

**It fails when:** `q` is below 2, `r` is above `n`, or the result is too large for a 128-bit number.

**Method:** It sums `n` choose `i` times `(q - 1)^i`, for `i` from 0 to `r`.

**Sources:** no outside source needed. Method: `docs/methods/bounds.md#sphere_volume`. Complete.

### singleton_bound

**In plain words:** Tells you the most codewords that a code of a given length and distance can have, by a simple rule.

**More detail:** The result is an upper bound on the number of codewords, not a promise that a code of that size exists. The [Singleton bound](https://en.wikipedia.org/wiki/Singleton_bound) counts how many distinct shortened words remain after deleting one fewer positions than the minimum distance. The implementation evaluates the resulting power with checked integer arithmetic.

**How it fits:** Compare with [hamming_bound](#hamming_bound), which also accounts for disjoint error spheres.

**Inputs:** `q`, at least 2; `n`, at least 1; `d`, from 1 to `n`.

**Result:** The largest number of codewords, `q^(n - d + 1)`.

**It fails when:** An input is outside its range, or the result is too large.

**Method:** It computes the power.

**Sources:** Singleton 1964 (not read). Method: `docs/methods/bounds.md#singleton_bound`. Still a gap: no source was read for it.

### hamming_bound

**In plain words:** Tells you the most codewords that a code can have if the spheres around the codewords must not overlap.

**More detail:** The result is an upper bound on code size. The [Hamming bound](https://en.wikipedia.org/wiki/Hamming_bound) divides the number of all words by the size of each disjoint correction sphere and rounds down. The total word count must fit in 128 bits even if the final quotient would fit.

**How it fits:** Use [sphere_volume](#sphere_volume) to inspect the denominator, or compare with [singleton_bound](#singleton_bound).

**Inputs:** `q`, at least 2; `n`, at least 1; `d`, from 1 to `n`.

**Result:** The largest number of codewords.

**It fails when:** An input is outside its range, or the result is too large.

**Method:** It divides `q^n` by the sphere volume of radius `(d - 1) / 2`, rounded down.

**Sources:** Hamming 1950 (not read), MacWilliams and Sloane 1977 (not read). Method: `docs/methods/bounds.md#hamming_bound`. Still a gap: no source was read for it.

### gilbert_varshamov_bound

**In plain words:** Tells you how many codewords a code can surely have. A code of this size always exists.

**More detail:** The result is a lower bound on the largest achievable code size, rather than an upper limit. The [Gilbert-Varshamov counting bound](https://en.wikipedia.org/wiki/Gilbert%E2%80%93Varshamov_bound) divides the total number of words by the volume of radius one less than the required distance, rounding up. The total word count must fit in 128 bits.

**How it fits:** Compare with [hamming_bound](#hamming_bound) to bracket possible code sizes.

**Inputs:** `q`, at least 2; `n`, at least 1; `d`, from 1 to `n`.

**Result:** A whole number.

**It fails when:** An input is outside its range, or the result is too large.

**Method:** It divides `q^n` by the sphere volume of radius `d - 1`, rounded up.

**Sources:** Gilbert 1952 (not read). Method: `docs/methods/bounds.md#gilbert_varshamov_bound`. Still a gap: no source was read for it.

### plotkin_bound

**In plain words:** Tells you the most codewords of a binary code when the distance is large.

**More detail:** The result is an upper bound for binary codes in the supported large-distance cases. The [binary Plotkin bound](https://en.wikipedia.org/wiki/Plotkin_bound) counts pairwise disagreements and uses different expressions for even and odd distances, including their boundary cases. Unsupported parameter regions return a no-value error rather than a general-purpose bound.

**How it fits:** Use [hamming_bound](#hamming_bound) or [singleton_bound](#singleton_bound) when this bound has no value.

**Inputs:** `n`, at least 1; `d`, from 1 to `n`.

**Result:** The largest number of codewords.

**It fails when:** An input is outside its range, or the bound does not hold for these values.

**Method:** It uses the Plotkin formula for `2d > n`.

**Sources:** Plotkin 1960 (not read). Method: `docs/methods/bounds.md#plotkin_bound`. Still a gap: no source was read for it.

### griesmer_length

**In plain words:** Tells you the shortest length that a code with `k` message symbols and distance `d` can have.

**More detail:** The result is a lower bound on the length of a linear code, not a construction of a code attaining it. The [Griesmer bound](https://en.wikipedia.org/wiki/Griesmer_bound) sums the distance divided by successive powers of the alphabet size, rounding each quotient upward. The length result must fit in 64 bits.

**How it fits:** Use [rm_dimension](#rm_dimension) or [bch_dimension](#bch_dimension) when comparing an actual code's message capacity with its length.

**Inputs:** `q`, at least 2; `k`, at least 1; `d`, at least 1.

**Result:** The least length.

**It fails when:** An input is outside its range, or the result is too large.

**Method:** It sums `d` divided by `q^i`, rounded up, for `i` from 0 to `k` - 1.

**Sources:** Griesmer 1960 (not read). Method: `docs/methods/bounds.md#griesmer_length`. Still a gap: no source was read for it.

## Weights and duals

### weight_distribution

**In plain words:** Counts how many codewords have each number of non-zero symbols. It shows how good a code is.

**More detail:** The output counts messages according to the number of non-zero symbols in their encoded words. The [weight-enumerator calculation](https://en.wikipedia.org/wiki/Enumerator_polynomial) enumerates at most 2^24 messages and tallies their weights. If the generator rows are dependent, a codeword is counted more than once, so use independent rows for distinct-codeword counts.

**How it fits:** Pass a valid linear-code distribution to [macwilliams](#macwilliams) to obtain the dual distribution without enumerating the dual.

**Inputs:** A field; `n`, from 1 to 64; `k`, from 1 to `n`; `generator`, `k` times `n` symbols below `p`; `out`, a list of `n + 1` places.

**Result:** The counts, written to `out`. Place `i` holds the number of codewords of weight `i`.

**It fails when:** An input is outside its range, there are too many codewords, or `out` is too short.

**Method:** It makes every codeword from the generator rows and counts its weight.

**Sources:** no outside source needed. Method: `docs/methods/weights.md#weight_distribution`. Complete.

### krawtchouk

**In plain words:** Computes a number that you need to move between a code and its dual code.

**More detail:** The result is one signed integer used in a weight-distribution transform. The [Krawtchouk polynomial formula](https://en.wikipedia.org/wiki/Kravchuk_polynomials) adds signed products of binomial coefficients and powers of one less than the alphabet size. Intermediate products and sums must fit in signed 128-bit integers even if the final value would fit.

**How it fits:** Use [macwilliams](#macwilliams) to apply these values to an entire distribution.

**Inputs:** `q`, at least 2; `n`, from 0 to 64; `j`, from 0 to `n`; `x`, from 0 to `n`.

**Result:** A whole number, which can be negative.

**It fails when:** An input is outside its range, or the result is too large.

**Method:** It sums products of binomial numbers with signs.

**Sources:** no outside source needed. Method: `docs/methods/weights.md#krawtchouk`. Complete.

### macwilliams

**In plain words:** Gives the weight counts of the dual code when you know the weight counts of the code.

**More detail:** The output gives the dual weight counts when the input is a valid linear-code distribution. The [MacWilliams identity](https://en.wikipedia.org/wiki/Enumerator_polynomial) weights the input counts with Krawtchouk values and divides by the original code size. Non-negative integer results are checked, but these arithmetic checks alone do not prove that an arbitrary input list comes from a code.

**How it fits:** Obtain the original counts with [weight_distribution](#weight_distribution), or inspect the transform coefficients with [krawtchouk](#krawtchouk).

**Inputs:** `q`, at least 2; `n`, from 0 to 64; `k`, the dimension; `a`, the counts of the code, `n + 1` places; `out`, a list of `n + 1` places.

**Result:** The counts of the dual code, written to `out`.

**It fails when:** An input is outside its range, `a` is not a valid count list, or `out` is too short.

**Method:** It applies the MacWilliams transform with Krawtchouk numbers.

**Sources:** MacWilliams and Sloane 1977 (not read). Method: `docs/methods/weights.md#macwilliams`. Still a gap: no source was read for it.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
