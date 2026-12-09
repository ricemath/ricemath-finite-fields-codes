# @ricemath/finite-fields-codes

This package calculates in finite fields and in coding theory. It has prime fields, polynomials over GF(p), factorization, Reed-Solomon, BCH, Hamming and Reed-Muller codes, and code bounds. Every number comes from the packaged .wasm file. The JavaScript wrapper computes nothing.

## Install

```sh
npm install @ricemath/finite-fields-codes
```

Use Node 22 or later. The package is an ES module only. It has no `require` entry.

## Example (Node)

```js
import { load } from "@ricemath/finite-fields-codes";

const m = await load();
console.log(m.f64.isPrime(97));
console.log(m.f64.polyAdd(5, [1, 0, 1], [1, 1]));
console.log(m.f64.sphereVolume(2, 7, 3));
// Expected output:
// true
// [ 1, 1, 2 ]
// 64n
```

## Example (browser)

Call `load()` with no argument. It fetches `finite-fields-codes.wasm` from the folder of `finite-fields-codes.js`. The server must send that file.

A bundler can move the .wasm file. In that case, pass the bytes or a compiled `WebAssembly.Module` to `load()`.

```js
import { load } from "@ricemath/finite-fields-codes";

const bytes = await (await fetch("/assets/finite-fields-codes.wasm")).arrayBuffer();
const m = await load(bytes);
```

## Functions

All functions are members of `m.f64`. The file `finite-fields-codes.d.ts` has the types.

| Function or group | Use |
| --- | --- |
| `call(name, args)` | Call a function by its C name. |
| `isPrime` | Test if a number is prime. |
| `poly*` (`polyDegree`, `polyAdd`, `polySub`, `polyMul`, `polyRem`, `polyGcd`, `polyMonic`, `polyDerivative`, `polyScale`, `polyDivRem`, `polyEval`, `polyMulMod`, `polyPowMod`) | Polynomial arithmetic over GF(p). |
| `squarefreeFactorization`, `distinctDegreeFactorization`, `equalDegreeFactorization`, `factor` | Factor a polynomial over GF(p). |
| `isIrreducible`, `isPrimitive`, `orderOfX`, `firstIrreducible`, `firstPrimitive`, `countIrreducible`, `countPrimitive` | Irreducible and primitive polynomials. |
| `rsGenerator`, `rsEncode`, `rsSyndromes`, `rsDecode`, `rsDecodeErasures` | Reed-Solomon codes. |
| `bchGenerator`, `bchDimension`, `bchEncode`, `bchSyndromes`, `bchDecode` | Binary BCH codes. |
| `qrGenerators`, `cyclicEncode` | Quadratic-residue and cyclic codes. |
| `hammingEncode`, `hammingSyndrome`, `hammingDecode`, `extendedHammingEncode`, `extendedHammingDecode` | Hamming codes. |
| `rmDimension`, `rmGenerator`, `rmEncode`, `rmDecode`, `rm1DecodeMl`, `rm1DecodeSoft` | Reed-Muller codes. |
| `weightDistribution`, `krawtchouk`, `macwilliams` | Weight distribution and MacWilliams transform. |
| `sphereVolume`, `singletonBound`, `hammingBound`, `gilbertVarshamovBound`, `plotkinBound`, `griesmerLength` | Code bounds. |

## Errors

A core error throws `FiniteFieldsCodesError`. It has four members: `status`, `code`, `input` and `reason`. `status` is the full number. `code` is the name of the error kind. `input` names the bad input. `reason` tells why.

`STATUS` has these values: `OK` 0, `INVALID_INPUT` 1, `BUFFER_TOO_SMALL` 2, `NO_INVERSE` 3, `NO_VALUE` 4, `OVERFLOW` 5, `DECODING_FAILURE` 6, `NULL_POINTER` 7, `PANIC` 8, `UNKNOWN_ERROR` 9 and `BAD_CALL` 100. An unknown function name gives status 100 and makes no call.

## Numbers and accuracy

Polynomial coefficients, field sizes and other `u32` values are JavaScript numbers. `u64` arguments take a `BigInt` or a number. `u64` results are `BigInt` values. Every value is an exact integer. There is no float type.

The module gives the same bits as the native Rust build. The repository replays its fixture rows through the module and compares the bits. The fixtures show agreement on these cases. They are not a proof for all inputs.

## Documentation

Read the full description at https://github.com/ricemath/ricemath-finite-fields-codes/blob/HEAD/docs/wasm.md

## Licence

MIT OR Apache-2.0, at your option. See LICENSE-MIT, LICENSE-APACHE and NOTICE in the package.
