using System.Runtime.InteropServices;

namespace RiceMath.FiniteFieldsCodes;

/// <summary>An unsigned 128-bit value: <c>Hi * 2^64 + Lo</c>.</summary>
public readonly record struct U128(ulong Lo, ulong Hi);

/// <summary>A signed 128-bit value: <c>Hi * 2^64 + Lo</c>, with a signed <c>Hi</c>.</summary>
public readonly record struct I128(ulong Lo, long Hi);

/// <summary>The two generator polynomials of a binary quadratic-residue code, as bit masks.</summary>
public readonly record struct QrGenerators(ulong G1, ulong G2);

/// <summary>The result of a binary decode.</summary>
public readonly record struct BinaryDecoded(ulong Codeword, ulong Message, uint Errors);

/// <summary>The degree of a polynomial. <c>Found</c> is false for the zero polynomial.</summary>
public readonly record struct Degree(int Value, bool Found);

/// <summary>The quotient and the remainder of a polynomial division.</summary>
public readonly record struct DivRem(uint[] Quotient, uint[] Remainder);

/// <summary>Corrected symbols and the number of symbols that were corrected.</summary>
public readonly record struct DecodedSymbols(uint[] Symbols, ulong Errors);

/// <summary>One monic factor with its exponent or degree label.</summary>
public readonly record struct Factor(uint Multiplicity, uint[] Coeffs);

/// <summary>Finite-field and code functions. Each method calls the C library and returns exact integers.</summary>
public static partial class FieldsAndCodes
{
    /// <summary>The version text of the C library.</summary>
    public static string Version() => Marshal.PtrToStringUTF8(Native.Version()) ?? string.Empty;

    private static int Len(ulong value) => Native.Len(value);

    private static Factor[] ToFactors(NativeFactor[] items, int count) => Native.ToFactors(items, count);

    private static nuint Nu(ulong value) => Native.Nu(value);

    /// <summary>Test primality of an unsigned 32-bit integer; out is 0 or 1 (dimensionless).</summary>
    public static bool IsPrime(uint n)
    {
        var detail = default(Detail);
        var status = Native.IsPrime(n, out var value, ref detail);
        Native.Check(status, in detail);
        return value != 0;
    }

    /// <summary>RS generator coefficients, lowest first; `out_len` is their count.</summary>
    public static uint[] RsGenerator(uint field, ulong n, ulong k, uint alpha)
    {
        for (var cap = Native.InitialCapacity; ;)
        {
            var buf = new uint[cap];
            var detail = default(Detail);
            var status = Native.RsGenerator(field, Nu(n), Nu(k), alpha, buf, (nuint)buf.Length, out var outLen, ref detail);
            if (status == 0)
            {
                return buf[..Len(outLen)];
            }

            cap = Native.NextCapacity(status, in detail, cap);
        }
    }

    /// <summary>`rs_encode`: writes symbols and zeros the remaining capacity.</summary>
    public static uint[] RsEncode(uint field, ulong n, ulong k, uint alpha, ReadOnlySpan<uint> message)
    {
        for (var cap = Native.InitialCapacity; ;)
        {
            var buf = new uint[cap];
            var detail = default(Detail);
            var status = Native.RsEncode(field, Nu(n), Nu(k), alpha, message, (nuint)message.Length, buf, (nuint)buf.Length, ref detail);
            if (status == 0)
            {
                return buf[..Len(n)];
            }

            cap = Native.NextCapacity(status, in detail, cap);
        }
    }

    /// <summary>`rs_syndromes`: writes symbols and zeros the remaining capacity.</summary>
    public static uint[] RsSyndromes(uint field, ulong n, ulong k, uint alpha, ReadOnlySpan<uint> word)
    {
        for (var cap = Native.InitialCapacity; ;)
        {
            var buf = new uint[cap];
            var detail = default(Detail);
            var status = Native.RsSyndromes(field, Nu(n), Nu(k), alpha, word, (nuint)word.Length, buf, (nuint)buf.Length, ref detail);
            if (status == 0)
            {
                return buf[..Len(n - k)];
            }

            cap = Native.NextCapacity(status, in detail, cap);
        }
    }

    /// <summary>`rs_decode`: writes symbols and zeros the remaining capacity; `out_errors` counts corrected symbols.</summary>
    public static DecodedSymbols RsDecode(uint field, ulong n, ulong k, uint alpha, ReadOnlySpan<uint> word)
    {
        for (var cap = Native.InitialCapacity; ;)
        {
            var buf = new uint[cap];
            var detail = default(Detail);
            var status = Native.RsDecode(field, Nu(n), Nu(k), alpha, word, (nuint)word.Length, buf, (nuint)buf.Length, out var outErrors, ref detail);
            if (status == 0)
            {
                return new DecodedSymbols(buf[..Len(n)], (ulong)outErrors);
            }

            cap = Native.NextCapacity(status, in detail, cap);
        }
    }

    /// <summary>`rs_decode_erasures`: writes symbols and zeros the remaining capacity; `out_errors` counts corrected symbols.</summary>
    public static DecodedSymbols RsDecodeErasures(uint field, ulong n, ulong k, uint alpha, ReadOnlySpan<uint> word, ReadOnlySpan<nuint> erasures)
    {
        for (var cap = Native.InitialCapacity; ;)
        {
            var buf = new uint[cap];
            var detail = default(Detail);
            var status = Native.RsDecodeErasures(field, Nu(n), Nu(k), alpha, word, (nuint)word.Length, erasures, (nuint)erasures.Length, buf, (nuint)buf.Length, out var outErrors, ref detail);
            if (status == 0)
            {
                return new DecodedSymbols(buf[..Len(n)], (ulong)outErrors);
            }

            cap = Native.NextCapacity(status, in detail, cap);
        }
    }

    /// <summary>`squarefree_factorization`: writes padded factor entries; `out_len` counts entries.</summary>
    public static Factor[] SquarefreeFactorization(uint field, ReadOnlySpan<uint> f)
    {
        for (var cap = Native.InitialCapacity; ;)
        {
            var buf = new NativeFactor[cap];
            var detail = default(Detail);
            var status = Native.SquarefreeFactorization(field, f, (nuint)f.Length, buf, (nuint)buf.Length, out var outLen, ref detail);
            if (status == 0)
            {
                return ToFactors(buf, Len(outLen));
            }

            cap = Native.NextCapacity(status, in detail, cap);
        }
    }

    /// <summary>`distinct_degree_factorization`: writes padded factor entries; `out_len` counts entries.</summary>
    public static Factor[] DistinctDegreeFactorization(uint field, ReadOnlySpan<uint> f)
    {
        for (var cap = Native.InitialCapacity; ;)
        {
            var buf = new NativeFactor[cap];
            var detail = default(Detail);
            var status = Native.DistinctDegreeFactorization(field, f, (nuint)f.Length, buf, (nuint)buf.Length, out var outLen, ref detail);
            if (status == 0)
            {
                return ToFactors(buf, Len(outLen));
            }

            cap = Native.NextCapacity(status, in detail, cap);
        }
    }

    /// <summary>`equal_degree_factorization`: writes padded factor entries; `out_len` counts entries.</summary>
    public static Factor[] EqualDegreeFactorization(uint field, ReadOnlySpan<uint> f, ulong d)
    {
        for (var cap = Native.InitialCapacity; ;)
        {
            var buf = new NativeFactor[cap];
            var detail = default(Detail);
            var status = Native.EqualDegreeFactorization(field, f, (nuint)f.Length, Nu(d), buf, (nuint)buf.Length, out var outLen, ref detail);
            if (status == 0)
            {
                return ToFactors(buf, Len(outLen));
            }

            cap = Native.NextCapacity(status, in detail, cap);
        }
    }

    /// <summary>factor: writes padded factor entries; `out_len` counts entries.</summary>
    public static Factor[] Factor(uint field, ReadOnlySpan<uint> f)
    {
        for (var cap = Native.InitialCapacity; ;)
        {
            var buf = new NativeFactor[cap];
            var detail = default(Detail);
            var status = Native.Factor(field, f, (nuint)f.Length, buf, (nuint)buf.Length, out var outLen, ref detail);
            if (status == 0)
            {
                return ToFactors(buf, Len(outLen));
            }

            cap = Native.NextCapacity(status, in detail, cap);
        }
    }

    /// <summary>Weight distribution; writes n+1 counts and zeros remaining capacity.</summary>
    public static ulong[] WeightDistribution(uint field, ulong n, ulong k, ReadOnlySpan<uint> generator)
    {
        for (var cap = Native.InitialCapacity; ;)
        {
            var buf = new ulong[cap];
            var detail = default(Detail);
            var status = Native.WeightDistribution(field, Nu(n), Nu(k), generator, (nuint)generator.Length, buf, (nuint)buf.Length, ref detail);
            if (status == 0)
            {
                return buf[..Len(n + 1)];
            }

            cap = Native.NextCapacity(status, in detail, cap);
        }
    }

    /// <summary>Krawtchouk value in signed high and unsigned low halves.</summary>
    public static I128 Krawtchouk(uint q, uint n, uint j, uint x)
    {
        var detail = default(Detail);
        var status = Native.Krawtchouk(q, n, j, x, out var value, ref detail);
        Native.Check(status, in detail);
        return value;
    }

    /// <summary>Dual weight distribution; writes n+1 counts and zeros remaining capacity.</summary>
    public static ulong[] Macwilliams(uint q, ulong n, uint k, ReadOnlySpan<ulong> a)
    {
        for (var cap = Native.InitialCapacity; ;)
        {
            var buf = new ulong[cap];
            var detail = default(Detail);
            var status = Native.Macwilliams(q, Nu(n), k, a, (nuint)a.Length, buf, (nuint)buf.Length, ref detail);
            if (status == 0)
            {
                return buf[..Len(n + 1)];
            }

            cap = Native.NextCapacity(status, in detail, cap);
        }
    }

    /// <summary>Degree of a polynomial; found is 0 for the zero polynomial (dimensionless).</summary>
    public static Degree PolyDegree(ReadOnlySpan<uint> a)
    {
        var detail = default(Detail);
        var status = Native.PolyDegree(a, (nuint)a.Length, out var value, out var found, ref detail);
        Native.Check(status, in detail);
        return new Degree((int)value, found != 0);
    }

    /// <summary>Scale a polynomial by a constant over GF(p); `out_len` is the trimmed length.</summary>
    public static uint[] PolyScale(uint field, ReadOnlySpan<uint> a, uint c)
    {
        for (var cap = Native.InitialCapacity; ;)
        {
            var buf = new uint[cap];
            var detail = default(Detail);
            var status = Native.PolyScale(field, a, (nuint)a.Length, c, buf, (nuint)buf.Length, out var outLen, ref detail);
            if (status == 0)
            {
                return buf[..Len(outLen)];
            }

            cap = Native.NextCapacity(status, in detail, cap);
        }
    }

    /// <summary>Quotient and remainder of a / b over GF(p); lengths are trimmed.</summary>
    public static DivRem PolyDivRem(uint field, ReadOnlySpan<uint> a, ReadOnlySpan<uint> b)
    {
        for (var cap = Native.InitialCapacity; ;)
        {
            var qBuf = new uint[cap];
            var rBuf = new uint[cap];
            var detail = default(Detail);
            var status = Native.PolyDivRem(field, a, (nuint)a.Length, b, (nuint)b.Length, qBuf, (nuint)qBuf.Length, out var qLen, rBuf, (nuint)rBuf.Length, out var rLen, ref detail);
            if (status == 0)
            {
                return new DivRem(qBuf[..Len(qLen)], rBuf[..Len(rLen)]);
            }

            cap = Native.NextCapacity(status, in detail, cap);
        }
    }

    /// <summary>Evaluate a polynomial at x over GF(p).</summary>
    public static uint PolyEval(uint field, ReadOnlySpan<uint> a, uint x)
    {
        var detail = default(Detail);
        var status = Native.PolyEval(field, a, (nuint)a.Length, x, out var value, ref detail);
        Native.Check(status, in detail);
        return value;
    }

    /// <summary>Product a * b modulo m over GF(p); `out_len` is the trimmed length.</summary>
    public static uint[] PolyMulMod(uint field, ReadOnlySpan<uint> a, ReadOnlySpan<uint> b, ReadOnlySpan<uint> m)
    {
        for (var cap = Native.InitialCapacity; ;)
        {
            var buf = new uint[cap];
            var detail = default(Detail);
            var status = Native.PolyMulMod(field, a, (nuint)a.Length, b, (nuint)b.Length, m, (nuint)m.Length, buf, (nuint)buf.Length, out var outLen, ref detail);
            if (status == 0)
            {
                return buf[..Len(outLen)];
            }

            cap = Native.NextCapacity(status, in detail, cap);
        }
    }

    /// <summary>Power a^e modulo m over GF(p); `out_len` is the trimmed length.</summary>
    public static uint[] PolyPowMod(uint field, ReadOnlySpan<uint> a, ulong e, ReadOnlySpan<uint> m)
    {
        for (var cap = Native.InitialCapacity; ;)
        {
            var buf = new uint[cap];
            var detail = default(Detail);
            var status = Native.PolyPowMod(field, a, (nuint)a.Length, e, m, (nuint)m.Length, buf, (nuint)buf.Length, out var outLen, ref detail);
            if (status == 0)
            {
                return buf[..Len(outLen)];
            }

            cap = Native.NextCapacity(status, in detail, cap);
        }
    }

    /// <summary>BCH generator polynomial bit mask of the narrow-sense code over GF(2^m); out is a bit mask (dimensionless).</summary>
    public static ulong BchGenerator(uint m, uint prim, uint t)
    {
        var detail = default(Detail);
        var status = Native.BchGenerator(m, prim, t, out var value, ref detail);
        Native.Check(status, in detail);
        return value;
    }

    /// <summary>BCH message length k of the narrow-sense code; out is a count (dimensionless).</summary>
    public static uint BchDimension(uint m, uint prim, uint t)
    {
        var detail = default(Detail);
        var status = Native.BchDimension(m, prim, t, out var value, ref detail);
        Native.Check(status, in detail);
        return value;
    }

    /// <summary>Systematic BCH encoding of a message bit mask; out is a codeword bit mask (dimensionless).</summary>
    public static ulong BchEncode(uint m, uint prim, uint t, ulong message)
    {
        var detail = default(Detail);
        var status = Native.BchEncode(m, prim, t, message, out var value, ref detail);
        Native.Check(status, in detail);
        return value;
    }

    /// <summary>The 2t syndromes of a received word; the first 2t entries of out are written (dimensionless).</summary>
    public static uint[] BchSyndromes(uint m, uint prim, uint t, ulong word)
    {
        for (var cap = Native.InitialCapacity; ;)
        {
            var buf = new uint[cap];
            var detail = default(Detail);
            var status = Native.BchSyndromes(m, prim, t, word, buf, (nuint)buf.Length, ref detail);
            if (status == 0)
            {
                return buf[..Len(2UL * t)];
            }

            cap = Native.NextCapacity(status, in detail, cap);
        }
    }

    /// <summary>Both generators of the binary quadratic-residue code of length n (bit masks).</summary>
    public static QrGenerators QrGenerators(uint n)
    {
        var detail = default(Detail);
        var status = Native.QrGenerators(n, out var value, ref detail);
        Native.Check(status, in detail);
        return value;
    }

    /// <summary>Systematic encoding with a cyclic generator bit mask; out is a codeword bit mask (dimensionless).</summary>
    public static ulong CyclicEncode(uint n, ulong g, ulong message)
    {
        var detail = default(Detail);
        var status = Native.CyclicEncode(n, g, message, out var value, ref detail);
        Native.Check(status, in detail);
        return value;
    }

    /// <summary>Bounded-distance BCH decoding of a received word (bit masks and a count).</summary>
    public static BinaryDecoded BchDecode(uint m, uint prim, uint t, ulong word)
    {
        var detail = default(Detail);
        var status = Native.BchDecode(m, prim, t, word, out var value, ref detail);
        Native.Check(status, in detail);
        return value;
    }

    /// <summary>Volume of a Hamming ball of radius r in the space of length n over q symbols (dimensionless count).</summary>
    public static U128 SphereVolume(uint q, uint n, uint r)
    {
        var detail = default(Detail);
        var status = Native.SphereVolume(q, n, r, out var value, ref detail);
        Native.Check(status, in detail);
        return value;
    }

    /// <summary>Binary Plotkin upper bound on the number of codewords (dimensionless count).</summary>
    public static U128 PlotkinBound(uint n, uint d)
    {
        var detail = default(Detail);
        var status = Native.PlotkinBound(n, d, out var value, ref detail);
        Native.Check(status, in detail);
        return value;
    }

    /// <summary>Griesmer lower bound on the length of a linear code (dimensionless count).</summary>
    public static ulong GriesmerLength(uint q, uint k, ulong d)
    {
        var detail = default(Detail);
        var status = Native.GriesmerLength(q, k, d, out var value, ref detail);
        Native.Check(status, in detail);
        return value;
    }

    /// <summary>Hamming codeword bit mask with parity at power-of-two positions.</summary>
    public static ulong HammingEncode(uint r, ulong message)
    {
        var detail = default(Detail);
        var status = Native.HammingEncode(r, message, out var value, ref detail);
        Native.Check(status, in detail);
        return value;
    }

    /// <summary>Hamming syndrome as an unsigned integer.</summary>
    public static uint HammingSyndrome(uint r, ulong word)
    {
        var detail = default(Detail);
        var status = Native.HammingSyndrome(r, word, out var value, ref detail);
        Native.Check(status, in detail);
        return value;
    }

    /// <summary>Hamming decoding with codeword, message and corrected bit count.</summary>
    public static BinaryDecoded HammingDecode(uint r, ulong word)
    {
        var detail = default(Detail);
        var status = Native.HammingDecode(r, word, out var value, ref detail);
        Native.Check(status, in detail);
        return value;
    }

    /// <summary>Extended Hamming codeword bit mask with overall parity.</summary>
    public static ulong ExtendedHammingEncode(uint r, ulong message)
    {
        var detail = default(Detail);
        var status = Native.ExtendedHammingEncode(r, message, out var value, ref detail);
        Native.Check(status, in detail);
        return value;
    }

    /// <summary>Extended Hamming decoding, detecting double errors.</summary>
    public static BinaryDecoded ExtendedHammingDecode(uint r, ulong word)
    {
        var detail = default(Detail);
        var status = Native.ExtendedHammingDecode(r, word, out var value, ref detail);
        Native.Check(status, in detail);
        return value;
    }

    /// <summary>Test irreducibility; f is lowest-degree-first coefficients, out is 0 or 1.</summary>
    public static bool IsIrreducible(uint field, ReadOnlySpan<uint> f)
    {
        var detail = default(Detail);
        var status = Native.IsIrreducible(field, f, (nuint)f.Length, out var value, ref detail);
        Native.Check(status, in detail);
        return value != 0;
    }

    /// <summary>Order of x modulo f over GF(field); f is lowest-degree-first coefficients.</summary>
    public static ulong OrderOfX(uint field, ReadOnlySpan<uint> f)
    {
        var detail = default(Detail);
        var status = Native.OrderOfX(field, f, (nuint)f.Length, out var value, ref detail);
        Native.Check(status, in detail);
        return value;
    }

    /// <summary>Test primitivity; f is lowest-degree-first coefficients, out is 0 or 1.</summary>
    public static bool IsPrimitive(uint field, ReadOnlySpan<uint> f)
    {
        var detail = default(Detail);
        var status = Native.IsPrimitive(field, f, (nuint)f.Length, out var value, ref detail);
        Native.Check(status, in detail);
        return value != 0;
    }

    /// <summary>First monic irreducible of degree m; out holds coefficients, `out_len` the written count.</summary>
    public static uint[] FirstIrreducible(uint field, ulong m)
    {
        for (var cap = Native.InitialCapacity; ;)
        {
            var buf = new uint[cap];
            var detail = default(Detail);
            var status = Native.FirstIrreducible(field, Nu(m), buf, (nuint)buf.Length, out var outLen, ref detail);
            if (status == 0)
            {
                return buf[..Len(outLen)];
            }

            cap = Native.NextCapacity(status, in detail, cap);
        }
    }

    /// <summary>First monic primitive of degree m; out holds coefficients, `out_len` the written count.</summary>
    public static uint[] FirstPrimitive(uint field, ulong m)
    {
        for (var cap = Native.InitialCapacity; ;)
        {
            var buf = new uint[cap];
            var detail = default(Detail);
            var status = Native.FirstPrimitive(field, Nu(m), buf, (nuint)buf.Length, out var outLen, ref detail);
            if (status == 0)
            {
                return buf[..Len(outLen)];
            }

            cap = Native.NextCapacity(status, in detail, cap);
        }
    }

    /// <summary>Number of monic irreducibles of degree m, as low and high 64-bit halves.</summary>
    public static U128 CountIrreducible(uint field, ulong m)
    {
        var detail = default(Detail);
        var status = Native.CountIrreducible(field, Nu(m), out var value, ref detail);
        Native.Check(status, in detail);
        return value;
    }

    /// <summary>Number of monic primitive polynomials of degree m.</summary>
    public static ulong CountPrimitive(uint field, ulong m)
    {
        var detail = default(Detail);
        var status = Native.CountPrimitive(field, Nu(m), out var value, ref detail);
        Native.Check(status, in detail);
        return value;
    }

    /// <summary>Dimension of the binary Reed-Muller code RM(r,m), in bits.</summary>
    public static uint RmDimension(uint r, uint m)
    {
        var detail = default(Detail);
        var status = Native.RmDimension(r, m, out var value, ref detail);
        Native.Check(status, in detail);
        return value;
    }

    /// <summary>Reed-Muller generator bit masks; `rows_len` is the written count, unused rows are zero.</summary>
    public static ulong[] RmGenerator(uint r, uint m)
    {
        for (var cap = Native.InitialCapacity; ;)
        {
            var buf = new ulong[cap];
            var detail = default(Detail);
            var status = Native.RmGenerator(r, m, buf, (nuint)buf.Length, out var outLen, ref detail);
            if (status == 0)
            {
                return buf[..Len(outLen)];
            }

            cap = Native.NextCapacity(status, in detail, cap);
        }
    }

    /// <summary>Reed-Muller encoding of message bits into a codeword bit mask.</summary>
    public static ulong RmEncode(uint r, uint m, ulong message)
    {
        var detail = default(Detail);
        var status = Native.RmEncode(r, m, message, out var value, ref detail);
        Native.Check(status, in detail);
        return value;
    }

    /// <summary>Reed-Muller majority decoding with codeword, message and differing bit count.</summary>
    public static BinaryDecoded RmDecode(uint r, uint m, ulong word)
    {
        var detail = default(Detail);
        var status = Native.RmDecode(r, m, word, out var value, ref detail);
        Native.Check(status, in detail);
        return value;
    }

    /// <summary>First-order Reed-Muller maximum-likelihood decoding of a word bit mask.</summary>
    public static BinaryDecoded Rm1DecodeMl(uint m, ulong word)
    {
        var detail = default(Detail);
        var status = Native.Rm1DecodeMl(m, word, out var value, ref detail);
        Native.Check(status, in detail);
        return value;
    }

    /// <summary>First-order soft decoding; soft contains 2^m signed integer samples, positive for bit zero.</summary>
    public static BinaryDecoded Rm1DecodeSoft(uint m, ReadOnlySpan<int> soft)
    {
        var detail = default(Detail);
        var status = Native.Rm1DecodeSoft(m, soft, (nuint)soft.Length, out var value, ref detail);
        Native.Check(status, in detail);
        return value;
    }

    /// <summary>Sum of polynomials over GF(p); `out_len` is the trimmed length.</summary>
    public static uint[] PolyAdd(uint field, ReadOnlySpan<uint> a, ReadOnlySpan<uint> b)
    {
        for (var cap = Native.InitialCapacity; ;)
        {
            var buf = new uint[cap];
            var detail = default(Detail);
            var status = Native.PolyAdd(field, a, (nuint)a.Length, b, (nuint)b.Length, buf, (nuint)buf.Length, out var outLen, ref detail);
            if (status == 0)
            {
                return buf[..Len(outLen)];
            }

            cap = Native.NextCapacity(status, in detail, cap);
        }
    }

    /// <summary>Difference of polynomials over GF(p); `out_len` is the trimmed length.</summary>
    public static uint[] PolySub(uint field, ReadOnlySpan<uint> a, ReadOnlySpan<uint> b)
    {
        for (var cap = Native.InitialCapacity; ;)
        {
            var buf = new uint[cap];
            var detail = default(Detail);
            var status = Native.PolySub(field, a, (nuint)a.Length, b, (nuint)b.Length, buf, (nuint)buf.Length, out var outLen, ref detail);
            if (status == 0)
            {
                return buf[..Len(outLen)];
            }

            cap = Native.NextCapacity(status, in detail, cap);
        }
    }

    /// <summary>Product of polynomials over GF(p); `out_len` is the trimmed length.</summary>
    public static uint[] PolyMul(uint field, ReadOnlySpan<uint> a, ReadOnlySpan<uint> b)
    {
        for (var cap = Native.InitialCapacity; ;)
        {
            var buf = new uint[cap];
            var detail = default(Detail);
            var status = Native.PolyMul(field, a, (nuint)a.Length, b, (nuint)b.Length, buf, (nuint)buf.Length, out var outLen, ref detail);
            if (status == 0)
            {
                return buf[..Len(outLen)];
            }

            cap = Native.NextCapacity(status, in detail, cap);
        }
    }

    /// <summary>Remainder of a / b over GF(p); `out_len` is the trimmed length.</summary>
    public static uint[] PolyRem(uint field, ReadOnlySpan<uint> a, ReadOnlySpan<uint> b)
    {
        for (var cap = Native.InitialCapacity; ;)
        {
            var buf = new uint[cap];
            var detail = default(Detail);
            var status = Native.PolyRem(field, a, (nuint)a.Length, b, (nuint)b.Length, buf, (nuint)buf.Length, out var outLen, ref detail);
            if (status == 0)
            {
                return buf[..Len(outLen)];
            }

            cap = Native.NextCapacity(status, in detail, cap);
        }
    }

    /// <summary>Monic greatest common divisor over GF(p); `out_len` is the trimmed length.</summary>
    public static uint[] PolyGcd(uint field, ReadOnlySpan<uint> a, ReadOnlySpan<uint> b)
    {
        for (var cap = Native.InitialCapacity; ;)
        {
            var buf = new uint[cap];
            var detail = default(Detail);
            var status = Native.PolyGcd(field, a, (nuint)a.Length, b, (nuint)b.Length, buf, (nuint)buf.Length, out var outLen, ref detail);
            if (status == 0)
            {
                return buf[..Len(outLen)];
            }

            cap = Native.NextCapacity(status, in detail, cap);
        }
    }

    /// <summary>Monic scaling of a polynomial over GF(p); `out_len` is the trimmed length.</summary>
    public static uint[] PolyMonic(uint field, ReadOnlySpan<uint> a)
    {
        for (var cap = Native.InitialCapacity; ;)
        {
            var buf = new uint[cap];
            var detail = default(Detail);
            var status = Native.PolyMonic(field, a, (nuint)a.Length, buf, (nuint)buf.Length, out var outLen, ref detail);
            if (status == 0)
            {
                return buf[..Len(outLen)];
            }

            cap = Native.NextCapacity(status, in detail, cap);
        }
    }

    /// <summary>Derivative of a polynomial over GF(p); `out_len` is the trimmed length.</summary>
    public static uint[] PolyDerivative(uint field, ReadOnlySpan<uint> a)
    {
        for (var cap = Native.InitialCapacity; ;)
        {
            var buf = new uint[cap];
            var detail = default(Detail);
            var status = Native.PolyDerivative(field, a, (nuint)a.Length, buf, (nuint)buf.Length, out var outLen, ref detail);
            if (status == 0)
            {
                return buf[..Len(outLen)];
            }

            cap = Native.NextCapacity(status, in detail, cap);
        }
    }

    /// <summary>Singleton upper bound on the number of codewords (dimensionless count).</summary>
    public static U128 SingletonBound(uint q, uint n, uint d)
    {
        var detail = default(Detail);
        var status = Native.SingletonBound(q, n, d, out var value, ref detail);
        Native.Check(status, in detail);
        return value;
    }

    /// <summary>Hamming upper bound on the number of codewords (dimensionless count).</summary>
    public static U128 HammingBound(uint q, uint n, uint d)
    {
        var detail = default(Detail);
        var status = Native.HammingBound(q, n, d, out var value, ref detail);
        Native.Check(status, in detail);
        return value;
    }

    /// <summary>Gilbert-Varshamov lower bound on the number of codewords (dimensionless count).</summary>
    public static U128 GilbertVarshamovBound(uint q, uint n, uint d)
    {
        var detail = default(Detail);
        var status = Native.GilbertVarshamovBound(q, n, d, out var value, ref detail);
        Native.Check(status, in detail);
        return value;
    }

}
