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

import { FiniteFieldsCodesError, STATUS } from "../../wasm/js/finite-fields-codes.js";
import type { BinaryDecoded } from "../../wasm/js/finite-fields-codes.js";
type Cell = number | string;
function u64(value: Cell, name: string): bigint {
  if (
    (typeof value === "number" && !Number.isSafeInteger(value)) ||
    (typeof value === "string" && !/^\d+$/.test(value))
  ) {
    throw new FiniteFieldsCodesError(
      STATUS.INVALID_INPUT,
      "invalid_input",
      name,
      "expected exact u64",
    );
  }
  const n = BigInt(value);
  if (n < 0n || n > 18446744073709551615n) {
    throw new FiniteFieldsCodesError(STATUS.INVALID_INPUT, "invalid_input", name, "expected u64");
  }
  return n;
}
function cell(value: bigint): Cell {
  return value <= BigInt(Number.MAX_SAFE_INTEGER) ? Number(value) : String(value);
}
function decoded(value: BinaryDecoded): Cell[][] {
  return [[cell(value.codeword), cell(value.message), value.errors]];
}

/** Scale a polynomial. @customfunction SCALE @param field Prime modulus, integer 2..4294967295. @param a Coefficients, degree <=64, integers 0..field-1, lowest first. @param c Scalar integer 0..4294967295. @param out Capacity range, u32 entries, room for trimmed result. @returns Column of coefficients, integers 0..field-1. */
export function scale(field: number, a: number[][], c: number, out: number[][]): number[][] {
  return call(() =>
    column(
      engine().f64.polyScale(integer(field, "field"), integer(c, "c"), range(a, "a")),
      range(out, "out").length,
    ),
  );
}

/** Multiply polynomials. @customfunction MUL @param field Prime modulus, integer 2..4294967295. @param a Coefficients, degree <=64, integers 0..field-1, lowest first. @param b Coefficients, degree <=64, integers 0..field-1, lowest first. @param out Capacity range, u32 entries, room for trimmed result. @returns Column of coefficients, integers 0..field-1. */
export function mul(field: number, a: number[][], b: number[][], out: number[][]): number[][] {
  return call(() =>
    column(
      engine().f64.polyMul(integer(field, "field"), range(a, "a"), range(b, "b")),
      range(out, "out").length,
    ),
  );
}

/** Find a polynomial remainder. @customfunction REM @param field Prime modulus, integer 2..4294967295. @param a Coefficients, degree <=64, integers 0..field-1, lowest first. @param b Coefficients, degree <=64, integers 0..field-1, lowest first. @param out Capacity range, u32 entries, room for trimmed result. @returns Column of coefficients, integers 0..field-1. */
export function rem(field: number, a: number[][], b: number[][], out: number[][]): number[][] {
  return call(() =>
    column(
      engine().f64.polyRem(integer(field, "field"), range(a, "a"), range(b, "b")),
      range(out, "out").length,
    ),
  );
}

/** Normalize a polynomial to monic. @customfunction MONIC @param field Prime modulus, integer 2..4294967295. @param a Coefficients, degree <=64, integers 0..field-1, lowest first. @param out Capacity range, u32 entries, room for trimmed result. @returns Column of coefficients, integers 0..field-1. */
export function monic(field: number, a: number[][], out: number[][]): number[][] {
  return call(() =>
    column(
      engine().f64.polyMonic(integer(field, "field"), range(a, "a")),
      range(out, "out").length,
    ),
  );
}

/** Find the monic polynomial gcd. @customfunction GCD @param field Prime modulus, integer 2..4294967295. @param a Coefficients, degree <=64, integers 0..field-1, lowest first. @param b Coefficients, degree <=64, integers 0..field-1, lowest first. @param out Capacity range, u32 entries, room for trimmed result. @returns Column of coefficients, integers 0..field-1. */
export function gcd(field: number, a: number[][], b: number[][], out: number[][]): number[][] {
  return call(() =>
    column(
      engine().f64.polyGcd(integer(field, "field"), range(a, "a"), range(b, "b")),
      range(out, "out").length,
    ),
  );
}

/** Differentiate a polynomial. @customfunction DERIVATIVE @param field Prime modulus, integer 2..4294967295. @param a Coefficients, degree <=64, integers 0..field-1, lowest first. @param out Capacity range, u32 entries, room for trimmed result. @returns Column of coefficients, integers 0..field-1. */
export function derivative(field: number, a: number[][], out: number[][]): number[][] {
  return call(() =>
    column(
      engine().f64.polyDerivative(integer(field, "field"), range(a, "a")),
      range(out, "out").length,
    ),
  );
}

/** Multiply modulo a nonzero polynomial. @customfunction MUL_MOD @param field Prime modulus, integer 2..4294967295. @param a Coefficients, degree <=64, integers 0..field-1, lowest first. @param b Coefficients, degree <=64, integers 0..field-1, lowest first. @param m Modulus coefficients, nonzero, degree <=64, integers 0..field-1. @param out Capacity range, u32 entries, room for trimmed result. @returns Column of coefficients, integers 0..field-1. */
export function mul_mod(
  field: number,
  a: number[][],
  b: number[][],
  m: number[][],
  out: number[][],
): number[][] {
  return call(() =>
    column(
      engine().f64.polyMulMod(integer(field, "field"), range(a, "a"), range(b, "b"), range(m, "m")),
      range(out, "out").length,
    ),
  );
}

/** Raise a polynomial modulo a nonzero polynomial. @customfunction POW_MOD @param field Prime modulus, integer 2..4294967295. @param a Coefficients, degree <=64, integers 0..field-1, lowest first. @param e Exponent 0..18446744073709551615; digit text above 2^53-1. @param m Modulus coefficients, nonzero, degree <=64, integers 0..field-1. @param out Capacity range, u32 entries, room for trimmed result. @returns Column of coefficients, integers 0..field-1. */
export function pow_mod(
  field: number,
  a: number[][],
  e: Cell,
  m: number[][],
  out: number[][],
): number[][] {
  return call(() =>
    column(
      engine().f64.polyPowMod(integer(field, "field"), u64(e, "e"), range(a, "a"), range(m, "m")),
      range(out, "out").length,
    ),
  );
}

/** Evaluate a polynomial. @customfunction EVAL @param field Prime modulus, integer 2..4294967295. @param a Coefficients, degree <=64, integers 0..field-1, lowest first. @param x Field element, integer 0..4294967295. @returns Field element, integer 0..field-1. */
function polynomial_eval(field: number, a: number[][], x: number): number {
  return call(() => engine().f64.polyEval(integer(field, "field"), integer(x, "x"), range(a, "a")));
}

/** Divide polynomials. @customfunction DIV_REM @param field Prime modulus, integer 2..4294967295. @param a Coefficients, degree <=64, integers 0..field-1, lowest first. @param b Coefficients, degree <=64, integers 0..field-1, lowest first. @param q Quotient capacity range, u32 entries. @param r Remainder capacity range, u32 entries. @returns One row: quotient, remainder, each a JSON coefficient list. */
export function div_rem(
  field: number,
  a: number[][],
  b: number[][],
  q: number[][],
  r: number[][],
): string[][] {
  return call(() => {
    const v = engine().f64.polyDivRem(integer(field, "field"), range(a, "a"), range(b, "b"));
    column(v.quotient, range(q, "q").length);
    column(v.remainder, range(r, "r").length);
    return [[JSON.stringify(v.quotient), JSON.stringify(v.remainder)]];
  });
}

/** Construct a BCH generator. @customfunction BCH_GENERATOR @param m Extension degree, integer 2..6; n=2^m-1 bits. @param prim Primitive polynomial mask, degree m, leading bit included. @param t Correctable bit count, integer >=1, generator degree <n. @returns Integer bit mask; digit text above 2^53-1. */
export function bch_generator(m: number, prim: number, t: number): Cell {
  return call(() =>
    cell(engine().f64.bchGenerator(integer(m, "m"), integer(prim, "prim"), integer(t, "t"))),
  );
}

/** Find BCH message length. @customfunction BCH_DIMENSION @param m Extension degree, integer 2..6; n=2^m-1 bits. @param prim Primitive polynomial mask, degree m, leading bit included. @param t Correctable bit count, integer >=1, generator degree <n. @returns Message length in bits. */
export function bch_dimension(m: number, prim: number, t: number): number {
  return call(() =>
    engine().f64.bchDimension(integer(m, "m"), integer(prim, "prim"), integer(t, "t")),
  );
}

/** Encode BCH message bits. @customfunction BCH_ENCODE @param m Extension degree, integer 2..6; n=2^m-1 bits. @param prim Primitive polynomial mask, degree m, leading bit included. @param t Correctable bit count, integer >=1, generator degree <n. @param message Message bits, 0..2^k-1; digit text above 2^53-1. @returns Integer bit mask; digit text above 2^53-1. */
export function bch_encode(m: number, prim: number, t: number, message: Cell): Cell {
  return call(() =>
    cell(
      engine().f64.bchEncode(
        integer(m, "m"),
        integer(prim, "prim"),
        integer(t, "t"),
        u64(message, "message"),
      ),
    ),
  );
}

/** Find BCH syndromes. @customfunction BCH_SYNDROMES @param m Extension degree, integer 2..6; n=2^m-1 bits. @param prim Primitive polynomial mask, degree m, leading bit included. @param t Correctable bit count, integer >=1, generator degree <n. @param word Word bits, 0..2^n-1; digit text above 2^53-1. @param out Capacity range, u32 entries, room for trimmed result. @returns Column of 2t syndromes, integers 0..2^m-1. */
export function bch_syndromes(
  m: number,
  prim: number,
  t: number,
  word: Cell,
  out: number[][],
): number[][] {
  return call(() =>
    column(
      engine().f64.bchSyndromes(
        integer(m, "m"),
        integer(prim, "prim"),
        integer(t, "t"),
        u64(word, "word"),
      ),
      range(out, "out").length,
    ),
  );
}

/** Correct up to t BCH bit errors. @customfunction BCH_DECODE @param m Extension degree, integer 2..6; n=2^m-1 bits. @param prim Primitive polynomial mask, degree m, leading bit included. @param t Correctable bit count, integer >=1, generator degree <n. @param word Word bits, 0..2^n-1; digit text above 2^53-1. @returns One row: codeword bits, message bits, corrected bit count; large masks are digit text. */
export function bch_decode(m: number, prim: number, t: number, word: Cell): Cell[][] {
  return call(() =>
    decoded(
      engine().f64.bchDecode(
        integer(m, "m"),
        integer(prim, "prim"),
        integer(t, "t"),
        u64(word, "word"),
      ),
    ),
  );
}

/** Construct quadratic-residue generators. @customfunction QR_GENERATORS @param n Prime length 7..63, congruent to 1 or 7 modulo 8. @returns One row: g1, g2, ascending generator masks; large masks are digit text. */
export function qr_generators(n: number): Cell[][] {
  return call(() => {
    const v = engine().f64.qrGenerators(integer(n, "n"));
    return [[cell(v.g1), cell(v.g2)]];
  });
}

/** Encode cyclic message bits. @customfunction CYCLIC_ENCODE @param n Code length in bits, integer 2..63. @param g Generator mask dividing x^n+1, degree 1..n-1; digit text allowed. @param message Message bits, 0..2^k-1; digit text above 2^53-1. @returns Integer bit mask; digit text above 2^53-1. */
export function cyclic_encode(n: number, g: Cell, message: Cell): Cell {
  return call(() =>
    cell(engine().f64.cyclicEncode(integer(n, "n"), u64(g, "g"), u64(message, "message"))),
  );
}

/** Sphere volume. @customfunction SPHERE_VOLUME @param q Alphabet size, integer 2..4294967295. @param n Length in symbols, integer 0..4294967295. @param r Radius in symbols, integer 0..n. @returns Exact integer count (length in symbols for Griesmer); digit text above 2^53-1. */
export function sphere_volume(q: number, n: number, r: number): Cell {
  return call(() =>
    cell(engine().f64.sphereVolume(integer(q, "q"), integer(n, "n"), integer(r, "r"))),
  );
}

/** Singleton bound. @customfunction SINGLETON_BOUND @param q Alphabet size, integer 2..4294967295. @param n Code length in symbols, integer 1..4294967295. @param d Minimum distance in symbols, integer 1..n. @returns Exact integer count (length in symbols for Griesmer); digit text above 2^53-1. */
export function singleton_bound(q: number, n: number, d: number): Cell {
  return call(() =>
    cell(engine().f64.singletonBound(integer(q, "q"), integer(n, "n"), integer(d, "d"))),
  );
}

/** Hamming bound. @customfunction HAMMING_BOUND @param q Alphabet size, integer 2..4294967295. @param n Code length in symbols, integer 1..4294967295. @param d Minimum distance in symbols, integer 1..n. @returns Exact integer count (length in symbols for Griesmer); digit text above 2^53-1. */
export function hamming_bound(q: number, n: number, d: number): Cell {
  return call(() =>
    cell(engine().f64.hammingBound(integer(q, "q"), integer(n, "n"), integer(d, "d"))),
  );
}

/** Gilbert varshamov bound. @customfunction GILBERT_VARSHAMOV_BOUND @param q Alphabet size, integer 2..4294967295. @param n Code length in symbols, integer 1..4294967295. @param d Minimum distance in symbols, integer 1..n. @returns Exact integer count (length in symbols for Griesmer); digit text above 2^53-1. */
export function gilbert_varshamov_bound(q: number, n: number, d: number): Cell {
  return call(() =>
    cell(engine().f64.gilbertVarshamovBound(integer(q, "q"), integer(n, "n"), integer(d, "d"))),
  );
}

/** Plotkin bound. @customfunction PLOTKIN_BOUND @param n Code length in symbols, integer 1..4294967295. @param d Minimum distance in symbols, integer 1..n. @returns Exact integer count (length in symbols for Griesmer); digit text above 2^53-1. */
export function plotkin_bound(n: number, d: number): Cell {
  return call(() => cell(engine().f64.plotkinBound(integer(n, "n"), integer(d, "d"))));
}

/** Griesmer length. @customfunction GRIESMER_LENGTH @param q Alphabet size, integer 2..4294967295. @param k Dimension, integer 1..4294967295. @param d Distance, integer 1..18446744073709551615; digit text allowed. @returns Exact integer count (length in symbols for Griesmer); digit text above 2^53-1. */
export function griesmer_length(q: number, k: number, d: Cell): Cell {
  return call(() =>
    cell(engine().f64.griesmerLength(integer(q, "q"), integer(k, "k"), u64(d, "d"))),
  );
}

/** Hamming encode. @customfunction HAMMING_ENCODE @param r Parity bit count, integer 2..6; n=2^r-1, k=n-r. @param message Message bits, 0..2^k-1; digit text above 2^53-1. @returns Word bit mask (extended: n+1 bits); digit text above 2^53-1. */
export function hamming_encode(r: number, message: Cell): Cell {
  return call(() => cell(engine().f64.hammingEncode(integer(r, "r"), u64(message, "message"))));
}

/** Hamming syndrome. @customfunction HAMMING_SYNDROME @param r Parity bit count, integer 2..6; n=2^r-1, k=n-r. @param word Word bits, 0..2^n-1; digit text above 2^53-1. @returns Syndrome, integer 0..n; nonzero is a 1-based bit position. */
export function hamming_syndrome(r: number, word: Cell): number {
  return call(() => engine().f64.hammingSyndrome(integer(r, "r"), u64(word, "word")));
}

/** Hamming decode. @customfunction HAMMING_DECODE @param r Parity bit count, integer 2..6; n=2^r-1, k=n-r. @param word Word bits, 0..2^n-1; digit text above 2^53-1. @returns One row: codeword bits, message bits, corrected bit count; large masks are digit text. */
export function hamming_decode(r: number, word: Cell): Cell[][] {
  return call(() => decoded(engine().f64.hammingDecode(integer(r, "r"), u64(word, "word"))));
}

/** Extended hamming encode. @customfunction EXTENDED_HAMMING_ENCODE @param r Parity bit count, integer 2..6; n=2^r-1, k=n-r. @param message Message bits, 0..2^k-1; digit text above 2^53-1. @returns Word bit mask (extended: n+1 bits); digit text above 2^53-1. */
export function extended_hamming_encode(r: number, message: Cell): Cell {
  return call(() =>
    cell(engine().f64.extendedHammingEncode(integer(r, "r"), u64(message, "message"))),
  );
}

export { polynomial_eval as eval };
