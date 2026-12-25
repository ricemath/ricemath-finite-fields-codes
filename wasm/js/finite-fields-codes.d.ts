// Declarations of finite-fields-codes.js (hand-written).

export const STATUS: Readonly<{
  OK: 0;
  INVALID_INPUT: 1;
  BUFFER_TOO_SMALL: 2;
  NO_INVERSE: 3;
  NO_VALUE: 4;
  OVERFLOW: 5;
  DECODING_FAILURE: 6;
  NULL_POINTER: 7;
  PANIC: 8;
  UNKNOWN_ERROR: 9;
  BAD_CALL: 100;
}>;

export class FiniteFieldsCodesError extends Error {
  constructor(status: number, code: string, input: string, reason: string);
  readonly status: number;
  readonly code: string;
  readonly input: string;
  readonly reason: string;
}

export type U64 = bigint | number;
export type Poly = readonly number[];
export type Words = readonly bigint[];
export type Degree = Readonly<{ degree: number; found: boolean }>;
export type Generators = Readonly<{ g1: bigint; g2: bigint }>;
export type BinaryDecoded = Readonly<{ codeword: bigint; message: bigint; errors: number }>;
export type RsDecoded = Readonly<{ errors: number; codeword: Poly }>;
export type Gf2mTables = Readonly<{ exp: Poly; log: Poly }>;
export type DivRem = Readonly<{ quotient: Poly; remainder: Poly }>;
export type FactorEntry = Readonly<{ multiplicity: number; len: number; coeffs: Poly }>;

export interface Functions {
  call(name: string, args?: readonly unknown[]): unknown;
  isPrime(n: number): boolean;
  rsGenerator(field: number, n: number, k: number, alpha: number): Poly;
  rsEncode(field: number, n: number, k: number, alpha: number, message: ArrayLike<number>): Poly;
  rsSyndromes(field: number, n: number, k: number, alpha: number, word: ArrayLike<number>): Poly;
  rsDecode(field: number, n: number, k: number, alpha: number, word: ArrayLike<number>): RsDecoded;
  rsDecodeErasures(field: number, n: number, k: number, alpha: number, word: ArrayLike<number>, erasures: ArrayLike<number>): RsDecoded;
  squarefreeFactorization(field: number, f: ArrayLike<number>): readonly FactorEntry[];
  distinctDegreeFactorization(field: number, f: ArrayLike<number>): readonly FactorEntry[];
  equalDegreeFactorization(field: number, d: number, f: ArrayLike<number>): readonly FactorEntry[];
  factor(field: number, f: ArrayLike<number>): readonly FactorEntry[];
  weightDistribution(field: number, n: number, k: number, generator: ArrayLike<number>): Words;
  krawtchouk(q: number, n: number, j: number, x: number): bigint;
  macwilliams(q: number, n: number, k: number, a: ArrayLike<U64>): Words;
  polyDegree(a: ArrayLike<number>): Degree;
  polyAdd(field: number, a: ArrayLike<number>, b: ArrayLike<number>): Poly;
  polySub(field: number, a: ArrayLike<number>, b: ArrayLike<number>): Poly;
  polyMul(field: number, a: ArrayLike<number>, b: ArrayLike<number>): Poly;
  polyRem(field: number, a: ArrayLike<number>, b: ArrayLike<number>): Poly;
  polyGcd(field: number, a: ArrayLike<number>, b: ArrayLike<number>): Poly;
  polyMonic(field: number, a: ArrayLike<number>): Poly;
  polyDerivative(field: number, a: ArrayLike<number>): Poly;
  polyScale(field: number, c: number, a: ArrayLike<number>): Poly;
  polyDivRem(field: number, a: ArrayLike<number>, b: ArrayLike<number>): DivRem;
  polyEval(field: number, x: number, a: ArrayLike<number>): number;
  polyMulMod(field: number, a: ArrayLike<number>, b: ArrayLike<number>, m: ArrayLike<number>): Poly;
  polyPowMod(field: number, e: U64, a: ArrayLike<number>, m: ArrayLike<number>): Poly;
  bchGenerator(m: number, prim: number, t: number): bigint;
  bchDimension(m: number, prim: number, t: number): number;
  bchEncode(m: number, prim: number, t: number, message: U64): bigint;
  bchSyndromes(m: number, prim: number, t: number, word: U64): Poly;
  qrGenerators(n: number): Generators;
  cyclicEncode(n: number, g: U64, message: U64): bigint;
  bchDecode(m: number, prim: number, t: number, word: U64): BinaryDecoded;
  sphereVolume(q: number, n: number, r: number): bigint;
  singletonBound(q: number, n: number, d: number): bigint;
  hammingBound(q: number, n: number, d: number): bigint;
  gilbertVarshamovBound(q: number, n: number, d: number): bigint;
  plotkinBound(n: number, d: number): bigint;
  griesmerLength(q: number, k: number, d: U64): bigint;
  hammingEncode(r: number, message: U64): bigint;
  hammingSyndrome(r: number, word: U64): number;
  hammingDecode(r: number, word: U64): BinaryDecoded;
  extendedHammingEncode(r: number, message: U64): bigint;
  extendedHammingDecode(r: number, word: U64): BinaryDecoded;
  isIrreducible(field: number, f: ArrayLike<number>): boolean;
  orderOfX(field: number, f: ArrayLike<number>): bigint;
  isPrimitive(field: number, f: ArrayLike<number>): boolean;
  firstIrreducible(field: number, m: number): Poly;
  firstPrimitive(field: number, m: number): Poly;
  countIrreducible(field: number, m: number): bigint;
  countPrimitive(field: number, m: number): bigint;
  rmDimension(r: number, m: number): number;
  rmGenerator(r: number, m: number): Words;
  rmEncode(r: number, m: number, message: U64): bigint;
  rmDecode(r: number, m: number, word: U64): BinaryDecoded;
  rm1DecodeMl(m: number, word: U64): BinaryDecoded;
  rm1DecodeSoft(m: number, soft: ArrayLike<number>): BinaryDecoded;
  ntt(field: number, root: number, data: ArrayLike<number>): Poly;
  intt(field: number, root: number, data: ArrayLike<number>): Poly;
  convolveMod(field: number, a: ArrayLike<number>, b: ArrayLike<number>): Poly;
  nttRoot(field: number, n: number): number;
  convolveCyclicMod(field: number, a: ArrayLike<number>, b: ArrayLike<number>): Poly;
  gf2mAdd(m: number, polynomial: number, a: number, b: number): number;
  gf2mMul(m: number, polynomial: number, a: number, b: number): number;
  gf2mPow(m: number, polynomial: number, a: number, e: U64): number;
  gf2mInv(m: number, polynomial: number, a: number): number;
  gf2mFillTables(m: number, polynomial: number): Gf2mTables;
  gf2mMulTables(m: number, polynomial: number, a: number, b: number, exp: ArrayLike<number>, log: ArrayLike<number>): number;
  rs2mGenerator(m: number, polynomial: number, parity: number, firstRoot: number): Poly;
  rs2mEncode(m: number, polynomial: number, n: number, k: number, firstRoot: number, message: ArrayLike<number>): Poly;
  rs2mSyndromes(m: number, polynomial: number, n: number, k: number, firstRoot: number, word: ArrayLike<number>): Poly;
  rs2mDecode(m: number, polynomial: number, n: number, k: number, firstRoot: number, word: ArrayLike<number>, erasures: ArrayLike<number>): RsDecoded;
  rs2mEncodeBytes(m: number, polynomial: number, n: number, k: number, firstRoot: number, message: ArrayLike<number>): Poly;
  rs2mSyndromesBytes(m: number, polynomial: number, n: number, k: number, firstRoot: number, word: ArrayLike<number>): Poly;
  rs2mDecodeBytes(m: number, polynomial: number, n: number, k: number, firstRoot: number, word: ArrayLike<number>, erasures: ArrayLike<number>): RsDecoded;
}

export interface Module {
  readonly version: string;
  readonly exports: WebAssembly.Exports;
  readonly functionNames: readonly string[];
  readonly f64: Functions;
}

/** File name of the module packaged next to finite-fields-codes.js. */
export const WASM_FILE: "finite-fields-codes.wasm";

/** With no argument, loads the packaged finite-fields-codes.wasm next to finite-fields-codes.js. */
export function load(source?: ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<Module>;
