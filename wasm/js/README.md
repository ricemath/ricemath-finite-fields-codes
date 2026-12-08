# @ricemath/finite-fields-codes

Finite-field and coding-theory functions (prime fields, polynomials over GF(p), factorization,
Reed-Solomon, BCH, Hamming, Reed-Muller codes, code bounds) as a WebAssembly module with a small
JavaScript wrapper. The wrapper computes nothing: every value comes from the module, which is built from
the Rust crate `ricemath-finite-fields-codes`. Node 22 or later, or a browser.

## Install

```sh
npm install @ricemath/finite-fields-codes
```

## Example (Node)

```js
import { load } from "@ricemath/finite-fields-codes";

// With no argument, load() reads finite-fields-codes.wasm from the package folder.
const m = await load();
console.log(m.version);
console.log(m.f64.isPrime(97));
console.log(m.f64.polyAdd(5, [1, 0, 1], [1, 1]));
// load(bytes) also accepts the module bytes or a compiled WebAssembly.Module.
```

In a browser, `load()` fetches `finite-fields-codes.wasm` next to `finite-fields-codes.js`; the server must
send it.

## Documentation

The functions, the argument layout and the error statuses are described in
[docs/wasm.md](https://github.com/ricemath/ricemath-finite-fields-codes-rust/blob/HEAD/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option. See LICENSE-MIT, LICENSE-APACHE and NOTICE.
