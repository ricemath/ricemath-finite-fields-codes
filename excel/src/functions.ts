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
