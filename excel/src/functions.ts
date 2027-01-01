import { call, column, engine, integer, range } from "./engine.ts";

/**
 * Test whether an unsigned integer is prime.
 * @customfunction IS_PRIME
 * @param n Integer, 0 through 4294967295; 0 and 1 are not primes.
 * @returns Boolean primality result.
 */
export function is_prime(n: number): boolean {
  return call((): boolean => engine().f64.isPrime(integer(n, "n")));
}

/**
 * Find the last nonzero polynomial coefficient.
 * @customfunction DEGREE
 * @param a Coefficient range, lowest degree first, integers 0 through 4294967295; trailing zeros allowed.
 * @returns One row: degree (integer, 0 for zero), found (Boolean, false for zero).
 */
export function degree(a: number[][]): (number | boolean)[][] {
  return call((): (number | boolean)[][] => {
    const result = engine().f64.polyDegree(range(a, "a"));
    return [[result.degree, result.found]];
  });
}

/**
 * Add two polynomials over a prime field.
 * @customfunction ADD
 * @param field Prime modulus, integer 2 through 4294967295.
 * @param a Coefficient range, integers 0 through field-1, lowest degree first, degree at most 64.
 * @param b Coefficient range, integers 0 through field-1, lowest degree first, degree at most 64.
 * @param out Output capacity range of u32 integers; needs room for the trimmed sum.
 * @returns Column of sum coefficients, lowest degree first, integers 0 through field-1.
 */
export function add(field: number, a: number[][], b: number[][], out: number[][]): number[][] {
  return call((): number[][] => {
    const p = integer(field, "field");
    const left = range(a, "a");
    const right = range(b, "b");
    const capacity = range(out, "out").length;
    return column(engine().f64.polyAdd(p, left, right), capacity);
  });
}

/**
 * Subtract two polynomials over a prime field.
 * @customfunction SUB
 * @param field Prime modulus, integer 2 through 4294967295.
 * @param a Coefficient range, integers 0 through field-1, lowest degree first, degree at most 64.
 * @param b Coefficient range, integers 0 through field-1, lowest degree first, degree at most 64.
 * @param out Output capacity range of u32 integers; needs room for the trimmed difference.
 * @returns Column of difference coefficients, lowest degree first, integers 0 through field-1.
 */
export function sub(field: number, a: number[][], b: number[][], out: number[][]): number[][] {
  return call((): number[][] => {
    const p = integer(field, "field");
    const left = range(a, "a");
    const right = range(b, "b");
    const capacity = range(out, "out").length;
    return column(engine().f64.polySub(p, left, right), capacity);
  });
}

const col = column;
const u32 = integer;
const list = range;
import { FiniteFieldsCodesError, STATUS } from "../../wasm/js/finite-fields-codes.js";
import type { BinaryDecoded, FactorEntry, RsDecoded } from "../../wasm/js/finite-fields-codes.js";
type Cell = number | string;
type Range = number[][];
function u64(value: Cell, name: string): bigint {
  if (
    (typeof value === "number" && !Number.isSafeInteger(value)) ||
    (typeof value === "string" && !/^\d+$/.test(value))
  ) {
    throw new FiniteFieldsCodesError(STATUS.INVALID_INPUT, "invalid_input", name, "exact u64");
  }
  const n = BigInt(value);
  if (n < 0n || n > 18446744073709551615n) {
    throw new FiniteFieldsCodesError(STATUS.INVALID_INPUT, "invalid_input", name, "expected u64");
  }
  return n;
}
function cell(value: bigint): Cell {
  return value >= -9007199254740991n && value <= 9007199254740991n ? Number(value) : String(value);
}
function decoded(value: BinaryDecoded): Cell[][] {
  return [[cell(value.codeword), cell(value.message), value.errors]];
}
/** Scale a polynomial. @customfunction SCALE @param field Prime modulus, integer 2..4294967295. @param a Coefficients, degree <=64, integers 0..field-1, lowest first. @param c Scalar integer 0..4294967295. @param out Capacity range, u32 entries, room for trimmed result. @returns Column of coefficients, integers 0..field-1. */
export function scale(field: number, a: Range, c: number, out: Range): Range {
  return call(() =>
    col(
      engine().f64.polyScale(u32(field, "field"), u32(c, "c"), list(a, "a")),
      list(out, "out").length,
    ),
  );
}
/** Multiply polynomials. @customfunction MUL @param field Prime modulus, integer 2..4294967295. @param a Coefficients, degree <=64, integers 0..field-1, lowest first. @param b Coefficients, degree <=64, integers 0..field-1, lowest first. @param out Capacity range, u32 entries, room for trimmed result. @returns Column of coefficients, integers 0..field-1. */
export function mul(field: number, a: Range, b: Range, out: Range): Range {
  return call(() =>
    col(
      engine().f64.polyMul(u32(field, "field"), list(a, "a"), list(b, "b")),
      list(out, "out").length,
    ),
  );
}
/** Find a polynomial remainder. @customfunction REM @param field Prime modulus, integer 2..4294967295. @param a Coefficients, degree <=64, integers 0..field-1, lowest first. @param b Coefficients, degree <=64, integers 0..field-1, lowest first. @param out Capacity range, u32 entries, room for trimmed result. @returns Column of coefficients, integers 0..field-1. */
export function rem(field: number, a: Range, b: Range, out: Range): Range {
  return call(() =>
    col(
      engine().f64.polyRem(u32(field, "field"), list(a, "a"), list(b, "b")),
      list(out, "out").length,
    ),
  );
}
/** Normalize a polynomial to monic. @customfunction MONIC @param field Prime modulus, integer 2..4294967295. @param a Coefficients, degree <=64, integers 0..field-1, lowest first. @param out Capacity range, u32 entries, room for trimmed result. @returns Column of coefficients, integers 0..field-1. */
export function monic(field: number, a: Range, out: Range): Range {
  return call(() =>
    col(engine().f64.polyMonic(u32(field, "field"), list(a, "a")), list(out, "out").length),
  );
}
/** Find the monic polynomial gcd. @customfunction GCD @param field Prime modulus, integer 2..4294967295. @param a Coefficients, degree <=64, integers 0..field-1, lowest first. @param b Coefficients, degree <=64, integers 0..field-1, lowest first. @param out Capacity range, u32 entries, room for trimmed result. @returns Column of coefficients, integers 0..field-1. */
export function gcd(field: number, a: Range, b: Range, out: Range): Range {
  return call(() =>
    col(
      engine().f64.polyGcd(u32(field, "field"), list(a, "a"), list(b, "b")),
      list(out, "out").length,
    ),
  );
}
/** Differentiate a polynomial. @customfunction DERIVATIVE @param field Prime modulus, integer 2..4294967295. @param a Coefficients, degree <=64, integers 0..field-1, lowest first. @param out Capacity range, u32 entries, room for trimmed result. @returns Column of coefficients, integers 0..field-1. */
export function derivative(field: number, a: Range, out: Range): Range {
  return call(() =>
    col(engine().f64.polyDerivative(u32(field, "field"), list(a, "a")), list(out, "out").length),
  );
}
/** Multiply modulo a nonzero polynomial. @customfunction MUL_MOD @param field Prime modulus, integer 2..4294967295. @param a Coefficients, degree <=64, integers 0..field-1, lowest first. @param b Coefficients, degree <=64, integers 0..field-1, lowest first. @param m Modulus coefficients, nonzero, degree <=64, integers 0..field-1. @param out Capacity range, u32 entries, room for trimmed result. @returns Column of coefficients, integers 0..field-1. */
export function mul_mod(field: number, a: Range, b: Range, m: Range, out: Range): Range {
  return call(() =>
    col(
      engine().f64.polyMulMod(u32(field, "field"), list(a, "a"), list(b, "b"), list(m, "m")),
      list(out, "out").length,
    ),
  );
}
/** Raise a polynomial modulo a nonzero polynomial. @customfunction POW_MOD @param field Prime modulus, integer 2..4294967295. @param a Coefficients, degree <=64, integers 0..field-1, lowest first. @param e Exponent 0..18446744073709551615; digit text above 2^53-1. @param m Modulus coefficients, nonzero, degree <=64, integers 0..field-1. @param out Capacity range, u32 entries, room for trimmed result. @returns Column of coefficients, integers 0..field-1. */
export function pow_mod(field: number, a: Range, e: Cell, m: Range, out: Range): Range {
  return call(() =>
    col(
      engine().f64.polyPowMod(u32(field, "field"), u64(e, "e"), list(a, "a"), list(m, "m")),
      list(out, "out").length,
    ),
  );
}
/** Evaluate a polynomial. @customfunction EVAL @param field Prime modulus, integer 2..4294967295. @param a Coefficients, degree <=64, integers 0..field-1, lowest first. @param x Field element, integer 0..4294967295. @returns Field element, integer 0..field-1. */
function polynomial_eval(field: number, a: Range, x: number): number {
  return call(() => engine().f64.polyEval(u32(field, "field"), u32(x, "x"), list(a, "a")));
}
/** Divide polynomials. @customfunction DIV_REM @param field Prime modulus, integer 2..4294967295. @param a Coefficients, degree <=64, integers 0..field-1, lowest first. @param b Coefficients, degree <=64, integers 0..field-1, lowest first. @param q Quotient capacity range, u32 entries. @param r Remainder capacity range, u32 entries. @returns One row: quotient, remainder, each a JSON coefficient list. */
export function div_rem(field: number, a: Range, b: Range, q: Range, r: Range): string[][] {
  return call(() => {
    const v = engine().f64.polyDivRem(u32(field, "field"), list(a, "a"), list(b, "b"));
    col(v.quotient, list(q, "q").length);
    col(v.remainder, list(r, "r").length);
    return [[JSON.stringify(v.quotient), JSON.stringify(v.remainder)]];
  });
}
/** Construct a BCH generator. @customfunction BCH_GENERATOR @param m Extension degree, integer 2..6; n=2^m-1 bits. @param prim Primitive polynomial mask, degree m, leading bit included. @param t Correctable bit count, integer >=1, generator degree <n. @returns Integer bit mask; digit text above 2^53-1. */
export function bch_generator(m: number, prim: number, t: number): Cell {
  return call(() => cell(engine().f64.bchGenerator(u32(m, "m"), u32(prim, "prim"), u32(t, "t"))));
}
/** Find BCH message length. @customfunction BCH_DIMENSION @param m Extension degree, integer 2..6; n=2^m-1 bits. @param prim Primitive polynomial mask, degree m, leading bit included. @param t Correctable bit count, integer >=1, generator degree <n. @returns Message length in bits. */
export function bch_dimension(m: number, prim: number, t: number): number {
  return call(() => engine().f64.bchDimension(u32(m, "m"), u32(prim, "prim"), u32(t, "t")));
}
/** Encode BCH message bits. @customfunction BCH_ENCODE @param m Extension degree, integer 2..6; n=2^m-1 bits. @param prim Primitive polynomial mask, degree m, leading bit included. @param t Correctable bit count, integer >=1, generator degree <n. @param message Message bits, 0..2^k-1; digit text above 2^53-1. @returns Integer bit mask; digit text above 2^53-1. */
export function bch_encode(m: number, prim: number, t: number, message: Cell): Cell {
  return call(() =>
    cell(
      engine().f64.bchEncode(u32(m, "m"), u32(prim, "prim"), u32(t, "t"), u64(message, "message")),
    ),
  );
}
/** Find BCH syndromes. @customfunction BCH_SYNDROMES @param m Extension degree, integer 2..6; n=2^m-1 bits. @param prim Primitive polynomial mask, degree m, leading bit included. @param t Correctable bit count, integer >=1, generator degree <n. @param word Word bits, 0..2^n-1; digit text above 2^53-1. @param out Capacity range, u32 entries, room for trimmed result. @returns Column of 2t syndromes, integers 0..2^m-1. */
export function bch_syndromes(m: number, prim: number, t: number, word: Cell, out: Range): Range {
  return call(() =>
    col(
      engine().f64.bchSyndromes(u32(m, "m"), u32(prim, "prim"), u32(t, "t"), u64(word, "word")),
      list(out, "out").length,
    ),
  );
}
/** Correct up to t BCH bit errors. @customfunction BCH_DECODE @param m Extension degree, integer 2..6; n=2^m-1 bits. @param prim Primitive polynomial mask, degree m, leading bit included. @param t Correctable bit count, integer >=1, generator degree <n. @param word Word bits, 0..2^n-1; digit text above 2^53-1. @returns One row: codeword bits, message bits, corrected bit count; large masks are digit text. */
export function bch_decode(m: number, prim: number, t: number, word: Cell): Cell[][] {
  return call(() =>
    decoded(engine().f64.bchDecode(u32(m, "m"), u32(prim, "prim"), u32(t, "t"), u64(word, "word"))),
  );
}
/** Construct quadratic-residue generators. @customfunction QR_GENERATORS @param n Prime length 7..63, congruent to 1 or 7 modulo 8. @returns One row: g1, g2, ascending generator masks; large masks are digit text. */
export function qr_generators(n: number): Cell[][] {
  return call(() => {
    const v = engine().f64.qrGenerators(u32(n, "n"));
    return [[cell(v.g1), cell(v.g2)]];
  });
}
/** Encode cyclic message bits. @customfunction CYCLIC_ENCODE @param n Code length in bits, integer 2..63. @param g Generator mask dividing x^n+1, degree 1..n-1; digit text allowed. @param message Message bits, 0..2^k-1; digit text above 2^53-1. @returns Integer bit mask; digit text above 2^53-1. */
export function cyclic_encode(n: number, g: Cell, message: Cell): Cell {
  return call(() =>
    cell(engine().f64.cyclicEncode(u32(n, "n"), u64(g, "g"), u64(message, "message"))),
  );
}
/** Sphere volume. @customfunction SPHERE_VOLUME @param q Alphabet size, integer 2..4294967295. @param n Length in symbols, integer 0..4294967295. @param r Radius in symbols, integer 0..n. @returns Exact integer code count; digit text above 2^53-1. */
export function sphere_volume(q: number, n: number, r: number): Cell {
  return call(() => cell(engine().f64.sphereVolume(u32(q, "q"), u32(n, "n"), u32(r, "r"))));
}
/** Singleton bound. @customfunction SINGLETON_BOUND @param q Alphabet size, integer 2..4294967295. @param n Code length in symbols, integer 1..4294967295. @param d Minimum distance in symbols, integer 1..n. @returns Exact integer code count; digit text above 2^53-1. */
export function singleton_bound(q: number, n: number, d: number): Cell {
  return call(() => cell(engine().f64.singletonBound(u32(q, "q"), u32(n, "n"), u32(d, "d"))));
}
/** Hamming bound. @customfunction HAMMING_BOUND @param q Alphabet size, integer 2..4294967295. @param n Code length in symbols, integer 1..4294967295. @param d Minimum distance in symbols, integer 1..n. @returns Exact integer code count; digit text above 2^53-1. */
export function hamming_bound(q: number, n: number, d: number): Cell {
  return call(() => cell(engine().f64.hammingBound(u32(q, "q"), u32(n, "n"), u32(d, "d"))));
}
/** Gilbert varshamov bound. @customfunction GILBERT_VARSHAMOV_BOUND @param q Alphabet size, integer 2..4294967295. @param n Code length in symbols, integer 1..4294967295. @param d Minimum distance in symbols, integer 1..n. @returns Exact integer code count; digit text above 2^53-1. */
export function gilbert_varshamov_bound(q: number, n: number, d: number): Cell {
  return call(() =>
    cell(engine().f64.gilbertVarshamovBound(u32(q, "q"), u32(n, "n"), u32(d, "d"))),
  );
}
/** Plotkin bound. @customfunction PLOTKIN_BOUND @param n Code length in symbols, integer 1..4294967295. @param d Minimum distance in symbols, integer 1..n. @returns Exact integer code count; digit text above 2^53-1. */
export function plotkin_bound(n: number, d: number): Cell {
  return call(() => cell(engine().f64.plotkinBound(u32(n, "n"), u32(d, "d"))));
}
/** Find the Griesmer minimum length in symbols. @customfunction GRIESMER_LENGTH @param q Alphabet size, integer 2..4294967295. @param k Dimension, integer 1..4294967295. @param d Distance, integer 1..18446744073709551615; digit text allowed. @returns Exact integer code count; digit text above 2^53-1. */
export function griesmer_length(q: number, k: number, d: Cell): Cell {
  return call(() => cell(engine().f64.griesmerLength(u32(q, "q"), u32(k, "k"), u64(d, "d"))));
}
/** Hamming encode. @customfunction HAMMING_ENCODE @param r Parity bit count, integer 2..6; n=2^r-1, k=n-r. @param message Message bits, 0..2^k-1; digit text above 2^53-1. @returns Word bit mask (extended: n+1 bits); digit text above 2^53-1. */
export function hamming_encode(r: number, message: Cell): Cell {
  return call(() => cell(engine().f64.hammingEncode(u32(r, "r"), u64(message, "message"))));
}
/** Hamming syndrome. @customfunction HAMMING_SYNDROME @param r Parity bit count, integer 2..6; n=2^r-1, k=n-r. @param word Word bits, 0..2^n-1; digit text above 2^53-1. @returns Syndrome, integer 0..n; nonzero is a 1-based bit position. */
export function hamming_syndrome(r: number, word: Cell): number {
  return call(() => engine().f64.hammingSyndrome(u32(r, "r"), u64(word, "word")));
}
/** Hamming decode. @customfunction HAMMING_DECODE @param r Parity bit count, integer 2..6; n=2^r-1, k=n-r. @param word Word bits, 0..2^n-1; digit text above 2^53-1. @returns One row: codeword bits, message bits, corrected bit count; large masks are digit text. */
export function hamming_decode(r: number, word: Cell): Cell[][] {
  return call(() => decoded(engine().f64.hammingDecode(u32(r, "r"), u64(word, "word"))));
}
/** Extended hamming encode. @customfunction EXTENDED_HAMMING_ENCODE @param r Parity bit count, integer 2..6; n=2^r-1, k=n-r. @param message Message bits, 0..2^k-1; digit text above 2^53-1. @returns Word bit mask (extended: n+1 bits); digit text above 2^53-1. */
export function extended_hamming_encode(r: number, message: Cell): Cell {
  return call(() => cell(engine().f64.extendedHammingEncode(u32(r, "r"), u64(message, "message"))));
}

export { polynomial_eval as eval };
function rsArgs(p: number, n: number, k: number, a: number): [number, number, number, number] {
  return [u32(p, "field"), u32(n, "n"), u32(k, "k"), u32(a, "alpha")];
}
function rs2mArgs(
  m: number,
  polynomial: number,
  n: number,
  k: number,
  firstRoot: number,
): [number, number, number, number, number] {
  return [
    u32(m, "m"),
    u32(polynomial, "polynomial"),
    u32(n, "n"),
    u32(k, "k"),
    u32(firstRoot, "first_root"),
  ];
}
function counts(values: readonly bigint[], out: Range): Cell[][] {
  col(Array<number>(values.length).fill(0), list(out, "out").length);
  return values.map((v): Cell[] => [cell(v)]);
}
function factors(values: readonly FactorEntry[], out: Range): Cell[][] {
  col(Array<number>(values.length).fill(0), list(out, "out").length);
  return values.map((v): Cell[] => [v.multiplicity, v.len, JSON.stringify(v.coeffs)]);
}
function rsResult(value: RsDecoded, out: Range): Cell[][] {
  col(value.codeword, list(out, "out").length);
  return [[value.errors, JSON.stringify(value.codeword)]];
}
function softSamples(soft: Range): number[] {
  return soft.flat().map((v): number => {
    if (!Number.isInteger(v) || v < -2147483648 || v > 2147483647) {
      throw new FiniteFieldsCodesError(STATUS.INVALID_INPUT, "invalid_input", "soft", "i32");
    }
    return v;
  });
}
/** Correct one extended Hamming bit error. @customfunction EXTENDED_HAMMING_DECODE @param r Redundancy bits, integer 2..6. @param word Word bits, u64; digit text above 2^53-1, below 2^(2^r). @returns One row: codeword, message (bits; digit text above 2^53-1), errors (bit count). */
export function extended_hamming_decode(r: number, word: Cell): Cell[][] {
  return call(() => decoded(engine().f64.extendedHammingDecode(u32(r, "r"), u64(word, "word"))));
}
/** Test polynomial irreducibility. @customfunction IS_IRREDUCIBLE @param field Prime modulus, integer 2..4294967295. @param f Coefficients, lowest first, degree 1..64, integers 0..field-1. @returns Boolean result. */
export function is_irreducible(field: number, f: Range): boolean {
  return call(() => engine().f64.isIrreducible(u32(field, "field"), list(f, "f")));
}
/** Find the multiplicative order of x; f must be irreducible with nonzero constant. @customfunction ORDER_OF_X @param field Prime modulus, integer 2..4294967295. @param f Coefficients, lowest first, degree 1..64, integers 0..field-1. @returns Order, integer u64; digit text above 2^53-1. */
export function order_of_x(field: number, f: Range): Cell {
  return call(() => cell(engine().f64.orderOfX(u32(field, "field"), list(f, "f"))));
}
/** Test whether x generates the nonzero residue field. @customfunction IS_PRIMITIVE @param field Prime modulus, integer 2..4294967295. @param f Coefficients, lowest first, degree 1..64, integers 0..field-1. @returns Boolean result. */
export function is_primitive(field: number, f: Range): boolean {
  return call(() => engine().f64.isPrimitive(u32(field, "field"), list(f, "f")));
}
/** Find the first monic irreducible polynomial by height then lower coefficients. @customfunction FIRST_IRREDUCIBLE @param field Prime modulus, integer 2..4294967295. @param m Degree, integer 1..64. @param out Capacity range of u32 entries; room for the result. @returns Column of m+1 coefficients, integers 0..field-1, lowest first. */
export function first_irreducible(field: number, m: number, out: Range): Range {
  return call(() =>
    col(engine().f64.firstIrreducible(u32(field, "field"), u32(m, "m")), list(out, "out").length),
  );
}
/** Count monic irreducible polynomials. @customfunction COUNT_IRREDUCIBLE @param field Prime modulus, integer 2..4294967295. @param m Degree, integer 1..64. @returns Polynomial count, exact integer; digit text above 2^53-1. */
export function count_irreducible(field: number, m: number): Cell {
  return call(() => cell(engine().f64.countIrreducible(u32(field, "field"), u32(m, "m"))));
}
/** Find the first monic primitive polynomial by height then lower coefficients. @customfunction FIRST_PRIMITIVE @param field Prime modulus, integer 2..4294967295. @param m Degree, integer 1..64. @param out Capacity range of u32 entries; room for the result. @returns Column of m+1 coefficients, integers 0..field-1, lowest first. */
export function first_primitive(field: number, m: number, out: Range): Range {
  return call(() =>
    col(engine().f64.firstPrimitive(u32(field, "field"), u32(m, "m")), list(out, "out").length),
  );
}
/** Count monic primitive polynomials. @customfunction COUNT_PRIMITIVE @param field Prime modulus, integer 2..4294967295. @param m Degree, integer 1..64. @returns Polynomial count, exact integer; digit text above 2^53-1. */
export function count_primitive(field: number, m: number): Cell {
  return call(() => cell(engine().f64.countPrimitive(u32(field, "field"), u32(m, "m"))));
}
/** Find the Reed-Muller dimension. @customfunction RM_DIMENSION @param r Order, integer 0..m. @param m Variable count, integer 1..6; length 2^m bits. @returns Dimension k, integer 1..64. */
export function rm_dimension(r: number, m: number): number {
  return call(() => engine().f64.rmDimension(u32(r, "r"), u32(m, "m")));
}
/** Construct Reed-Muller generator rows in monomial order. @customfunction RM_GENERATOR @param r Order, integer 0..m. @param m Variable count, integer 1..6; length 2^m bits. @param rows Capacity range of u32 entries, at least k rows. @returns Column of generator bit masks; digit text above 2^53-1. */
export function rm_generator(r: number, m: number, rows: Range): Cell[][] {
  return call(() => counts(engine().f64.rmGenerator(u32(r, "r"), u32(m, "m")), rows));
}
/** Encode Reed-Muller message bits. @customfunction RM_ENCODE @param r Order, integer 0..m. @param m Variable count, integer 1..6; length 2^m bits. @param message Message bits, below 2^k; digit text above 2^53-1. @returns Codeword bits, u64; digit text above 2^53-1. */
export function rm_encode(r: number, m: number, message: Cell): Cell {
  return call(() => cell(engine().f64.rmEncode(u32(r, "r"), u32(m, "m"), u64(message, "message"))));
}
/** Correct Reed-Muller errors within the bounded distance. @customfunction RM_DECODE @param r Order, integer 0..m. @param m Variable count, integer 1..6; length 2^m bits. @param word Word bits, below 2^(2^m); digit text above 2^53-1. @returns One row: codeword, message (bits; digit text above 2^53-1), errors (bit count). */
export function rm_decode(r: number, m: number, word: Cell): Cell[][] {
  return call(() => decoded(engine().f64.rmDecode(u32(r, "r"), u32(m, "m"), u64(word, "word"))));
}
/** Decode first-order Reed-Muller bits by maximum likelihood. @customfunction RM1_DECODE_ML @param m Variable count, integer 1..6; length 2^m bits. @param word Word bits, below 2^(2^m); digit text above 2^53-1. @returns One row: codeword, message (bits; digit text above 2^53-1), errors (bit count). */
export function rm1_decode_ml(m: number, word: Cell): Cell[][] {
  return call(() => decoded(engine().f64.rm1DecodeMl(u32(m, "m"), u64(word, "word"))));
}
/** Decode first-order Reed-Muller signed soft samples. @customfunction RM1_DECODE_SOFT @param m Variable count, integer 1..6; length 2^m bits. @param soft Exactly 2^m signed integer samples, magnitude <=2^20; positive favors bit 0. @returns One row: codeword, message (bits; digit text above 2^53-1), errors (bit count). */
export function rm1_decode_soft(m: number, soft: Range): Cell[][] {
  return call(() => decoded(engine().f64.rm1DecodeSoft(u32(m, "m"), softSamples(soft))));
}
/** Construct the narrow-sense Reed-Solomon generator. @customfunction RS_GENERATOR @param field Prime modulus, integer 2..4294967295. @param n Length in symbols, integer 2..64, divides field-1. @param k Dimension in symbols, integer 1..n-1. @param alpha Field element, u32, multiplicative order exactly n. @param out Capacity range of u32 entries; room for the result. @returns Column of symbols, integers 0..field-1; generator n-k+1, encoder n, syndromes n-k. */
export function rs_generator(
  field: number,
  n: number,
  k: number,
  alpha: number,
  out: Range,
): Range {
  return call(() =>
    col(engine().f64.rsGenerator(...rsArgs(field, n, k, alpha)), list(out, "out").length),
  );
}
/** Encode a systematic Reed-Solomon message. @customfunction RS_ENCODE @param field Prime modulus, integer 2..4294967295. @param n Length in symbols, integer 2..64, divides field-1. @param k Dimension in symbols, integer 1..n-1. @param alpha Field element, u32, multiplicative order exactly n. @param message Exactly k symbols, integers 0..field-1. @param out Capacity range of u32 entries; room for the result. @returns Column of symbols, integers 0..field-1; generator n-k+1, encoder n, syndromes n-k. */
export function rs_encode(
  field: number,
  n: number,
  k: number,
  alpha: number,
  message: Range,
  out: Range,
): Range {
  return call(() =>
    col(
      engine().f64.rsEncode(...rsArgs(field, n, k, alpha), list(message, "message")),
      list(out, "out").length,
    ),
  );
}
/** Compute n-k Reed-Solomon syndromes. @customfunction RS_SYNDROMES @param field Prime modulus, integer 2..4294967295. @param n Length in symbols, integer 2..64, divides field-1. @param k Dimension in symbols, integer 1..n-1. @param alpha Field element, u32, multiplicative order exactly n. @param word Exactly n symbols, integers 0..field-1. @param out Capacity range of u32 entries; room for the result. @returns Column of symbols, integers 0..field-1; generator n-k+1, encoder n, syndromes n-k. */
export function rs_syndromes(
  field: number,
  n: number,
  k: number,
  alpha: number,
  word: Range,
  out: Range,
): Range {
  return call(() =>
    col(
      engine().f64.rsSyndromes(...rsArgs(field, n, k, alpha), list(word, "word")),
      list(out, "out").length,
    ),
  );
}
/** Correct Reed-Solomon symbol errors. @customfunction RS_DECODE @param field Prime modulus, integer 2..4294967295. @param n Length in symbols, integer 2..64, divides field-1. @param k Dimension in symbols, integer 1..n-1. @param alpha Field element, u32, multiplicative order exactly n. @param word Exactly n symbols, integers 0..field-1. @param out Capacity range of u32 entries; room for the result. @returns One row: errors (symbol count), codeword (JSON array of n symbols). */
export function rs_decode(
  field: number,
  n: number,
  k: number,
  alpha: number,
  word: Range,
  out: Range,
): Cell[][] {
  return call(() =>
    rsResult(engine().f64.rsDecode(...rsArgs(field, n, k, alpha), list(word, "word")), out),
  );
}
/** Correct Reed-Solomon errors and erasures. @customfunction RS_DECODE_ERASURES @param field Prime modulus, integer 2..4294967295. @param n Length in symbols, integer 2..64, divides field-1. @param k Dimension in symbols, integer 1..n-1. @param alpha Field element, u32, multiplicative order exactly n. @param word Exactly n symbols, integers 0..field-1. @param erasures Distinct erased symbol positions, integers 0..n-1; 2*errors+erasures <= n-k. @param out Capacity range of u32 entries; room for the result. @returns One row: errors (symbol count), codeword (JSON array of n symbols). */
export function rs_decode_erasures(
  field: number,
  n: number,
  k: number,
  alpha: number,
  word: Range,
  erasures: Range,
  out: Range,
): Cell[][] {
  return call(() =>
    rsResult(
      engine().f64.rsDecodeErasures(
        ...rsArgs(field, n, k, alpha),
        list(word, "word"),
        list(erasures, "erasures"),
      ),
      out,
    ),
  );
}
/** Construct a Reed-Solomon generator over GF(2^m). @customfunction RS2M_GENERATOR @param m Field degree, integer 2..16. @param polynomial Field polynomial as a bit mask, integer. @param parity Parity symbol count, integer >=1. @param first_root First root exponent, integer >=0. @param out Capacity range of u32 entries; room for the result. @returns Column of symbols, integers 0..2^m-1, lowest power first; parity+1 entries. */
export function rs2m_generator(
  m: number,
  polynomial: number,
  parity: number,
  first_root: number,
  out: Range,
): Range {
  return call(() =>
    col(
      engine().f64.rs2mGenerator(
        u32(m, "m"),
        u32(polynomial, "polynomial"),
        u32(parity, "parity"),
        u32(first_root, "first_root"),
      ),
      list(out, "out").length,
    ),
  );
}
/** Encode a systematic Reed-Solomon message over GF(2^m). @customfunction RS2M_ENCODE @param m Field degree, integer 2..16. @param polynomial Field polynomial as a bit mask, integer. @param n Length in symbols, integer. @param k Dimension in symbols, integer 1..n-1. @param first_root First root exponent, integer >=0. @param message Exactly k symbols, integers 0..2^m-1. @param out Capacity range of u32 entries; room for the result. @returns Column of n symbols, integers 0..2^m-1, parity first. */
export function rs2m_encode(
  m: number,
  polynomial: number,
  n: number,
  k: number,
  first_root: number,
  message: Range,
  out: Range,
): Range {
  return call(() =>
    col(
      engine().f64.rs2mEncode(
        ...rs2mArgs(m, polynomial, n, k, first_root),
        list(message, "message"),
      ),
      list(out, "out").length,
    ),
  );
}
/** Compute n-k Reed-Solomon syndromes over GF(2^m). @customfunction RS2M_SYNDROMES @param m Field degree, integer 2..16. @param polynomial Field polynomial as a bit mask, integer. @param n Length in symbols, integer. @param k Dimension in symbols, integer 1..n-1. @param first_root First root exponent, integer >=0. @param word Exactly n symbols, integers 0..2^m-1. @param out Capacity range of u32 entries; room for the result. @returns Column of n-k symbols, integers 0..2^m-1. */
export function rs2m_syndromes(
  m: number,
  polynomial: number,
  n: number,
  k: number,
  first_root: number,
  word: Range,
  out: Range,
): Range {
  return call(() =>
    col(
      engine().f64.rs2mSyndromes(...rs2mArgs(m, polynomial, n, k, first_root), list(word, "word")),
      list(out, "out").length,
    ),
  );
}
/** Correct Reed-Solomon errors and erasures over GF(2^m). @customfunction RS2M_DECODE @param m Field degree, integer 2..16. @param polynomial Field polynomial as a bit mask, integer. @param n Length in symbols, integer. @param k Dimension in symbols, integer 1..n-1. @param first_root First root exponent, integer >=0. @param word Exactly n symbols, integers 0..2^m-1. @param erasures Distinct erased symbol positions, integers 0..n-1; 2*errors+erasures <= n-k. @param out Capacity range of u32 entries; room for the result. @returns One row: errors (symbol count), codeword (JSON array of n symbols). */
export function rs2m_decode(
  m: number,
  polynomial: number,
  n: number,
  k: number,
  first_root: number,
  word: Range,
  erasures: Range,
  out: Range,
): Cell[][] {
  return call(() =>
    rsResult(
      engine().f64.rs2mDecode(
        ...rs2mArgs(m, polynomial, n, k, first_root),
        list(word, "word"),
        list(erasures, "erasures"),
      ),
      out,
    ),
  );
}
/** Encode a systematic Reed-Solomon message over GF(2^8) on bytes. @customfunction RS2M_ENCODE_BYTES @param m Field degree, integer 8. @param polynomial Field polynomial as a bit mask, integer. @param n Length in bytes, integer. @param k Dimension in bytes, integer 1..n-1. @param first_root First root exponent, integer >=0. @param message Exactly k bytes, integers 0..255. @param out Capacity range of u32 entries; room for the result. @returns Column of n bytes, integers 0..255, parity first. */
export function rs2m_encode_bytes(
  m: number,
  polynomial: number,
  n: number,
  k: number,
  first_root: number,
  message: Range,
  out: Range,
): Range {
  return call(() =>
    col(
      engine().f64.rs2mEncodeBytes(
        ...rs2mArgs(m, polynomial, n, k, first_root),
        list(message, "message"),
      ),
      list(out, "out").length,
    ),
  );
}
/** Compute n-k Reed-Solomon syndromes of a byte word over GF(2^8). @customfunction RS2M_SYNDROMES_BYTES @param m Field degree, integer 8. @param polynomial Field polynomial as a bit mask, integer. @param n Length in bytes, integer. @param k Dimension in bytes, integer 1..n-1. @param first_root First root exponent, integer >=0. @param word Exactly n bytes, integers 0..255. @param out Capacity range of u32 entries; room for the result. @returns Column of n-k symbols, integers 0..255. */
export function rs2m_syndromes_bytes(
  m: number,
  polynomial: number,
  n: number,
  k: number,
  first_root: number,
  word: Range,
  out: Range,
): Range {
  return call(() =>
    col(
      engine().f64.rs2mSyndromesBytes(
        ...rs2mArgs(m, polynomial, n, k, first_root),
        list(word, "word"),
      ),
      list(out, "out").length,
    ),
  );
}
/** Correct Reed-Solomon errors and erasures on bytes over GF(2^8). @customfunction RS2M_DECODE_BYTES @param m Field degree, integer 8. @param polynomial Field polynomial as a bit mask, integer. @param n Length in bytes, integer. @param k Dimension in bytes, integer 1..n-1. @param first_root First root exponent, integer >=0. @param word Exactly n bytes, integers 0..255. @param erasures Distinct erased byte positions, integers 0..n-1; 2*errors+erasures <= n-k. @param out Capacity range of u32 entries; room for the result. @returns One row: errors (byte count), codeword (JSON array of n bytes). */
export function rs2m_decode_bytes(
  m: number,
  polynomial: number,
  n: number,
  k: number,
  first_root: number,
  word: Range,
  erasures: Range,
  out: Range,
): Cell[][] {
  return call(() =>
    rsResult(
      engine().f64.rs2mDecodeBytes(
        ...rs2mArgs(m, polynomial, n, k, first_root),
        list(word, "word"),
        list(erasures, "erasures"),
      ),
      out,
    ),
  );
}
/** Factor a polynomial over a prime field. @customfunction SQUAREFREE_FACTORIZATION @param field Prime modulus, integer 2..4294967295. @param f Nonzero coefficients, lowest first, degree <=64, integers 0..field-1; distinct/equal degree require square-free f. @param out Capacity range of u32 entries; room for the result. @returns Rows: multiplicity (degree label for distinct-degree), len, coeffs (JSON array, lowest first). */
export function squarefree_factorization(field: number, f: Range, out: Range): Cell[][] {
  return call(() =>
    factors(engine().f64.squarefreeFactorization(u32(field, "field"), list(f, "f")), out),
  );
}
/** Factor a polynomial over a prime field. @customfunction DISTINCT_DEGREE_FACTORIZATION @param field Prime modulus, integer 2..4294967295. @param f Nonzero coefficients, lowest first, degree <=64, integers 0..field-1; distinct/equal degree require square-free f. @param out Capacity range of u32 entries; room for the result. @returns Rows: multiplicity (degree label for distinct-degree), len, coeffs (JSON array, lowest first). */
export function distinct_degree_factorization(field: number, f: Range, out: Range): Cell[][] {
  return call(() =>
    factors(engine().f64.distinctDegreeFactorization(u32(field, "field"), list(f, "f")), out),
  );
}
/** Factor a polynomial over a prime field. @customfunction EQUAL_DEGREE_FACTORIZATION @param field Prime modulus, integer 2..4294967295. @param f Nonzero coefficients, lowest first, degree <=64, integers 0..field-1; distinct/equal degree require square-free f. @param d Common irreducible degree, integer 1..degree(f), dividing degree(f). @param out Capacity range of u32 entries; room for the result. @returns Rows: multiplicity (degree label for distinct-degree), len, coeffs (JSON array, lowest first). */
export function equal_degree_factorization(
  field: number,
  f: Range,
  d: number,
  out: Range,
): Cell[][] {
  return call(() =>
    factors(
      engine().f64.equalDegreeFactorization(u32(field, "field"), u32(d, "d"), list(f, "f")),
      out,
    ),
  );
}
/** Factor a polynomial over a prime field. @customfunction FACTOR @param field Prime modulus, integer 2..4294967295. @param f Nonzero coefficients, lowest first, degree <=64, integers 0..field-1; distinct/equal degree require square-free f. @param out Capacity range of u32 entries; room for the result. @returns Rows: multiplicity (degree label for distinct-degree), len, coeffs (JSON array, lowest first). */
export function factor(field: number, f: Range, out: Range): Cell[][] {
  return call(() => factors(engine().f64.factor(u32(field, "field"), list(f, "f")), out));
}
/** Count linear code messages by codeword weight. @customfunction WEIGHT_DISTRIBUTION @param field Prime modulus, integer 2..4294967295. @param n Length in symbols, integer 1..64. @param k Dimension, integer 1..n; field^k <= 2^24. @param generator Exactly k*n symbols, row by row, integers 0..field-1. @param out Capacity range of u32 entries; room for the result. @returns Column of n+1 counts, weight 0 first; digit text above 2^53-1. */
export function weight_distribution(
  field: number,
  n: number,
  k: number,
  generator: Range,
  out: Range,
): Cell[][] {
  return call(() =>
    counts(
      engine().f64.weightDistribution(
        u32(field, "field"),
        u32(n, "n"),
        u32(k, "k"),
        list(generator, "generator"),
      ),
      out,
    ),
  );
}
/** Evaluate a q-ary Krawtchouk polynomial. @customfunction KRAWTCHOUK @param q Alphabet size, integer 2..4294967295. @param n Length in symbols, integer 0..64. @param j Polynomial degree, integer 0..n. @param x Weight, integer 0..n. @returns Signed integer i128; digit text outside the exact number range. */
export function krawtchouk(q: number, n: number, j: number, x: number): Cell {
  return call(() =>
    cell(engine().f64.krawtchouk(u32(q, "q"), u32(n, "n"), u32(j, "j"), u32(x, "x"))),
  );
}
/** Transform a code weight distribution to its dual. @customfunction MACWILLIAMS @param q Alphabet size, integer 2..4294967295. @param n Length in symbols, integer 0..64. @param k Code dimension, u32; distribution sums to q^k. @param a Exactly n+1 u64 counts, weight 0 first; digit text above 2^53-1. @param out Capacity range of u32 entries; room for the result. @returns Column of n+1 u64 counts; digit text above 2^53-1. */
export function macwilliams(q: number, n: number, k: number, a: Cell[][], out: Range): Cell[][] {
  return call(() =>
    counts(
      engine().f64.macwilliams(
        u32(q, "q"),
        u32(n, "n"),
        u32(k, "k"),
        a.flat().map((v): bigint => u64(v, "a")),
      ),
      out,
    ),
  );
}

/** Transform coefficients with the number-theoretic transform. @customfunction NTT @param field Prime modulus, integer 2..4294967295. @param root Primitive root of unity of order equal to the length, integer 0..field-1. @param data Values, power-of-two count, integers 0..field-1. @returns Column of transformed values, integers 0..field-1. */
export function ntt(field: number, root: number, data: Range): Range {
  return call(() =>
    col(
      engine().f64.ntt(u32(field, "field"), u32(root, "root"), list(data, "data")),
      list(data, "data").length,
    ),
  );
}
/** Invert the number-theoretic transform. @customfunction INTT @param field Prime modulus, integer 2..4294967295. @param root Primitive root of unity of order equal to the length, integer 0..field-1. @param data Values, power-of-two count, integers 0..field-1. @returns Column of restored values, integers 0..field-1. */
export function intt(field: number, root: number, data: Range): Range {
  return call(() =>
    col(
      engine().f64.intt(u32(field, "field"), u32(root, "root"), list(data, "data")),
      list(data, "data").length,
    ),
  );
}
/** Convolve two sequences exactly modulo a prime. @customfunction CONVOLVE_MOD @param field Prime modulus, integer 2..4294967295. @param a Values, integers 0..field-1. @param b Values, integers 0..field-1. @returns Column of the full convolution, integers 0..field-1. */
export function convolve_mod(field: number, a: Range, b: Range): Range {
  return call(() => {
    const result = engine().f64.convolveMod(u32(field, "field"), list(a, "a"), list(b, "b"));
    return col(result, result.length);
  });
}

/** Find a primitive root of unity for the number-theoretic transform. @customfunction NTT_ROOT @param field Prime modulus, integer 2..4294967295. @param n Transform length, a power of two that divides field-1. @returns Integer root of unity of order n, 0..field-1. */
export function ntt_root(field: number, n: number): number {
  return call(() => engine().f64.nttRoot(u32(field, "field"), u32(n, "n")));
}
/** Convolve two equal-length sequences cyclically modulo a prime. @customfunction CONVOLVE_CYCLIC_MOD @param field Prime modulus, integer 2..4294967295. @param a Values, power-of-two count dividing field-1, integers 0..field-1. @param b Values, same count as a, integers 0..field-1. @returns Column of the cyclic convolution, same count as a, integers 0..field-1. */
export function convolve_cyclic_mod(field: number, a: Range, b: Range): Range {
  return call(() => {
    const result = engine().f64.convolveCyclicMod(u32(field, "field"), list(a, "a"), list(b, "b"));
    return col(result, result.length);
  });
}
/** Add two symbols of GF(2^m). @customfunction GF2M_ADD @param m Field degree, integer 2..16. @param polynomial Field polynomial as a bit mask, integer. @param a Symbol, integer 0..2^m-1. @param b Symbol, integer 0..2^m-1. @returns Sum symbol, integer 0..2^m-1. */
export function gf2m_add(m: number, polynomial: number, a: number, b: number): number {
  return call(() =>
    engine().f64.gf2mAdd(u32(m, "m"), u32(polynomial, "polynomial"), u32(a, "a"), u32(b, "b")),
  );
}
/** Multiply two symbols of GF(2^m). @customfunction GF2M_MUL @param m Field degree, integer 2..16. @param polynomial Field polynomial as a bit mask, integer. @param a Symbol, integer 0..2^m-1. @param b Symbol, integer 0..2^m-1. @returns Product symbol, integer 0..2^m-1. */
export function gf2m_mul(m: number, polynomial: number, a: number, b: number): number {
  return call(() =>
    engine().f64.gf2mMul(u32(m, "m"), u32(polynomial, "polynomial"), u32(a, "a"), u32(b, "b")),
  );
}
/** Raise a symbol of GF(2^m) to a power. @customfunction GF2M_POW @param m Field degree, integer 2..16. @param polynomial Field polynomial as a bit mask, integer. @param a Symbol, integer 0..2^m-1. @param e Exponent, integer 0..2^64-1; digit text above 2^53-1. @returns Power symbol, integer 0..2^m-1. */
export function gf2m_pow(m: number, polynomial: number, a: number, e: Cell): number {
  return call(() =>
    engine().f64.gf2mPow(u32(m, "m"), u32(polynomial, "polynomial"), u32(a, "a"), u64(e, "e")),
  );
}
/** Invert a nonzero symbol of GF(2^m). @customfunction GF2M_INV @param m Field degree, integer 2..16. @param polynomial Field polynomial as a bit mask, integer. @param a Symbol, integer 1..2^m-1. @returns Inverse symbol, integer 1..2^m-1. */
export function gf2m_inv(m: number, polynomial: number, a: number): number {
  return call(() => engine().f64.gf2mInv(u32(m, "m"), u32(polynomial, "polynomial"), u32(a, "a")));
}
/** Make the exponent and logarithm tables of GF(2^m). @customfunction GF2M_FILL_TABLES @param m Field degree, integer 2..16. @param polynomial Field polynomial as a bit mask, integer. @returns Two columns of 2^m rows: exponent table, logarithm table, integers 0..2^m-1. */
export function gf2m_fill_tables(m: number, polynomial: number): Range {
  return call(() => {
    const result = engine().f64.gf2mFillTables(u32(m, "m"), u32(polynomial, "polynomial"));
    const rows = result.log.length;
    return Array.from({ length: rows }, (_, i): number[] => [
      result.exp[i] ?? 0,
      result.log[i] ?? 0,
    ]);
  });
}
/** Multiply two symbols of GF(2^m) by the tables of GF2M_FILL_TABLES. @customfunction GF2M_MUL_TABLES @param m Field degree, integer 2..16. @param polynomial Field polynomial as a bit mask, integer. @param exp Exponent table, 2^m integers 0..2^m-1. @param log Logarithm table, 2^m integers 0..2^m-1. @param a Symbol, integer 0..2^m-1. @param b Symbol, integer 0..2^m-1. @returns Product symbol, integer 0..2^m-1. */
export function gf2m_mul_tables(
  m: number,
  polynomial: number,
  exp: Range,
  log: Range,
  a: number,
  b: number,
): number {
  return call(() =>
    engine().f64.gf2mMulTables(
      u32(m, "m"),
      u32(polynomial, "polynomial"),
      u32(a, "a"),
      u32(b, "b"),
      list(exp, "exp"),
      list(log, "log"),
    ),
  );
}
