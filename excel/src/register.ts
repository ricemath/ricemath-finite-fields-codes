import { load } from "../../wasm/js/finite-fields-codes.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import * as functions from "./functions.ts";
declare const Office: { onReady(callback: () => Promise<void>): void };
declare const CustomFunctions: {
  associate(id: string, fn: (...args: never[]) => unknown): void;
  Error: new (code: string, message: string) => Error;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};
const bindings = {
  IS_PRIME: functions.is_prime,
  DEGREE: functions.degree,
  ADD: functions.add,
  SUB: functions.sub,
  SCALE: functions.scale,
  MUL: functions.mul,
  REM: functions.rem,
  MONIC: functions.monic,
  GCD: functions.gcd,
  DERIVATIVE: functions.derivative,
  MUL_MOD: functions.mul_mod,
  POW_MOD: functions.pow_mod,
  EVAL: functions.eval,
  DIV_REM: functions.div_rem,
  BCH_GENERATOR: functions.bch_generator,
  BCH_DIMENSION: functions.bch_dimension,
  BCH_ENCODE: functions.bch_encode,
  BCH_SYNDROMES: functions.bch_syndromes,
  BCH_DECODE: functions.bch_decode,
  QR_GENERATORS: functions.qr_generators,
  CYCLIC_ENCODE: functions.cyclic_encode,
  SPHERE_VOLUME: functions.sphere_volume,
  SINGLETON_BOUND: functions.singleton_bound,
  HAMMING_BOUND: functions.hamming_bound,
  GILBERT_VARSHAMOV_BOUND: functions.gilbert_varshamov_bound,
  PLOTKIN_BOUND: functions.plotkin_bound,
  GRIESMER_LENGTH: functions.griesmer_length,
  HAMMING_ENCODE: functions.hamming_encode,
  HAMMING_SYNDROME: functions.hamming_syndrome,
  HAMMING_DECODE: functions.hamming_decode,
  EXTENDED_HAMMING_ENCODE: functions.extended_hamming_encode,
  EXTENDED_HAMMING_DECODE: functions.extended_hamming_decode,
  IS_IRREDUCIBLE: functions.is_irreducible,
  ORDER_OF_X: functions.order_of_x,
  IS_PRIMITIVE: functions.is_primitive,
  FIRST_IRREDUCIBLE: functions.first_irreducible,
  COUNT_IRREDUCIBLE: functions.count_irreducible,
  FIRST_PRIMITIVE: functions.first_primitive,
  COUNT_PRIMITIVE: functions.count_primitive,
  RM_DIMENSION: functions.rm_dimension,
  RM_GENERATOR: functions.rm_generator,
  RM_ENCODE: functions.rm_encode,
  RM_DECODE: functions.rm_decode,
  RM1_DECODE_ML: functions.rm1_decode_ml,
  RM1_DECODE_SOFT: functions.rm1_decode_soft,
  RS_GENERATOR: functions.rs_generator,
  RS_ENCODE: functions.rs_encode,
  RS_SYNDROMES: functions.rs_syndromes,
  RS_DECODE: functions.rs_decode,
  RS_DECODE_ERASURES: functions.rs_decode_erasures,
  RS2M_GENERATOR: functions.rs2m_generator,
  RS2M_ENCODE: functions.rs2m_encode,
  RS2M_SYNDROMES: functions.rs2m_syndromes,
  RS2M_DECODE: functions.rs2m_decode,
  RS2M_ENCODE_BYTES: functions.rs2m_encode_bytes,
  RS2M_SYNDROMES_BYTES: functions.rs2m_syndromes_bytes,
  RS2M_DECODE_BYTES: functions.rs2m_decode_bytes,
  SQUAREFREE_FACTORIZATION: functions.squarefree_factorization,
  DISTINCT_DEGREE_FACTORIZATION: functions.distinct_degree_factorization,
  EQUAL_DEGREE_FACTORIZATION: functions.equal_degree_factorization,
  FACTOR: functions.factor,
  WEIGHT_DISTRIBUTION: functions.weight_distribution,
  KRAWTCHOUK: functions.krawtchouk,
  MACWILLIAMS: functions.macwilliams,
  NTT: functions.ntt,
  INTT: functions.intt,
  CONVOLVE_MOD: functions.convolve_mod,
  NTT_ROOT: functions.ntt_root,
  CONVOLVE_CYCLIC_MOD: functions.convolve_cyclic_mod,
  GF2M_ADD: functions.gf2m_add,
  GF2M_MUL: functions.gf2m_mul,
  GF2M_POW: functions.gf2m_pow,
  GF2M_INV: functions.gf2m_inv,
  GF2M_FILL_TABLES: functions.gf2m_fill_tables,
  GF2M_MUL_TABLES: functions.gf2m_mul_tables,
};
Office.onReady(async (): Promise<void> => {
  const response = await fetch(new URL("./finite_fields_codes.wasm", import.meta.url));
  if (!response.ok) throw new Error(`Wasm fetch failed: ${String(response.status)}`);
  setEngine(await load(await response.arrayBuffer()));
  const codes = {
    "#NUM!": CustomFunctions.ErrorCode.invalidNumber,
    "#N/A": CustomFunctions.ErrorCode.notAvailable,
    "#VALUE!": CustomFunctions.ErrorCode.invalidValue,
  };
  setErrorFactory((code, message): Error => new CustomFunctions.Error(codes[code], message));
  for (const [id, fn] of Object.entries(bindings)) CustomFunctions.associate(id, fn);
});
