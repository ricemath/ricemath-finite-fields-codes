package com.ricemath.finitefieldscodes;

import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.MemorySegment;
import static java.lang.foreign.ValueLayout.*;

/** Exact finite fields and small error-correcting codes through the C ABI. */
public final class FiniteFieldsCodes {
    private FiniteFieldsCodes() { }
    /** Copied C result; integer fields retain their unsigned bit patterns.
     * @param lo lo result value
     * @param hi hi result value
     */
    public record U128(long lo, long hi) { }
    /** Copied C result; integer fields retain their unsigned bit patterns.
     * @param lo lo result value
     * @param hi hi result value
     */
    public record I128(long lo, long hi) { }
    /** Copied C result; integer fields retain their unsigned bit patterns.
     * @param g1 g1 result value
     * @param g2 g2 result value
     */
    public record QrGenerators(long g1, long g2) { }
    /** Copied C result; integer fields retain their unsigned bit patterns.
     * @param codeword codeword result value
     * @param message message result value
     * @param errors errors result value
     */
    public record BinaryDecoded(long codeword, long message, int errors) { }
    /** Copied C result; integer fields retain their unsigned bit patterns.
     * @param multiplicity multiplicity result value
     * @param coeffs coeffs result value
     */
    public record Factor(int multiplicity, int[] coeffs) { }
    /** Copied C result; integer fields retain their unsigned bit patterns.
     * @param quotient quotient result value
     * @param remainder remainder result value
     */
    public record DivRem(int[] quotient, int[] remainder) { }
    /** Copied C result; integer fields retain their unsigned bit patterns.
     * @param symbols symbols result value
     * @param errors errors result value
     */
    public record DecodedSymbols(int[] symbols, long errors) { }
    /** Copied C result of a byte decode.
     * @param bytes corrected word
     * @param errors count of corrected symbols
     */
    public record DecodedBytes(byte[] bytes, long errors) { }
    /** Copied C result; integer fields retain their unsigned bit patterns.
     * @param value value result value
     * @param found found result value
     */
    public record Degree(long value, boolean found) { }

    /** Test primality of an unsigned 32-bit integer; out is 0 or 1 (dimensionless).
     * @param n integer value (counts and bit masks are dimensionless)
     * @return int result copied to Java
     */
    public static int isPrime(int n) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("is_prime", FunctionDescriptor.of(JAVA_INT, JAVA_INT, ADDRESS, ADDRESS), n, out, detail);
            Native.check(result, detail);
            return out.get(JAVA_INT, 0);
        }
    }

    /** RS generator coefficients, lowest first; out_len is their count.
     * @param field integer value (counts and bit masks are dimensionless)
     * @param n integer value (counts and bit masks are dimensionless)
     * @param k integer value (counts and bit masks are dimensionless)
     * @param alpha integer value (counts and bit masks are dimensionless)
     * @return int[] result copied to Java
     */
    public static int[] rsGenerator(int field, long n, long k, int alpha) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(516, 8);
            MemorySegment out_len = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("rs_generator", FunctionDescriptor.of(JAVA_INT, JAVA_INT, JAVA_LONG, JAVA_LONG, JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS), field, n, k, alpha, out, 129L, out_len, detail);
            Native.check(result, detail);
            return out.asSlice(0, (out_len.get(JAVA_LONG, 0)) * 4).toArray(JAVA_INT);
        }
    }

    /** rs_encode: writes symbols and zeros the remaining capacity.
     * @param field integer value (counts and bit masks are dimensionless)
     * @param n integer value (counts and bit masks are dimensionless)
     * @param k integer value (counts and bit masks are dimensionless)
     * @param alpha integer value (counts and bit masks are dimensionless)
     * @param message raw integer values; lowest coefficient first for polynomials
     * @return int[] result copied to Java
     */
    public static int[] rsEncode(int field, long n, long k, int alpha, int[] message) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment messageBuffer = Native.ints(arena, message);
            MemorySegment out = arena.allocate(516, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("rs_encode", FunctionDescriptor.of(JAVA_INT, JAVA_INT, JAVA_LONG, JAVA_LONG, JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS), field, n, k, alpha, messageBuffer, (long) message.length, out, 129L, detail);
            Native.check(result, detail);
            return out.asSlice(0, (n) * 4).toArray(JAVA_INT);
        }
    }

    /** rs_syndromes: writes symbols and zeros the remaining capacity.
     * @param field integer value (counts and bit masks are dimensionless)
     * @param n integer value (counts and bit masks are dimensionless)
     * @param k integer value (counts and bit masks are dimensionless)
     * @param alpha integer value (counts and bit masks are dimensionless)
     * @param word raw integer values; lowest coefficient first for polynomials
     * @return int[] result copied to Java
     */
    public static int[] rsSyndromes(int field, long n, long k, int alpha, int[] word) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment wordBuffer = Native.ints(arena, word);
            MemorySegment out = arena.allocate(516, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("rs_syndromes", FunctionDescriptor.of(JAVA_INT, JAVA_INT, JAVA_LONG, JAVA_LONG, JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS), field, n, k, alpha, wordBuffer, (long) word.length, out, 129L, detail);
            Native.check(result, detail);
            return out.asSlice(0, (n - k) * 4).toArray(JAVA_INT);
        }
    }

    /** rs_decode: writes symbols and zeros the remaining capacity; out_errors counts corrected symbols.
     * @param field integer value (counts and bit masks are dimensionless)
     * @param n integer value (counts and bit masks are dimensionless)
     * @param k integer value (counts and bit masks are dimensionless)
     * @param alpha integer value (counts and bit masks are dimensionless)
     * @param word raw integer values; lowest coefficient first for polynomials
     * @return DecodedSymbols result copied to Java
     */
    public static DecodedSymbols rsDecode(int field, long n, long k, int alpha, int[] word) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment wordBuffer = Native.ints(arena, word);
            MemorySegment out = arena.allocate(516, 8);
            MemorySegment out_errors = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("rs_decode", FunctionDescriptor.of(JAVA_INT, JAVA_INT, JAVA_LONG, JAVA_LONG, JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS), field, n, k, alpha, wordBuffer, (long) word.length, out, 129L, out_errors, detail);
            Native.check(result, detail);
            return new DecodedSymbols(out.asSlice(0, (n) * 4).toArray(JAVA_INT), out_errors.get(JAVA_LONG, 0));
        }
    }

    /** rs_decode_erasures: writes symbols and zeros the remaining capacity; out_errors counts corrected symbols.
     * @param field integer value (counts and bit masks are dimensionless)
     * @param n integer value (counts and bit masks are dimensionless)
     * @param k integer value (counts and bit masks are dimensionless)
     * @param alpha integer value (counts and bit masks are dimensionless)
     * @param word raw integer values; lowest coefficient first for polynomials
     * @param erasures raw integer values; lowest coefficient first for polynomials
     * @return DecodedSymbols result copied to Java
     */
    public static DecodedSymbols rsDecodeErasures(int field, long n, long k, int alpha, int[] word, long[] erasures) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment wordBuffer = Native.ints(arena, word);
            MemorySegment erasuresBuffer = Native.longs(arena, erasures);
            MemorySegment out = arena.allocate(516, 8);
            MemorySegment out_errors = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("rs_decode_erasures", FunctionDescriptor.of(JAVA_INT, JAVA_INT, JAVA_LONG, JAVA_LONG, JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS), field, n, k, alpha, wordBuffer, (long) word.length, erasuresBuffer, (long) erasures.length, out, 129L, out_errors, detail);
            Native.check(result, detail);
            return new DecodedSymbols(out.asSlice(0, (n) * 4).toArray(JAVA_INT), out_errors.get(JAVA_LONG, 0));
        }
    }

    /** squarefree_factorization: writes padded factor entries; out_len counts entries.
     * @param field integer value (counts and bit masks are dimensionless)
     * @param f raw integer values; lowest coefficient first for polynomials
     * @return Factor[] result copied to Java
     */
    public static Factor[] squarefreeFactorization(int field, int[] f) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment fBuffer = Native.ints(arena, f);
            MemorySegment out = arena.allocate(17920, 8);
            MemorySegment out_len = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("squarefree_factorization", FunctionDescriptor.of(JAVA_INT, JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS), field, fBuffer, (long) f.length, out, 64L, out_len, detail);
            Native.check(result, detail);
            return factors(out, out_len.get(JAVA_LONG, 0));
        }
    }

    /** distinct_degree_factorization: writes padded factor entries; out_len counts entries.
     * @param field integer value (counts and bit masks are dimensionless)
     * @param f raw integer values; lowest coefficient first for polynomials
     * @return Factor[] result copied to Java
     */
    public static Factor[] distinctDegreeFactorization(int field, int[] f) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment fBuffer = Native.ints(arena, f);
            MemorySegment out = arena.allocate(17920, 8);
            MemorySegment out_len = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("distinct_degree_factorization", FunctionDescriptor.of(JAVA_INT, JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS), field, fBuffer, (long) f.length, out, 64L, out_len, detail);
            Native.check(result, detail);
            return factors(out, out_len.get(JAVA_LONG, 0));
        }
    }

    /** equal_degree_factorization: writes padded factor entries; out_len counts entries.
     * @param field integer value (counts and bit masks are dimensionless)
     * @param f raw integer values; lowest coefficient first for polynomials
     * @param d integer value (counts and bit masks are dimensionless)
     * @return Factor[] result copied to Java
     */
    public static Factor[] equalDegreeFactorization(int field, int[] f, long d) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment fBuffer = Native.ints(arena, f);
            MemorySegment out = arena.allocate(17920, 8);
            MemorySegment out_len = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("equal_degree_factorization", FunctionDescriptor.of(JAVA_INT, JAVA_INT, ADDRESS, JAVA_LONG, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS), field, fBuffer, (long) f.length, d, out, 64L, out_len, detail);
            Native.check(result, detail);
            return factors(out, out_len.get(JAVA_LONG, 0));
        }
    }

    /** factor: writes padded factor entries; out_len counts entries.
     * @param field integer value (counts and bit masks are dimensionless)
     * @param f raw integer values; lowest coefficient first for polynomials
     * @return Factor[] result copied to Java
     */
    public static Factor[] factor(int field, int[] f) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment fBuffer = Native.ints(arena, f);
            MemorySegment out = arena.allocate(17920, 8);
            MemorySegment out_len = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("factor", FunctionDescriptor.of(JAVA_INT, JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS), field, fBuffer, (long) f.length, out, 64L, out_len, detail);
            Native.check(result, detail);
            return factors(out, out_len.get(JAVA_LONG, 0));
        }
    }

    /** Weight distribution; writes n+1 counts and zeros remaining capacity.
     * @param field integer value (counts and bit masks are dimensionless)
     * @param n integer value (counts and bit masks are dimensionless)
     * @param k integer value (counts and bit masks are dimensionless)
     * @param generator raw integer values; lowest coefficient first for polynomials
     * @return long[] result copied to Java
     */
    public static long[] weightDistribution(int field, long n, long k, int[] generator) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment generatorBuffer = Native.ints(arena, generator);
            MemorySegment out = arena.allocate(1032, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("weight_distribution", FunctionDescriptor.of(JAVA_INT, JAVA_INT, JAVA_LONG, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS), field, n, k, generatorBuffer, (long) generator.length, out, 129L, detail);
            Native.check(result, detail);
            return out.asSlice(0, (n + 1) * 8).toArray(JAVA_LONG);
        }
    }

    /** Krawtchouk value in signed high and unsigned low halves.
     * @param q integer value (counts and bit masks are dimensionless)
     * @param n integer value (counts and bit masks are dimensionless)
     * @param j integer value (counts and bit masks are dimensionless)
     * @param x integer value (counts and bit masks are dimensionless)
     * @return I128 result copied to Java
     */
    public static I128 krawtchouk(int q, int n, int j, int x) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("krawtchouk", FunctionDescriptor.of(JAVA_INT, JAVA_INT, JAVA_INT, JAVA_INT, JAVA_INT, ADDRESS, ADDRESS), q, n, j, x, out, detail);
            Native.check(result, detail);
            return new I128(out.get(JAVA_LONG, 0), out.get(JAVA_LONG, 8));
        }
    }

    /** Dual weight distribution; writes n+1 counts and zeros remaining capacity.
     * @param q integer value (counts and bit masks are dimensionless)
     * @param n integer value (counts and bit masks are dimensionless)
     * @param k integer value (counts and bit masks are dimensionless)
     * @param a raw integer values; lowest coefficient first for polynomials
     * @return long[] result copied to Java
     */
    public static long[] macwilliams(int q, long n, int k, long[] a) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment aBuffer = Native.longs(arena, a);
            MemorySegment out = arena.allocate(1032, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("macwilliams", FunctionDescriptor.of(JAVA_INT, JAVA_INT, JAVA_LONG, JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS), q, n, k, aBuffer, (long) a.length, out, 129L, detail);
            Native.check(result, detail);
            return out.asSlice(0, (n + 1) * 8).toArray(JAVA_LONG);
        }
    }

    /** Degree of a polynomial; found is 0 for the zero polynomial (dimensionless).
     * @param a raw integer values; lowest coefficient first for polynomials
     * @return Degree result copied to Java
     */
    public static Degree polyDegree(int[] a) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment aBuffer = Native.ints(arena, a);
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment found = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("poly_degree", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS, ADDRESS), aBuffer, (long) a.length, out, found, detail);
            Native.check(result, detail);
            return new Degree(out.get(JAVA_LONG, 0), found.get(JAVA_INT, 0) != 0);
        }
    }

    /** Scale a polynomial by a constant over GF(p); out_len is the trimmed length.
     * @param field integer value (counts and bit masks are dimensionless)
     * @param a raw integer values; lowest coefficient first for polynomials
     * @param c integer value (counts and bit masks are dimensionless)
     * @return int[] result copied to Java
     */
    public static int[] polyScale(int field, int[] a, int c) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment aBuffer = Native.ints(arena, a);
            MemorySegment out = arena.allocate(516, 8);
            MemorySegment out_len = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("poly_scale", FunctionDescriptor.of(JAVA_INT, JAVA_INT, ADDRESS, JAVA_LONG, JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS), field, aBuffer, (long) a.length, c, out, 129L, out_len, detail);
            Native.check(result, detail);
            return out.asSlice(0, (out_len.get(JAVA_LONG, 0)) * 4).toArray(JAVA_INT);
        }
    }

    /** Quotient and remainder of a / b over GF(p); lengths are trimmed.
     * @param field integer value (counts and bit masks are dimensionless)
     * @param a raw integer values; lowest coefficient first for polynomials
     * @param b raw integer values; lowest coefficient first for polynomials
     * @return DivRem result copied to Java
     */
    public static DivRem polyDivRem(int field, int[] a, int[] b) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment aBuffer = Native.ints(arena, a);
            MemorySegment bBuffer = Native.ints(arena, b);
            MemorySegment q = arena.allocate(516, 8);
            MemorySegment q_len = arena.allocate(8, 8);
            MemorySegment r = arena.allocate(516, 8);
            MemorySegment r_len = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("poly_div_rem", FunctionDescriptor.of(JAVA_INT, JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS), field, aBuffer, (long) a.length, bBuffer, (long) b.length, q, 129L, q_len, r, 129L, r_len, detail);
            Native.check(result, detail);
            return new DivRem(q.asSlice(0, q_len.get(JAVA_LONG, 0) * 4).toArray(JAVA_INT), r.asSlice(0, r_len.get(JAVA_LONG, 0) * 4).toArray(JAVA_INT));
        }
    }

    /** Evaluate a polynomial at x over GF(p).
     * @param field integer value (counts and bit masks are dimensionless)
     * @param a raw integer values; lowest coefficient first for polynomials
     * @param x integer value (counts and bit masks are dimensionless)
     * @return int result copied to Java
     */
    public static int polyEval(int field, int[] a, int x) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment aBuffer = Native.ints(arena, a);
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("poly_eval", FunctionDescriptor.of(JAVA_INT, JAVA_INT, ADDRESS, JAVA_LONG, JAVA_INT, ADDRESS, ADDRESS), field, aBuffer, (long) a.length, x, out, detail);
            Native.check(result, detail);
            return out.get(JAVA_INT, 0);
        }
    }

    /** Product a * b modulo m over GF(p); out_len is the trimmed length.
     * @param field integer value (counts and bit masks are dimensionless)
     * @param a raw integer values; lowest coefficient first for polynomials
     * @param b raw integer values; lowest coefficient first for polynomials
     * @param m raw integer values; lowest coefficient first for polynomials
     * @return int[] result copied to Java
     */
    public static int[] polyMulMod(int field, int[] a, int[] b, int[] m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment aBuffer = Native.ints(arena, a);
            MemorySegment bBuffer = Native.ints(arena, b);
            MemorySegment mBuffer = Native.ints(arena, m);
            MemorySegment out = arena.allocate(516, 8);
            MemorySegment out_len = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("poly_mul_mod", FunctionDescriptor.of(JAVA_INT, JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS), field, aBuffer, (long) a.length, bBuffer, (long) b.length, mBuffer, (long) m.length, out, 129L, out_len, detail);
            Native.check(result, detail);
            return out.asSlice(0, (out_len.get(JAVA_LONG, 0)) * 4).toArray(JAVA_INT);
        }
    }

    /** Power a^e modulo m over GF(p); out_len is the trimmed length.
     * @param field integer value (counts and bit masks are dimensionless)
     * @param a raw integer values; lowest coefficient first for polynomials
     * @param e integer value (counts and bit masks are dimensionless)
     * @param m raw integer values; lowest coefficient first for polynomials
     * @return int[] result copied to Java
     */
    public static int[] polyPowMod(int field, int[] a, long e, int[] m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment aBuffer = Native.ints(arena, a);
            MemorySegment mBuffer = Native.ints(arena, m);
            MemorySegment out = arena.allocate(516, 8);
            MemorySegment out_len = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("poly_pow_mod", FunctionDescriptor.of(JAVA_INT, JAVA_INT, ADDRESS, JAVA_LONG, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS), field, aBuffer, (long) a.length, e, mBuffer, (long) m.length, out, 129L, out_len, detail);
            Native.check(result, detail);
            return out.asSlice(0, (out_len.get(JAVA_LONG, 0)) * 4).toArray(JAVA_INT);
        }
    }

    /** BCH generator polynomial bit mask of the narrow-sense code over GF(2^m); out is a bit mask (dimensionless).
     * @param m integer value (counts and bit masks are dimensionless)
     * @param prim integer value (counts and bit masks are dimensionless)
     * @param t integer value (counts and bit masks are dimensionless)
     * @return long result copied to Java
     */
    public static long bchGenerator(int m, int prim, int t) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("bch_generator", FunctionDescriptor.of(JAVA_INT, JAVA_INT, JAVA_INT, JAVA_INT, ADDRESS, ADDRESS), m, prim, t, out, detail);
            Native.check(result, detail);
            return out.get(JAVA_LONG, 0);
        }
    }

    /** BCH message length k of the narrow-sense code; out is a count (dimensionless).
     * @param m integer value (counts and bit masks are dimensionless)
     * @param prim integer value (counts and bit masks are dimensionless)
     * @param t integer value (counts and bit masks are dimensionless)
     * @return int result copied to Java
     */
    public static int bchDimension(int m, int prim, int t) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("bch_dimension", FunctionDescriptor.of(JAVA_INT, JAVA_INT, JAVA_INT, JAVA_INT, ADDRESS, ADDRESS), m, prim, t, out, detail);
            Native.check(result, detail);
            return out.get(JAVA_INT, 0);
        }
    }

    /** Systematic BCH encoding of a message bit mask; out is a codeword bit mask (dimensionless).
     * @param m integer value (counts and bit masks are dimensionless)
     * @param prim integer value (counts and bit masks are dimensionless)
     * @param t integer value (counts and bit masks are dimensionless)
     * @param message integer value (counts and bit masks are dimensionless)
     * @return long result copied to Java
     */
    public static long bchEncode(int m, int prim, int t, long message) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("bch_encode", FunctionDescriptor.of(JAVA_INT, JAVA_INT, JAVA_INT, JAVA_INT, JAVA_LONG, ADDRESS, ADDRESS), m, prim, t, message, out, detail);
            Native.check(result, detail);
            return out.get(JAVA_LONG, 0);
        }
    }

    /** The 2t syndromes of a received word; the first 2t entries of out are written (dimensionless).
     * @param m integer value (counts and bit masks are dimensionless)
     * @param prim integer value (counts and bit masks are dimensionless)
     * @param t integer value (counts and bit masks are dimensionless)
     * @param word integer value (counts and bit masks are dimensionless)
     * @return int[] result copied to Java
     */
    public static int[] bchSyndromes(int m, int prim, int t, long word) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(516, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("bch_syndromes", FunctionDescriptor.of(JAVA_INT, JAVA_INT, JAVA_INT, JAVA_INT, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS), m, prim, t, word, out, 129L, detail);
            Native.check(result, detail);
            return out.asSlice(0, (2L * t) * 4).toArray(JAVA_INT);
        }
    }

    /** Both generators of the binary quadratic-residue code of length n (bit masks).
     * @param n integer value (counts and bit masks are dimensionless)
     * @return QrGenerators result copied to Java
     */
    public static QrGenerators qrGenerators(int n) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("qr_generators", FunctionDescriptor.of(JAVA_INT, JAVA_INT, ADDRESS, ADDRESS), n, out, detail);
            Native.check(result, detail);
            return new QrGenerators(out.get(JAVA_LONG, 0), out.get(JAVA_LONG, 8));
        }
    }

    /** Systematic encoding with a cyclic generator bit mask; out is a codeword bit mask (dimensionless).
     * @param n integer value (counts and bit masks are dimensionless)
     * @param g integer value (counts and bit masks are dimensionless)
     * @param message integer value (counts and bit masks are dimensionless)
     * @return long result copied to Java
     */
    public static long cyclicEncode(int n, long g, long message) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("cyclic_encode", FunctionDescriptor.of(JAVA_INT, JAVA_INT, JAVA_LONG, JAVA_LONG, ADDRESS, ADDRESS), n, g, message, out, detail);
            Native.check(result, detail);
            return out.get(JAVA_LONG, 0);
        }
    }

    /** Bounded-distance BCH decoding of a received word (bit masks and a count).
     * @param m integer value (counts and bit masks are dimensionless)
     * @param prim integer value (counts and bit masks are dimensionless)
     * @param t integer value (counts and bit masks are dimensionless)
     * @param word integer value (counts and bit masks are dimensionless)
     * @return BinaryDecoded result copied to Java
     */
    public static BinaryDecoded bchDecode(int m, int prim, int t, long word) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(24, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("bch_decode", FunctionDescriptor.of(JAVA_INT, JAVA_INT, JAVA_INT, JAVA_INT, JAVA_LONG, ADDRESS, ADDRESS), m, prim, t, word, out, detail);
            Native.check(result, detail);
            return new BinaryDecoded(out.get(JAVA_LONG, 0), out.get(JAVA_LONG, 8), out.get(JAVA_INT, 16));
        }
    }

    /** Volume of a Hamming ball of radius r in the space of length n over q symbols (dimensionless count).
     * @param q integer value (counts and bit masks are dimensionless)
     * @param n integer value (counts and bit masks are dimensionless)
     * @param r integer value (counts and bit masks are dimensionless)
     * @return U128 result copied to Java
     */
    public static U128 sphereVolume(int q, int n, int r) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("sphere_volume", FunctionDescriptor.of(JAVA_INT, JAVA_INT, JAVA_INT, JAVA_INT, ADDRESS, ADDRESS), q, n, r, out, detail);
            Native.check(result, detail);
            return new U128(out.get(JAVA_LONG, 0), out.get(JAVA_LONG, 8));
        }
    }

    /** Binary Plotkin upper bound on the number of codewords (dimensionless count).
     * @param n integer value (counts and bit masks are dimensionless)
     * @param d integer value (counts and bit masks are dimensionless)
     * @return U128 result copied to Java
     */
    public static U128 plotkinBound(int n, int d) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("plotkin_bound", FunctionDescriptor.of(JAVA_INT, JAVA_INT, JAVA_INT, ADDRESS, ADDRESS), n, d, out, detail);
            Native.check(result, detail);
            return new U128(out.get(JAVA_LONG, 0), out.get(JAVA_LONG, 8));
        }
    }

    /** Griesmer lower bound on the length of a linear code (dimensionless count).
     * @param q integer value (counts and bit masks are dimensionless)
     * @param k integer value (counts and bit masks are dimensionless)
     * @param d integer value (counts and bit masks are dimensionless)
     * @return long result copied to Java
     */
    public static long griesmerLength(int q, int k, long d) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("griesmer_length", FunctionDescriptor.of(JAVA_INT, JAVA_INT, JAVA_INT, JAVA_LONG, ADDRESS, ADDRESS), q, k, d, out, detail);
            Native.check(result, detail);
            return out.get(JAVA_LONG, 0);
        }
    }

    /** Hamming codeword bit mask with parity at power-of-two positions.
     * @param r integer value (counts and bit masks are dimensionless)
     * @param message integer value (counts and bit masks are dimensionless)
     * @return long result copied to Java
     */
    public static long hammingEncode(int r, long message) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("hamming_encode", FunctionDescriptor.of(JAVA_INT, JAVA_INT, JAVA_LONG, ADDRESS, ADDRESS), r, message, out, detail);
            Native.check(result, detail);
            return out.get(JAVA_LONG, 0);
        }
    }

    /** Hamming syndrome as an unsigned integer.
     * @param r integer value (counts and bit masks are dimensionless)
     * @param word integer value (counts and bit masks are dimensionless)
     * @return int result copied to Java
     */
    public static int hammingSyndrome(int r, long word) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("hamming_syndrome", FunctionDescriptor.of(JAVA_INT, JAVA_INT, JAVA_LONG, ADDRESS, ADDRESS), r, word, out, detail);
            Native.check(result, detail);
            return out.get(JAVA_INT, 0);
        }
    }

    /** Hamming decoding with codeword, message and corrected bit count.
     * @param r integer value (counts and bit masks are dimensionless)
     * @param word integer value (counts and bit masks are dimensionless)
     * @return BinaryDecoded result copied to Java
     */
    public static BinaryDecoded hammingDecode(int r, long word) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(24, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("hamming_decode", FunctionDescriptor.of(JAVA_INT, JAVA_INT, JAVA_LONG, ADDRESS, ADDRESS), r, word, out, detail);
            Native.check(result, detail);
            return new BinaryDecoded(out.get(JAVA_LONG, 0), out.get(JAVA_LONG, 8), out.get(JAVA_INT, 16));
        }
    }

    /** Extended Hamming codeword bit mask with overall parity.
     * @param r integer value (counts and bit masks are dimensionless)
     * @param message integer value (counts and bit masks are dimensionless)
     * @return long result copied to Java
     */
    public static long extendedHammingEncode(int r, long message) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("extended_hamming_encode", FunctionDescriptor.of(JAVA_INT, JAVA_INT, JAVA_LONG, ADDRESS, ADDRESS), r, message, out, detail);
            Native.check(result, detail);
            return out.get(JAVA_LONG, 0);
        }
    }

    /** Extended Hamming decoding, detecting double errors.
     * @param r integer value (counts and bit masks are dimensionless)
     * @param word integer value (counts and bit masks are dimensionless)
     * @return BinaryDecoded result copied to Java
     */
    public static BinaryDecoded extendedHammingDecode(int r, long word) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(24, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("extended_hamming_decode", FunctionDescriptor.of(JAVA_INT, JAVA_INT, JAVA_LONG, ADDRESS, ADDRESS), r, word, out, detail);
            Native.check(result, detail);
            return new BinaryDecoded(out.get(JAVA_LONG, 0), out.get(JAVA_LONG, 8), out.get(JAVA_INT, 16));
        }
    }

    /** Test irreducibility; f is lowest-degree-first coefficients, out is 0 or 1.
     * @param field integer value (counts and bit masks are dimensionless)
     * @param f raw integer values; lowest coefficient first for polynomials
     * @return int result copied to Java
     */
    public static int isIrreducible(int field, int[] f) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment fBuffer = Native.ints(arena, f);
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("is_irreducible", FunctionDescriptor.of(JAVA_INT, JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS), field, fBuffer, (long) f.length, out, detail);
            Native.check(result, detail);
            return out.get(JAVA_INT, 0);
        }
    }

    /** Order of x modulo f over GF(field); f is lowest-degree-first coefficients.
     * @param field integer value (counts and bit masks are dimensionless)
     * @param f raw integer values; lowest coefficient first for polynomials
     * @return long result copied to Java
     */
    public static long orderOfX(int field, int[] f) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment fBuffer = Native.ints(arena, f);
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("order_of_x", FunctionDescriptor.of(JAVA_INT, JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS), field, fBuffer, (long) f.length, out, detail);
            Native.check(result, detail);
            return out.get(JAVA_LONG, 0);
        }
    }

    /** Test primitivity; f is lowest-degree-first coefficients, out is 0 or 1.
     * @param field integer value (counts and bit masks are dimensionless)
     * @param f raw integer values; lowest coefficient first for polynomials
     * @return int result copied to Java
     */
    public static int isPrimitive(int field, int[] f) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment fBuffer = Native.ints(arena, f);
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("is_primitive", FunctionDescriptor.of(JAVA_INT, JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS), field, fBuffer, (long) f.length, out, detail);
            Native.check(result, detail);
            return out.get(JAVA_INT, 0);
        }
    }

    /** First monic irreducible of degree m; out holds coefficients, out_len the written count.
     * @param field integer value (counts and bit masks are dimensionless)
     * @param m integer value (counts and bit masks are dimensionless)
     * @return int[] result copied to Java
     */
    public static int[] firstIrreducible(int field, long m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(516, 8);
            MemorySegment out_len = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("first_irreducible", FunctionDescriptor.of(JAVA_INT, JAVA_INT, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS), field, m, out, 129L, out_len, detail);
            Native.check(result, detail);
            return out.asSlice(0, (out_len.get(JAVA_LONG, 0)) * 4).toArray(JAVA_INT);
        }
    }

    /** First monic primitive of degree m; out holds coefficients, out_len the written count.
     * @param field integer value (counts and bit masks are dimensionless)
     * @param m integer value (counts and bit masks are dimensionless)
     * @return int[] result copied to Java
     */
    public static int[] firstPrimitive(int field, long m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(516, 8);
            MemorySegment out_len = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("first_primitive", FunctionDescriptor.of(JAVA_INT, JAVA_INT, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS), field, m, out, 129L, out_len, detail);
            Native.check(result, detail);
            return out.asSlice(0, (out_len.get(JAVA_LONG, 0)) * 4).toArray(JAVA_INT);
        }
    }

    /** Number of monic irreducibles of degree m, as low and high 64-bit halves.
     * @param field integer value (counts and bit masks are dimensionless)
     * @param m integer value (counts and bit masks are dimensionless)
     * @return U128 result copied to Java
     */
    public static U128 countIrreducible(int field, long m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("count_irreducible", FunctionDescriptor.of(JAVA_INT, JAVA_INT, JAVA_LONG, ADDRESS, ADDRESS), field, m, out, detail);
            Native.check(result, detail);
            return new U128(out.get(JAVA_LONG, 0), out.get(JAVA_LONG, 8));
        }
    }

    /** Number of monic primitive polynomials of degree m.
     * @param field integer value (counts and bit masks are dimensionless)
     * @param m integer value (counts and bit masks are dimensionless)
     * @return long result copied to Java
     */
    public static long countPrimitive(int field, long m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("count_primitive", FunctionDescriptor.of(JAVA_INT, JAVA_INT, JAVA_LONG, ADDRESS, ADDRESS), field, m, out, detail);
            Native.check(result, detail);
            return out.get(JAVA_LONG, 0);
        }
    }

    /** Dimension of the binary Reed-Muller code RM(r,m), in bits.
     * @param r integer value (counts and bit masks are dimensionless)
     * @param m integer value (counts and bit masks are dimensionless)
     * @return int result copied to Java
     */
    public static int rmDimension(int r, int m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("rm_dimension", FunctionDescriptor.of(JAVA_INT, JAVA_INT, JAVA_INT, ADDRESS, ADDRESS), r, m, out, detail);
            Native.check(result, detail);
            return out.get(JAVA_INT, 0);
        }
    }

    /** Reed-Muller generator bit masks; rows_len is the written count, unused rows are zero.
     * @param r integer value (counts and bit masks are dimensionless)
     * @param m integer value (counts and bit masks are dimensionless)
     * @return long[] result copied to Java
     */
    public static long[] rmGenerator(int r, int m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment rows = arena.allocate(1032, 8);
            MemorySegment rows_len = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("rm_generator", FunctionDescriptor.of(JAVA_INT, JAVA_INT, JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS), r, m, rows, 129L, rows_len, detail);
            Native.check(result, detail);
            return rows.asSlice(0, (rows_len.get(JAVA_LONG, 0)) * 8).toArray(JAVA_LONG);
        }
    }

    /** Reed-Muller encoding of message bits into a codeword bit mask.
     * @param r integer value (counts and bit masks are dimensionless)
     * @param m integer value (counts and bit masks are dimensionless)
     * @param message integer value (counts and bit masks are dimensionless)
     * @return long result copied to Java
     */
    public static long rmEncode(int r, int m, long message) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("rm_encode", FunctionDescriptor.of(JAVA_INT, JAVA_INT, JAVA_INT, JAVA_LONG, ADDRESS, ADDRESS), r, m, message, out, detail);
            Native.check(result, detail);
            return out.get(JAVA_LONG, 0);
        }
    }

    /** Reed-Muller majority decoding with codeword, message and differing bit count.
     * @param r integer value (counts and bit masks are dimensionless)
     * @param m integer value (counts and bit masks are dimensionless)
     * @param word integer value (counts and bit masks are dimensionless)
     * @return BinaryDecoded result copied to Java
     */
    public static BinaryDecoded rmDecode(int r, int m, long word) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(24, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("rm_decode", FunctionDescriptor.of(JAVA_INT, JAVA_INT, JAVA_INT, JAVA_LONG, ADDRESS, ADDRESS), r, m, word, out, detail);
            Native.check(result, detail);
            return new BinaryDecoded(out.get(JAVA_LONG, 0), out.get(JAVA_LONG, 8), out.get(JAVA_INT, 16));
        }
    }

    /** First-order Reed-Muller maximum-likelihood decoding of a word bit mask.
     * @param m integer value (counts and bit masks are dimensionless)
     * @param word integer value (counts and bit masks are dimensionless)
     * @return BinaryDecoded result copied to Java
     */
    public static BinaryDecoded rm1DecodeMl(int m, long word) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(24, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("rm1_decode_ml", FunctionDescriptor.of(JAVA_INT, JAVA_INT, JAVA_LONG, ADDRESS, ADDRESS), m, word, out, detail);
            Native.check(result, detail);
            return new BinaryDecoded(out.get(JAVA_LONG, 0), out.get(JAVA_LONG, 8), out.get(JAVA_INT, 16));
        }
    }

    /** First-order soft decoding; soft contains 2^m signed integer samples, positive for bit zero.
     * @param m integer value (counts and bit masks are dimensionless)
     * @param soft raw integer values; lowest coefficient first for polynomials
     * @return BinaryDecoded result copied to Java
     */
    public static BinaryDecoded rm1DecodeSoft(int m, int[] soft) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment softBuffer = Native.ints(arena, soft);
            MemorySegment out = arena.allocate(24, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("rm1_decode_soft", FunctionDescriptor.of(JAVA_INT, JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS), m, softBuffer, (long) soft.length, out, detail);
            Native.check(result, detail);
            return new BinaryDecoded(out.get(JAVA_LONG, 0), out.get(JAVA_LONG, 8), out.get(JAVA_INT, 16));
        }
    }

    /** Sum of polynomials over GF(p); out_len is the trimmed length.
     * @param field integer value (counts and bit masks are dimensionless)
     * @param a raw integer values; lowest coefficient first for polynomials
     * @param b raw integer values; lowest coefficient first for polynomials
     * @return int[] result copied to Java
     */
    public static int[] polyAdd(int field, int[] a, int[] b) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment aBuffer = Native.ints(arena, a);
            MemorySegment bBuffer = Native.ints(arena, b);
            MemorySegment out = arena.allocate(516, 8);
            MemorySegment out_len = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("poly_add", FunctionDescriptor.of(JAVA_INT, JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS), field, aBuffer, (long) a.length, bBuffer, (long) b.length, out, 129L, out_len, detail);
            Native.check(result, detail);
            return out.asSlice(0, (out_len.get(JAVA_LONG, 0)) * 4).toArray(JAVA_INT);
        }
    }

    /** Difference of polynomials over GF(p); out_len is the trimmed length.
     * @param field integer value (counts and bit masks are dimensionless)
     * @param a raw integer values; lowest coefficient first for polynomials
     * @param b raw integer values; lowest coefficient first for polynomials
     * @return int[] result copied to Java
     */
    public static int[] polySub(int field, int[] a, int[] b) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment aBuffer = Native.ints(arena, a);
            MemorySegment bBuffer = Native.ints(arena, b);
            MemorySegment out = arena.allocate(516, 8);
            MemorySegment out_len = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("poly_sub", FunctionDescriptor.of(JAVA_INT, JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS), field, aBuffer, (long) a.length, bBuffer, (long) b.length, out, 129L, out_len, detail);
            Native.check(result, detail);
            return out.asSlice(0, (out_len.get(JAVA_LONG, 0)) * 4).toArray(JAVA_INT);
        }
    }

    /** Product of polynomials over GF(p); out_len is the trimmed length.
     * @param field integer value (counts and bit masks are dimensionless)
     * @param a raw integer values; lowest coefficient first for polynomials
     * @param b raw integer values; lowest coefficient first for polynomials
     * @return int[] result copied to Java
     */
    public static int[] polyMul(int field, int[] a, int[] b) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment aBuffer = Native.ints(arena, a);
            MemorySegment bBuffer = Native.ints(arena, b);
            MemorySegment out = arena.allocate(516, 8);
            MemorySegment out_len = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("poly_mul", FunctionDescriptor.of(JAVA_INT, JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS), field, aBuffer, (long) a.length, bBuffer, (long) b.length, out, 129L, out_len, detail);
            Native.check(result, detail);
            return out.asSlice(0, (out_len.get(JAVA_LONG, 0)) * 4).toArray(JAVA_INT);
        }
    }

    /** Remainder of a / b over GF(p); out_len is the trimmed length.
     * @param field integer value (counts and bit masks are dimensionless)
     * @param a raw integer values; lowest coefficient first for polynomials
     * @param b raw integer values; lowest coefficient first for polynomials
     * @return int[] result copied to Java
     */
    public static int[] polyRem(int field, int[] a, int[] b) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment aBuffer = Native.ints(arena, a);
            MemorySegment bBuffer = Native.ints(arena, b);
            MemorySegment out = arena.allocate(516, 8);
            MemorySegment out_len = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("poly_rem", FunctionDescriptor.of(JAVA_INT, JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS), field, aBuffer, (long) a.length, bBuffer, (long) b.length, out, 129L, out_len, detail);
            Native.check(result, detail);
            return out.asSlice(0, (out_len.get(JAVA_LONG, 0)) * 4).toArray(JAVA_INT);
        }
    }

    /** Monic greatest common divisor over GF(p); out_len is the trimmed length.
     * @param field integer value (counts and bit masks are dimensionless)
     * @param a raw integer values; lowest coefficient first for polynomials
     * @param b raw integer values; lowest coefficient first for polynomials
     * @return int[] result copied to Java
     */
    public static int[] polyGcd(int field, int[] a, int[] b) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment aBuffer = Native.ints(arena, a);
            MemorySegment bBuffer = Native.ints(arena, b);
            MemorySegment out = arena.allocate(516, 8);
            MemorySegment out_len = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("poly_gcd", FunctionDescriptor.of(JAVA_INT, JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS), field, aBuffer, (long) a.length, bBuffer, (long) b.length, out, 129L, out_len, detail);
            Native.check(result, detail);
            return out.asSlice(0, (out_len.get(JAVA_LONG, 0)) * 4).toArray(JAVA_INT);
        }
    }

    /** Monic scaling of a polynomial over GF(p); out_len is the trimmed length.
     * @param field integer value (counts and bit masks are dimensionless)
     * @param a raw integer values; lowest coefficient first for polynomials
     * @return int[] result copied to Java
     */
    public static int[] polyMonic(int field, int[] a) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment aBuffer = Native.ints(arena, a);
            MemorySegment out = arena.allocate(516, 8);
            MemorySegment out_len = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("poly_monic", FunctionDescriptor.of(JAVA_INT, JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS), field, aBuffer, (long) a.length, out, 129L, out_len, detail);
            Native.check(result, detail);
            return out.asSlice(0, (out_len.get(JAVA_LONG, 0)) * 4).toArray(JAVA_INT);
        }
    }

    /** Derivative of a polynomial over GF(p); out_len is the trimmed length.
     * @param field integer value (counts and bit masks are dimensionless)
     * @param a raw integer values; lowest coefficient first for polynomials
     * @return int[] result copied to Java
     */
    public static int[] polyDerivative(int field, int[] a) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment aBuffer = Native.ints(arena, a);
            MemorySegment out = arena.allocate(516, 8);
            MemorySegment out_len = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("poly_derivative", FunctionDescriptor.of(JAVA_INT, JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS), field, aBuffer, (long) a.length, out, 129L, out_len, detail);
            Native.check(result, detail);
            return out.asSlice(0, (out_len.get(JAVA_LONG, 0)) * 4).toArray(JAVA_INT);
        }
    }

    /** Singleton upper bound on the number of codewords (dimensionless count).
     * @param q integer value (counts and bit masks are dimensionless)
     * @param n integer value (counts and bit masks are dimensionless)
     * @param d integer value (counts and bit masks are dimensionless)
     * @return U128 result copied to Java
     */
    public static U128 singletonBound(int q, int n, int d) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("singleton_bound", FunctionDescriptor.of(JAVA_INT, JAVA_INT, JAVA_INT, JAVA_INT, ADDRESS, ADDRESS), q, n, d, out, detail);
            Native.check(result, detail);
            return new U128(out.get(JAVA_LONG, 0), out.get(JAVA_LONG, 8));
        }
    }

    /** Hamming upper bound on the number of codewords (dimensionless count).
     * @param q integer value (counts and bit masks are dimensionless)
     * @param n integer value (counts and bit masks are dimensionless)
     * @param d integer value (counts and bit masks are dimensionless)
     * @return U128 result copied to Java
     */
    public static U128 hammingBound(int q, int n, int d) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("hamming_bound", FunctionDescriptor.of(JAVA_INT, JAVA_INT, JAVA_INT, JAVA_INT, ADDRESS, ADDRESS), q, n, d, out, detail);
            Native.check(result, detail);
            return new U128(out.get(JAVA_LONG, 0), out.get(JAVA_LONG, 8));
        }
    }

    /** Gilbert-Varshamov lower bound on the number of codewords (dimensionless count).
     * @param q integer value (counts and bit masks are dimensionless)
     * @param n integer value (counts and bit masks are dimensionless)
     * @param d integer value (counts and bit masks are dimensionless)
     * @return U128 result copied to Java
     */
    public static U128 gilbertVarshamovBound(int q, int n, int d) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("gilbert_varshamov_bound", FunctionDescriptor.of(JAVA_INT, JAVA_INT, JAVA_INT, JAVA_INT, ADDRESS, ADDRESS), q, n, d, out, detail);
            Native.check(result, detail);
            return new U128(out.get(JAVA_LONG, 0), out.get(JAVA_LONG, 8));
        }
    }

    /** Return the low-byte error kind.
     * @param code integer value (counts and bit masks are dimensionless)
     * @return FiniteFieldsCodesException.Kind result copied to Java
     */
    public static FiniteFieldsCodesException.Kind errorKind(int code) {
        Object result = Native.invoke("error_kind", FunctionDescriptor.of(JAVA_INT, JAVA_INT), code);
        return FiniteFieldsCodesException.Kind.from((Integer) result);
    }

    /** Return a static null-terminated error kind name.
     * @param code integer value (counts and bit masks are dimensionless)
     * @return String result copied to Java
     */
    // The C ABI promises a static null-terminated string.
    @SuppressWarnings("restricted")
    public static String errorKindName(int code) {
        Object result = Native.invoke("error_kind_name", FunctionDescriptor.of(ADDRESS, JAVA_INT), code);
        return ((MemorySegment) result).reinterpret(4096).getString(0);
    }

    /** Return the static null-terminated library version.
     * @return String result copied to Java
     */
    // The C ABI promises a static null-terminated string.
    @SuppressWarnings("restricted")
    public static String version() {
        Object result = Native.invoke("version", FunctionDescriptor.of(ADDRESS));
        return ((MemorySegment) result).reinterpret(4096).getString(0);
    }

    /** Number-theoretic transform of data over GF(p) with a primitive root of unity.
     * @param field the prime modulus p
     * @param data values below p; the length is a power of two that divides p - 1
     * @param root a primitive root of unity of order data.length
     * @return int[] transform, the same length as data
     */
    public static int[] ntt(int field, int[] data, int root) {
        return transform("ntt", field, data, root);
    }

    /** Inverse number-theoretic transform of data over GF(p).
     * @param field the prime modulus p
     * @param data values below p; the length is a power of two that divides p - 1
     * @param root the same primitive root of unity that ntt used
     * @return int[] original list, the same length as data
     */
    public static int[] intt(int field, int[] data, int root) {
        return transform("intt", field, data, root);
    }

    private static int[] transform(String name, int field, int[] data, int root) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment dataBuffer = Native.ints(arena, data);
            MemorySegment out = arena.allocate(Math.max(1L, data.length) * 4, 8);
            MemorySegment out_len = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke(name, FunctionDescriptor.of(JAVA_INT, JAVA_INT, ADDRESS, JAVA_LONG, JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS), field, dataBuffer, (long) data.length, root, out, (long) data.length, out_len, detail);
            Native.check(result, detail);
            return out.asSlice(0, (out_len.get(JAVA_LONG, 0)) * 4).toArray(JAVA_INT);
        }
    }

    /** Exact product of two polynomials over GF(p) by the transform.
     * @param field the prime modulus p
     * @param a raw integer values; lowest coefficient first
     * @param b raw integer values; lowest coefficient first
     * @return int[] coefficients of the product, length a.length + b.length - 1
     */
    public static int[] convolveMod(int field, int[] a, int[] b) {
        long size = 1L << (64 - Long.numberOfLeadingZeros(Math.max(0L, (long) a.length + b.length - 2)));
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment aBuffer = Native.ints(arena, a);
            MemorySegment bBuffer = Native.ints(arena, b);
            MemorySegment out = arena.allocate(size * 4, 8);
            MemorySegment scratch = arena.allocate(size * 4, 8);
            MemorySegment out_len = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("convolve_mod", FunctionDescriptor.of(JAVA_INT, JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS), field, aBuffer, (long) a.length, bBuffer, (long) b.length, out, size, scratch, size, out_len, detail);
            Native.check(result, detail);
            return out.asSlice(0, (out_len.get(JAVA_LONG, 0)) * 4).toArray(JAVA_INT);
        }
    }

    /** Root of unity of order n for the transform over GF(p).
     * @param field the prime modulus p
     * @param n a power of two that divides p - 1
     * @return int a primitive root of unity of order n
     */
    public static int nttRoot(int field, long n) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("ntt_root", FunctionDescriptor.of(JAVA_INT, JAVA_INT, JAVA_LONG, ADDRESS, ADDRESS), field, n, out, detail);
            Native.check(result, detail);
            return out.get(JAVA_INT, 0);
        }
    }

    /** Cyclic convolution of two equal-length power-of-two sequences over GF(p).
     * @param field the prime modulus p
     * @param a raw integer values; the length is a power of two
     * @param b raw integer values; the same length as a
     * @return int[] cyclic product, the same length as a
     */
    public static int[] convolveCyclicMod(int field, int[] a, int[] b) {
        long size = Math.max(1L, a.length);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment aBuffer = Native.ints(arena, a);
            MemorySegment bBuffer = Native.ints(arena, b);
            MemorySegment out = arena.allocate(size * 4, 8);
            MemorySegment scratch = arena.allocate(size * 4, 8);
            MemorySegment out_len = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("convolve_cyclic_mod", FunctionDescriptor.of(JAVA_INT, JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS), field, aBuffer, (long) a.length, bBuffer, (long) b.length, out, size, scratch, size, out_len, detail);
            Native.check(result, detail);
            return out.asSlice(0, (out_len.get(JAVA_LONG, 0)) * 4).toArray(JAVA_INT);
        }
    }

    private static Factor[] factors(MemorySegment out, long count) {
        Factor[] result = new Factor[Math.toIntExact(count)];
        for (int i = 0; i < result.length; i++) {
            MemorySegment entry = out.asSlice(i * 280L, 280);
            result[i] = new Factor(entry.get(JAVA_INT, 0),
                entry.asSlice(16, entry.get(JAVA_LONG, 8) * 4).toArray(JAVA_INT));
        }
        return result;
    }

    /** Sum of two symbols of GF(2^m) (bitwise exclusive or); the result is a symbol.
     * @param m extension degree of the field GF(2^m), 1 to 16
     * @param polynomial field polynomial as a bit mask, with bit m set
     * @param a symbol, 0 to 65535
     * @param b symbol, 0 to 65535
     * @return int the sum
     */
    public static int gf2mAdd(long m, int polynomial, int a, int b) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("gf2m_add", FunctionDescriptor.of(JAVA_INT, JAVA_LONG, JAVA_INT, JAVA_SHORT, JAVA_SHORT, ADDRESS, ADDRESS), m, polynomial, Native.symbol(a), Native.symbol(b), out, detail);
            Native.check(result, detail);
            return out.get(JAVA_SHORT, 0) & 0xFFFF;
        }
    }

    /** Product of two symbols of GF(2^m) modulo the field polynomial; the result is a symbol.
     * @param m extension degree of the field GF(2^m), 1 to 16
     * @param polynomial field polynomial as a bit mask, with bit m set
     * @param a symbol, 0 to 65535
     * @param b symbol, 0 to 65535
     * @return int the product
     */
    public static int gf2mMul(long m, int polynomial, int a, int b) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("gf2m_mul", FunctionDescriptor.of(JAVA_INT, JAVA_LONG, JAVA_INT, JAVA_SHORT, JAVA_SHORT, ADDRESS, ADDRESS), m, polynomial, Native.symbol(a), Native.symbol(b), out, detail);
            Native.check(result, detail);
            return out.get(JAVA_SHORT, 0) & 0xFFFF;
        }
    }

    /** Power a^e in GF(2^m); the result is a symbol.
     * @param m extension degree of the field GF(2^m), 1 to 16
     * @param polynomial field polynomial as a bit mask, with bit m set
     * @param a symbol, 0 to 65535
     * @param e exponent, read as an unsigned 64-bit integer
     * @return int the power
     */
    public static int gf2mPow(long m, int polynomial, int a, long e) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("gf2m_pow", FunctionDescriptor.of(JAVA_INT, JAVA_LONG, JAVA_INT, JAVA_SHORT, JAVA_LONG, ADDRESS, ADDRESS), m, polynomial, Native.symbol(a), e, out, detail);
            Native.check(result, detail);
            return out.get(JAVA_SHORT, 0) & 0xFFFF;
        }
    }

    /** Inverse of a non-zero symbol of GF(2^m); the result is a symbol.
     * @param m extension degree of the field GF(2^m), 1 to 16
     * @param polynomial field polynomial as a bit mask, with bit m set
     * @param a symbol, 0 to 65535
     * @return int the inverse
     */
    public static int gf2mInv(long m, int polynomial, int a) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("gf2m_inv", FunctionDescriptor.of(JAVA_INT, JAVA_LONG, JAVA_INT, JAVA_SHORT, ADDRESS, ADDRESS), m, polynomial, Native.symbol(a), out, detail);
            Native.check(result, detail);
            return out.get(JAVA_SHORT, 0) & 0xFFFF;
        }
    }

    /** Exponent and logarithm tables of GF(2^m); each table has 2^m entries.
     * @param m extension degree of the field GF(2^m), 1 to 16
     * @param polynomial field polynomial as a bit mask, with bit m set
     * @return int[][] two arrays: the exponent table, then the logarithm table
     */
    public static int[][] gf2mFillTables(long m, int polynomial) {
        long size = m >= 1 && m <= 16 ? 1L << m : 0L;
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment exp = arena.allocate(Math.max(1L, size) * 2, 2);
            MemorySegment log = arena.allocate(Math.max(1L, size) * 2, 2);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("gf2m_fill_tables", FunctionDescriptor.of(JAVA_INT, JAVA_LONG, JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS), m, polynomial, exp, size, log, size, detail);
            Native.check(result, detail);
            return new int[][] {Native.readSymbols(exp, size), Native.readSymbols(log, size)};
        }
    }

    /** Product of two symbols by the tables of gf2mFillTables; the result is a symbol.
     * @param m extension degree of the field GF(2^m), 1 to 16
     * @param polynomial field polynomial as a bit mask, with bit m set
     * @param exp exponent table
     * @param log logarithm table
     * @param a symbol, 0 to 65535
     * @param b symbol, 0 to 65535
     * @return int the product
     */
    public static int gf2mMulTables(long m, int polynomial, int[] exp, int[] log, int a, int b) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment expBuffer = Native.symbols(arena, exp);
            MemorySegment logBuffer = Native.symbols(arena, log);
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("gf2m_mul_tables", FunctionDescriptor.of(JAVA_INT, JAVA_LONG, JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, JAVA_SHORT, JAVA_SHORT, ADDRESS, ADDRESS), m, polynomial, expBuffer, (long) exp.length, logBuffer, (long) log.length, Native.symbol(a), Native.symbol(b), out, detail);
            Native.check(result, detail);
            return out.get(JAVA_SHORT, 0) & 0xFFFF;
        }
    }

    /** Generator polynomial of a Reed-Solomon code over GF(2^m), lowest power first.
     * @param m extension degree of the field GF(2^m), 1 to 16
     * @param polynomial field polynomial as a bit mask, with bit m set
     * @param parity number of check symbols, n - k
     * @param firstRoot exponent of the first root
     * @return int[] the coefficients
     */
    public static int[] rs2mGenerator(long m, int polynomial, long parity, long firstRoot) {
        try (Arena arena = Arena.ofConfined()) {
            long cap = Native.cap(parity + 1);
            MemorySegment out = arena.allocate(Math.max(1L, cap) * 2, 2);
            MemorySegment outLen = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("rs2m_generator", FunctionDescriptor.of(JAVA_INT, JAVA_LONG, JAVA_INT, JAVA_LONG, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS), m, polynomial, parity, firstRoot, out, cap, outLen, detail);
            Native.check(result, detail);
            return Native.readSymbols(out, outLen.get(JAVA_LONG, 0));
        }
    }

    /** Systematic Reed-Solomon encoding over GF(2^m); the word has n symbols, check symbols first.
     * @param m extension degree of the field GF(2^m), 1 to 16
     * @param polynomial field polynomial as a bit mask, with bit m set
     * @param n code length
     * @param k message length
     * @param firstRoot exponent of the first root
     * @param message k symbols
     * @return int[] the n-symbol word
     */
    public static int[] rs2mEncode(long m, int polynomial, long n, long k, long firstRoot, int[] message) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment messageBuffer = Native.symbols(arena, message);
            long cap = Native.cap(n);
            long scratchCap = Native.cap(2 * (n - k) + 1);
            MemorySegment out = arena.allocate(Math.max(1L, cap) * 2, 2);
            MemorySegment scratch = arena.allocate(Math.max(1L, scratchCap) * 2, 2);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("rs2m_encode", FunctionDescriptor.of(JAVA_INT, JAVA_LONG, JAVA_INT, JAVA_LONG, JAVA_LONG, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS), m, polynomial, n, k, firstRoot, messageBuffer, (long) message.length, out, cap, scratch, scratchCap, detail);
            Native.check(result, detail);
            return Native.readSymbols(out, n);
        }
    }

    /** The n - k syndromes of a word over GF(2^m).
     * @param m extension degree of the field GF(2^m), 1 to 16
     * @param polynomial field polynomial as a bit mask, with bit m set
     * @param n code length
     * @param k message length
     * @param firstRoot exponent of the first root
     * @param word n symbols
     * @return int[] the syndromes
     */
    public static int[] rs2mSyndromes(long m, int polynomial, long n, long k, long firstRoot, int[] word) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment wordBuffer = Native.symbols(arena, word);
            long cap = Native.cap(n - k);
            MemorySegment out = arena.allocate(Math.max(1L, cap) * 2, 2);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("rs2m_syndromes", FunctionDescriptor.of(JAVA_INT, JAVA_LONG, JAVA_INT, JAVA_LONG, JAVA_LONG, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS), m, polynomial, n, k, firstRoot, wordBuffer, (long) word.length, out, cap, detail);
            Native.check(result, detail);
            return Native.readSymbols(out, n - k);
        }
    }

    /** Reed-Solomon decoding over GF(2^m) with errors and known erasure positions.
     * @param m extension degree of the field GF(2^m), 1 to 16
     * @param polynomial field polynomial as a bit mask, with bit m set
     * @param n code length
     * @param k message length
     * @param firstRoot exponent of the first root
     * @param word n symbols
     * @param erasures erased places, each below n
     * @return DecodedSymbols the corrected word and the count of corrected symbols
     */
    public static DecodedSymbols rs2mDecode(long m, int polynomial, long n, long k, long firstRoot, int[] word, long[] erasures) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment wordBuffer = Native.symbols(arena, word);
            MemorySegment erasureBuffer = Native.longs(arena, erasures);
            long cap = Native.cap(n);
            long scratchCap = Native.cap(8 * (n - k + 1));
            MemorySegment out = arena.allocate(Math.max(1L, cap) * 2, 2);
            MemorySegment scratch = arena.allocate(Math.max(1L, scratchCap) * 2, 2);
            MemorySegment errors = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("rs2m_decode", FunctionDescriptor.of(JAVA_INT, JAVA_LONG, JAVA_INT, JAVA_LONG, JAVA_LONG, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS), m, polynomial, n, k, firstRoot, wordBuffer, (long) word.length, erasureBuffer, (long) erasures.length, out, cap, scratch, scratchCap, errors, detail);
            Native.check(result, detail);
            return new DecodedSymbols(Native.readSymbols(out, n), errors.get(JAVA_LONG, 0));
        }
    }

    /** Systematic Reed-Solomon encoding over GF(2^8) on bytes; check symbols first.
     * @param m extension degree of the field GF(2^m), 1 to 16
     * @param polynomial field polynomial as a bit mask, with bit m set
     * @param n code length
     * @param k message length
     * @param firstRoot exponent of the first root
     * @param message k bytes
     * @return byte[] the n-byte word
     */
    public static byte[] rs2mEncodeBytes(long m, int polynomial, long n, long k, long firstRoot, byte[] message) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment messageBuffer = Native.bytes(arena, message);
            long cap = Native.cap(n);
            long scratchCap = Native.cap(2 * (n - k) + 1);
            MemorySegment out = arena.allocate(Math.max(1L, cap), 1);
            MemorySegment scratch = arena.allocate(Math.max(1L, scratchCap) * 2, 2);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("rs2m_encode_bytes", FunctionDescriptor.of(JAVA_INT, JAVA_LONG, JAVA_INT, JAVA_LONG, JAVA_LONG, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS), m, polynomial, n, k, firstRoot, messageBuffer, (long) message.length, out, cap, scratch, scratchCap, detail);
            Native.check(result, detail);
            return out.asSlice(0, n).toArray(JAVA_BYTE);
        }
    }

    /** The n - k syndromes of a byte word over GF(2^8).
     * @param m extension degree of the field GF(2^m), 1 to 16
     * @param polynomial field polynomial as a bit mask, with bit m set
     * @param n code length
     * @param k message length
     * @param firstRoot exponent of the first root
     * @param word n bytes
     * @return int[] the syndromes
     */
    public static int[] rs2mSyndromesBytes(long m, int polynomial, long n, long k, long firstRoot, byte[] word) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment wordBuffer = Native.bytes(arena, word);
            long cap = Native.cap(n - k);
            MemorySegment out = arena.allocate(Math.max(1L, cap) * 2, 2);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("rs2m_syndromes_bytes", FunctionDescriptor.of(JAVA_INT, JAVA_LONG, JAVA_INT, JAVA_LONG, JAVA_LONG, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS), m, polynomial, n, k, firstRoot, wordBuffer, (long) word.length, out, cap, detail);
            Native.check(result, detail);
            return Native.readSymbols(out, n - k);
        }
    }

    /** Reed-Solomon decoding on bytes over GF(2^8) with erasure positions.
     * @param m extension degree of the field GF(2^m), 1 to 16
     * @param polynomial field polynomial as a bit mask, with bit m set
     * @param n code length
     * @param k message length
     * @param firstRoot exponent of the first root
     * @param word n bytes
     * @param erasures erased places, each below n
     * @return DecodedBytes the corrected word and the count of corrected symbols
     */
    public static DecodedBytes rs2mDecodeBytes(long m, int polynomial, long n, long k, long firstRoot, byte[] word, long[] erasures) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment wordBuffer = Native.bytes(arena, word);
            MemorySegment erasureBuffer = Native.longs(arena, erasures);
            long cap = Native.cap(n);
            long scratchCap = Native.cap(8 * (n - k + 1));
            MemorySegment out = arena.allocate(Math.max(1L, cap), 1);
            MemorySegment scratch = arena.allocate(Math.max(1L, scratchCap) * 2, 2);
            MemorySegment errors = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object result = Native.invoke("rs2m_decode_bytes", FunctionDescriptor.of(JAVA_INT, JAVA_LONG, JAVA_INT, JAVA_LONG, JAVA_LONG, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS), m, polynomial, n, k, firstRoot, wordBuffer, (long) word.length, erasureBuffer, (long) erasures.length, out, cap, scratch, scratchCap, errors, detail);
            Native.check(result, detail);
            return new DecodedBytes(out.asSlice(0, n).toArray(JAVA_BYTE), errors.get(JAVA_LONG, 0));
        }
    }
}
