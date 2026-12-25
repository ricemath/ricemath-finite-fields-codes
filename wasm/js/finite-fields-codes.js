// JavaScript wrapper of the finite-fields-codes WebAssembly module (ES module, Node 22 and browsers).
// The wrapper computes nothing: every number comes from the module.

/** Status codes: the C kinds (low byte of a code) and the status of a call the module refuses. */
export const STATUS = Object.freeze({
  OK: 0,
  INVALID_INPUT: 1,
  BUFFER_TOO_SMALL: 2,
  NO_INVERSE: 3,
  NO_VALUE: 4,
  OVERFLOW: 5,
  DECODING_FAILURE: 6,
  NULL_POINTER: 7,
  PANIC: 8,
  UNKNOWN_ERROR: 9,
  BAD_CALL: 100,
});

/** Error of a call: the status, the kind name and the detail record of the module. */
export class FiniteFieldsCodesError extends Error {
  /**
   * @param {number} status Full status code (C code, or 100).
   * @param {string} code Kind name given by the module.
   * @param {string} input Name of the offending argument (detail field).
   * @param {string} reason Explanation (detail reason).
   */
  constructor(status, code, input, reason) {
    super(`${code} (status ${status})${input ? ` at ${input}` : ""}${reason ? `: ${reason}` : ""}`);
    this.name = "FiniteFieldsCodesError";
    this.status = status;
    this.code = code;
    this.input = input;
    this.reason = reason;
  }
}

// Layout tokens, in slot order: `name` u32 scalar, `name:q` u64 scalar (BigInt), `#name` length of a list,
// `name...` list of u32, `name...q` list of u64, `name...s` list of signed 32-bit soft samples.
// Result kinds: see `shape`.
/** @type {[string, string, string, keyof typeof shape][]} */
const TABLE = [
  ["isPrime", "is_prime", "n", "bool"],
  ["rsGenerator", "rs_generator", "field n k alpha", "list"],
  ["rsEncode", "rs_encode", "field n k alpha message...", "list"],
  ["rsSyndromes", "rs_syndromes", "field n k alpha word...", "list"],
  ["rsDecode", "rs_decode", "field n k alpha word...", "rsDecoded"],
  ["rsDecodeErasures", "rs_decode_erasures", "field n k alpha #word word... erasures...", "rsDecoded"],
  ["squarefreeFactorization", "squarefree_factorization", "field f...", "factors"],
  ["distinctDegreeFactorization", "distinct_degree_factorization", "field f...", "factors"],
  ["equalDegreeFactorization", "equal_degree_factorization", "field d f...", "factors"],
  ["factor", "factor", "field f...", "factors"],
  ["weightDistribution", "weight_distribution", "field n k generator...", "u64s"],
  ["krawtchouk", "krawtchouk", "q n j x", "i128"],
  ["macwilliams", "macwilliams", "q n k a...q", "u64s"],
  ["polyDegree", "poly_degree", "a...", "degree"],
  ["polyAdd", "poly_add", "field #a a... b...", "list"],
  ["polySub", "poly_sub", "field #a a... b...", "list"],
  ["polyMul", "poly_mul", "field #a a... b...", "list"],
  ["polyRem", "poly_rem", "field #a a... b...", "list"],
  ["polyGcd", "poly_gcd", "field #a a... b...", "list"],
  ["polyMonic", "poly_monic", "field a...", "list"],
  ["polyDerivative", "poly_derivative", "field a...", "list"],
  ["polyScale", "poly_scale", "field c a...", "list"],
  ["polyDivRem", "poly_div_rem", "field #a a... b...", "divRem"],
  ["polyEval", "poly_eval", "field x a...", "u32"],
  ["polyMulMod", "poly_mul_mod", "field #a #b a... b... m...", "list"],
  ["polyPowMod", "poly_pow_mod", "field #a e:q a... m...", "list"],
  ["bchGenerator", "bch_generator", "m prim t", "u64"],
  ["bchDimension", "bch_dimension", "m prim t", "u32"],
  ["bchEncode", "bch_encode", "m prim t message:q", "u64"],
  ["bchSyndromes", "bch_syndromes", "m prim t word:q", "list"],
  ["qrGenerators", "qr_generators", "n", "generators"],
  ["cyclicEncode", "cyclic_encode", "n g:q message:q", "u64"],
  ["bchDecode", "bch_decode", "m prim t word:q", "decoded"],
  ["sphereVolume", "sphere_volume", "q n r", "u128"],
  ["singletonBound", "singleton_bound", "q n d", "u128"],
  ["hammingBound", "hamming_bound", "q n d", "u128"],
  ["gilbertVarshamovBound", "gilbert_varshamov_bound", "q n d", "u128"],
  ["plotkinBound", "plotkin_bound", "n d", "u128"],
  ["griesmerLength", "griesmer_length", "q k d:q", "u64"],
  ["hammingEncode", "hamming_encode", "r message:q", "u64"],
  ["hammingSyndrome", "hamming_syndrome", "r word:q", "u32"],
  ["hammingDecode", "hamming_decode", "r word:q", "decoded"],
  ["extendedHammingEncode", "extended_hamming_encode", "r message:q", "u64"],
  ["extendedHammingDecode", "extended_hamming_decode", "r word:q", "decoded"],
  ["isIrreducible", "is_irreducible", "field f...", "bool"],
  ["orderOfX", "order_of_x", "field f...", "u64"],
  ["isPrimitive", "is_primitive", "field f...", "bool"],
  ["firstIrreducible", "first_irreducible", "field m", "list"],
  ["firstPrimitive", "first_primitive", "field m", "list"],
  ["countIrreducible", "count_irreducible", "field m", "u128"],
  ["countPrimitive", "count_primitive", "field m", "u64"],
  ["rmDimension", "rm_dimension", "r m", "u32"],
  ["rmGenerator", "rm_generator", "r m", "u64s"],
  ["rmEncode", "rm_encode", "r m message:q", "u64"],
  ["rmDecode", "rm_decode", "r m word:q", "decoded"],
  ["rm1DecodeMl", "rm1_decode_ml", "m word:q", "decoded"],
  ["rm1DecodeSoft", "rm1_decode_soft", "m soft...s", "decoded"],
  ["ntt", "ntt", "field root data...", "list"],
  ["intt", "intt", "field root data...", "list"],
  ["convolveMod", "convolve_mod", "field #a a... b...", "list"],
  ["nttRoot", "ntt_root", "field n", "u32"],
  ["convolveCyclicMod", "convolve_cyclic_mod", "field #a a... b...", "list"],
  ["gf2mAdd", "gf2m_add", "m polynomial a b", "u32"],
  ["gf2mMul", "gf2m_mul", "m polynomial a b", "u32"],
  ["gf2mPow", "gf2m_pow", "m polynomial a e:q", "u32"],
  ["gf2mInv", "gf2m_inv", "m polynomial a", "u32"],
  ["gf2mFillTables", "gf2m_fill_tables", "m polynomial", "tables"],
  ["gf2mMulTables", "gf2m_mul_tables", "m polynomial a b #exp exp... log...", "u32"],
  ["rs2mGenerator", "rs2m_generator", "m polynomial parity firstRoot", "list"],
  ["rs2mEncode", "rs2m_encode", "m polynomial n k firstRoot message...", "list"],
  ["rs2mSyndromes", "rs2m_syndromes", "m polynomial n k firstRoot word...", "list"],
  ["rs2mDecode", "rs2m_decode", "m polynomial n k firstRoot #word word... erasures...", "rsDecoded"],
  ["rs2mEncodeBytes", "rs2m_encode_bytes", "m polynomial n k firstRoot message...", "list"],
  ["rs2mSyndromesBytes", "rs2m_syndromes_bytes", "m polynomial n k firstRoot word...", "list"],
  ["rs2mDecodeBytes", "rs2m_decode_bytes", "m polynomial n k firstRoot #word word... erasures...", "rsDecoded"],
];

const PREFIX = "rm_finitefieldscodes_wasm_";
const DETAIL = { code: 0, field: 48, reason: 80, fieldLen: 32, reasonLen: 128 };

/**
 * @template T
 * @param {T} o
 * @returns {Readonly<T>}
 */
const freeze = (o) => Object.freeze(o);

/**
 * @typedef {object} ResultSlots
 * @property {number} n
 * @property {(i: number) => number} f
 * @property {(i: number) => bigint} u
 * @property {(i: number, count: number) => number[]} fs
 * @property {(i: number, count: number) => bigint[]} us
 */

/**
 * Read the result slots of the last call into the object of the given kind.
 * @satisfies {Record<string, (r: ResultSlots) => unknown>}
 */
const shape = {
  bool: (r) => r.f(0) !== 0,
  u32: (r) => r.f(0),
  u64: (r) => r.u(0),
  i128: (r) => BigInt.asIntN(128, (r.u(0) << 64n) | r.u(1)),
  u128: (r) => (r.u(0) << 64n) | r.u(1),
  list: (r) => freeze(r.fs(0, r.n)),
  u64s: (r) => freeze(r.us(0, r.n)),
  degree: (r) => freeze({ degree: r.f(0), found: r.f(1) !== 0 }),
  generators: (r) => freeze({ g1: r.u(0), g2: r.u(1) }),
  decoded: (r) => freeze({ codeword: r.u(0), message: r.u(1), errors: r.f(2) }),
  tables: (r) => freeze({ exp: r.fs(1, r.f(0)), log: r.fs(1 + r.f(0), r.n - 1 - r.f(0)) }),
  rsDecoded: (r) => freeze({ errors: r.f(0), codeword: r.fs(1, r.n - 1) }),
  divRem: (r) => {
    const q = r.f(0);
    return freeze({ quotient: r.fs(1, q), remainder: r.fs(1 + q, r.n - 1 - q) });
  },
  factors: (r) => {
    const out = [];
    for (let i = 0; i < r.n; ) {
      const multiplicity = r.f(i);
      const len = r.f(i + 1);
      out.push(freeze({ multiplicity, len, coeffs: r.fs(i + 2, len) }));
      i += 2 + len;
    }
    return freeze(out);
  },
};

/** @param {string} layout */
const parseLayout = (layout) =>
  layout.split(" ").map((t) => {
    if (t.startsWith("#")) return { kind: "len", name: t.slice(1) };
    const dots = t.indexOf("...");
    if (dots >= 0) return { kind: "list", name: t.slice(0, dots), type: t.slice(dots + 3) || "u" };
    const colon = t.indexOf(":");
    if (colon >= 0) return { kind: "scalar", name: t.slice(0, colon), type: "q" };
    return { kind: "scalar", name: t, type: "u" };
  });

/** File name of the module that the npm package holds next to this file (wasm/build-npm.sh copies it). */
export const WASM_FILE = "finite-fields-codes.wasm";

/**
 * Read the packaged module: node:fs in Node (fetch cannot read a file: URL there), fetch in a browser.
 * The module specifiers are variables so that a browser bundler does not try to resolve them.
 * @returns {Promise<ArrayBuffer | ArrayBufferView>}
 */
const packagedBytes = async () => {
  const url = new URL(WASM_FILE, import.meta.url);
  const proc = /** @type {{ versions?: { node?: string } } | undefined} */ (Reflect.get(globalThis, "process"));
  if (url.protocol === "file:" && proc?.versions?.node !== undefined) {
    const fsName = "node:fs/promises";
    const urlName = "node:url";
    const { readFile } = await import(fsName);
    const { fileURLToPath } = await import(urlName);
    return /** @type {ArrayBufferView} */ (await readFile(fileURLToPath(url)));
  }
  const response = await fetch(url);
  if (!response.ok) throw new Error(`cannot fetch ${url.href}: HTTP ${response.status}`);
  return response.arrayBuffer();
};

/**
 * Load the module and return the precision objects. With no argument, the module file of the package
 * (finite-fields-codes.wasm next to this file) is loaded.
 * @param {ArrayBuffer | ArrayBufferView | WebAssembly.Module} [source]
 * @returns {Promise<{version: string, exports: WebAssembly.Exports, functionNames: readonly string[], f64: object}>}
 */
export async function load(source) {
  const input = source === undefined ? await packagedBytes() : source;
  const module = input instanceof WebAssembly.Module ? input : await WebAssembly.compile(/** @type {BufferSource} */ (input));
  const instance = await WebAssembly.instantiate(module, {});
  const x = instance.exports;
  // These ABI exports take and return numeric slots; memory is the exported linear memory.
  /** @param {string} n */
  const fn = (n) => /** @type {(...args: number[]) => number} */ (x[PREFIX + n]);
  const mem = () => /** @type {WebAssembly.Memory} */ (x.memory).buffer;
  /** @param {number} ptr */
  const text = (ptr) => {
    const bytes = new Uint8Array(mem());
    let end = ptr;
    while (bytes[end] !== 0) end += 1;
    return new TextDecoder().decode(bytes.subarray(ptr, end));
  };
  const functionNames = freeze(Array.from({ length: fn("function_count")() }, (_, i) => text(fn("function_name")(i))));
  const index = new Map(functionNames.map((n, i) => [n, i]));
  /** @param {string} reason */
  const badCall = (reason, input = "") =>
    new FiniteFieldsCodesError(STATUS.BAD_CALL, text(fn("status_name")(STATUS.BAD_CALL)), input, reason);

  /**
   * Call a function by name; the views are made again after each export call because memory can grow.
   * @param {string} name
   * @param {ReturnType<typeof parseLayout>} layout
   * @param {readonly unknown[]} args
   * @param {keyof typeof shape} kind
   */
  const run = (name, layout, args, kind) => {
    const number = index.get(name);
    if (number === undefined) throw badCall("unknown function name", String(name));
    const items = layout;
    /** @type {unknown[]} */
    const values = [];
    const lengths = new Map();
    let next = 0;
    let count = 0;
    for (const it of items) {
      if (it.kind === "len") {
        count += 1;
        continue;
      }
      const v = args[next++];
      if (it.kind === "list") {
        if (!(Array.isArray(v) || ArrayBuffer.isView(v))) throw badCall("list expected", it.name);
        // Lists supplied by the ABI are arrays or typed arrays. The assertion adds no input check.
        lengths.set(it.name, /** @type {ArrayLike<unknown>} */ (v).length);
      }
      count += it.kind === "list" ? /** @type {ArrayLike<unknown>} */ (v).length : 1;
      values.push(v);
    }
    if (next !== args.length) throw badCall("wrong number of arguments");
    const ptr = fn("args")(count);
    if (ptr === 0 && count > 0) throw badCall("too many values");
    const view = new DataView(mem());
    let at = 0;
    let vi = 0;
    items.forEach((it) => {
      if (it.kind === "len") {
        view.setFloat64(ptr + 8 * at++, /** @type {number} */ (lengths.get(it.name)), true);
        return;
      }
      const v = values[vi++];
      /** @param {unknown} e */
      const put = (e) => {
        if (it.type === "q") view.setBigUint64(ptr + 8 * at++, BigInt.asUintN(64, BigInt(/** @type {string | number | bigint | boolean} */ (e))), true);
        else view.setFloat64(ptr + 8 * at++, Number(e), true);
      };
      if (it.kind === "scalar") put(v);
      else for (const e of /** @type {Iterable<unknown>} */ (v)) put(e);
    });
    const status = fn("call")(number);
    if (status !== 0) {
      const ep = fn("error_ptr")();
      const bytes = new Uint8Array(mem());
      /** @param {number} off
       * @param {number} len */
      const str = (off, len) => {
        let end = ep + off;
        while (end < ep + off + len && bytes[end] !== 0) end += 1;
        return new TextDecoder().decode(bytes.subarray(ep + off, end));
      };
      const code = new DataView(mem()).getInt32(ep + DETAIL.code, true);
      const fieldText = str(DETAIL.field, DETAIL.fieldLen);
      throw new FiniteFieldsCodesError(code, text(fn("status_name")(code)), fieldText, str(DETAIL.reason, DETAIL.reasonLen));
    }
    const rp = fn("result_ptr")();
    const rv = new DataView(mem());
    /** @type {ResultSlots} */
    const r = {
      n: fn("result_len")(),
      f: (i) => rv.getFloat64(rp + 8 * i, true),
      u: (i) => rv.getBigUint64(rp + 8 * i, true),
      fs: (i, c) => Array.from({ length: c }, (_, j) => rv.getFloat64(rp + 8 * (i + j), true)),
      us: (i, c) => Array.from({ length: c }, (_, j) => rv.getBigUint64(rp + 8 * (i + j), true)),
    };
    return shape[kind](r);
  };

  const layouts = new Map(TABLE.map(([, name, layout, kind]) => [name, { layout: parseLayout(layout), kind }]));
  const f64 = {
    /**
     * @param {string} name Function name from `functionNames`.
     * @param {readonly unknown[]} args Arguments in the order of the member.
     */
    call(name, args = []) {
      const entry = layouts.get(name);
      if (entry === undefined || !index.has(name)) throw badCall("unknown function name", String(name));
      return run(name, entry.layout, args, entry.kind);
    },
  };
  for (const [member, name] of TABLE) {
    /** @type {Record<string, unknown>} */ (f64)[member] = (/** @type {unknown[]} */ ...args) => f64.call(name, args);
  }
  return freeze({ version: text(fn("version")()), exports: x, functionNames, f64: freeze(f64) });
}
