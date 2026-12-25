namespace RiceMath.FiniteFieldsCodes;

/// <summary>The exponent and logarithm tables of GF(2^m), each with 2^m entries.</summary>
public readonly record struct Gf2mTables(ushort[] Exp, ushort[] Log);

/// <summary>Corrected 16-bit symbols and the number of symbols that were corrected.</summary>
public readonly record struct DecodedSymbols16(ushort[] Symbols, ulong Errors);

/// <summary>Corrected bytes and the number of bytes that were corrected.</summary>
public readonly record struct DecodedBytes(byte[] Bytes, ulong Errors);

/// <summary>GF(2^m), Reed-Solomon codes over GF(2^m) and the number-theoretic transform.</summary>
public static partial class FieldsAndCodes
{
    /// <summary>`gf2m_add`: sum of two symbols of GF(2^m) (bitwise exclusive or).</summary>
    public static ushort Gf2mAdd(ulong m, uint polynomial, ushort a, ushort b)
    {
        var detail = default(Detail);
        Native.Check(Native.Gf2mAdd(Nu(m), polynomial, a, b, out var value, ref detail), in detail);
        return value;
    }

    /// <summary>`gf2m_mul`: product of two symbols of GF(2^m) modulo the field polynomial.</summary>
    public static ushort Gf2mMul(ulong m, uint polynomial, ushort a, ushort b)
    {
        var detail = default(Detail);
        Native.Check(Native.Gf2mMul(Nu(m), polynomial, a, b, out var value, ref detail), in detail);
        return value;
    }

    /// <summary>`gf2m_pow`: the power a^e in GF(2^m).</summary>
    public static ushort Gf2mPow(ulong m, uint polynomial, ushort a, ulong e)
    {
        var detail = default(Detail);
        Native.Check(Native.Gf2mPow(Nu(m), polynomial, a, e, out var value, ref detail), in detail);
        return value;
    }

    /// <summary>`gf2m_inv`: inverse of a non-zero symbol of GF(2^m).</summary>
    public static ushort Gf2mInv(ulong m, uint polynomial, ushort a)
    {
        var detail = default(Detail);
        Native.Check(Native.Gf2mInv(Nu(m), polynomial, a, out var value, ref detail), in detail);
        return value;
    }

    /// <summary>`gf2m_fill_tables`: the exponent and logarithm tables of GF(2^m).</summary>
    public static Gf2mTables Gf2mFillTables(ulong m, uint polynomial)
    {
        for (var cap = Native.InitialCapacity; ;)
        {
            var exp = new ushort[cap];
            var log = new ushort[cap];
            var detail = default(Detail);
            var status = Native.Gf2mFillTables(Nu(m), polynomial, exp, (nuint)cap, log, (nuint)cap, ref detail);
            if (status == 0)
            {
                var count = Len(1UL << (int)m);
                return new Gf2mTables(exp[..count], log[..count]);
            }

            cap = Native.NextCapacity(status, in detail, cap);
        }
    }

    /// <summary>`gf2m_mul_tables`: product of two symbols by the tables of <see cref="Gf2mFillTables"/>.</summary>
    public static ushort Gf2mMulTables(ulong m, uint polynomial, ReadOnlySpan<ushort> exp, ReadOnlySpan<ushort> log, ushort a, ushort b)
    {
        var detail = default(Detail);
        Native.Check(Native.Gf2mMulTables(Nu(m), polynomial, exp, (nuint)exp.Length, log, (nuint)log.Length, a, b, out var value, ref detail), in detail);
        return value;
    }

    /// <summary>`rs2m_generator`: generator polynomial of a Reed-Solomon code over GF(2^m), lowest power first.</summary>
    public static ushort[] Rs2mGenerator(ulong m, uint polynomial, ulong parity, ulong firstRoot)
    {
        for (var cap = Native.InitialCapacity; ;)
        {
            var buf = new ushort[cap];
            var detail = default(Detail);
            var status = Native.Rs2mGenerator(Nu(m), polynomial, Nu(parity), Nu(firstRoot), buf, (nuint)buf.Length, out var outLen, ref detail);
            if (status == 0)
            {
                return buf[..Native.Len(outLen)];
            }

            cap = Native.NextCapacity(status, in detail, cap);
        }
    }

    /// <summary>`rs2m_encode`: systematic encoding over GF(2^m); the word has n symbols, parity first.</summary>
    public static ushort[] Rs2mEncode(ulong m, uint polynomial, ulong n, ulong k, ulong firstRoot, ReadOnlySpan<ushort> message)
    {
        for (var cap = Native.InitialCapacity; ;)
        {
            var buf = new ushort[cap];
            var scratch = new ushort[Native.ScratchLength(n, k)];
            var detail = default(Detail);
            var status = Native.Rs2mEncode(Nu(m), polynomial, Nu(n), Nu(k), Nu(firstRoot), message, (nuint)message.Length, buf, (nuint)buf.Length, scratch, (nuint)scratch.Length, ref detail);
            if (status == 0)
            {
                return buf[..Len(n)];
            }

            cap = Native.NextCapacity(status, in detail, cap);
        }
    }

    /// <summary>`rs2m_syndromes`: the n-k syndromes of a word over GF(2^m).</summary>
    public static ushort[] Rs2mSyndromes(ulong m, uint polynomial, ulong n, ulong k, ulong firstRoot, ReadOnlySpan<ushort> word)
    {
        for (var cap = Native.InitialCapacity; ;)
        {
            var buf = new ushort[cap];
            var detail = default(Detail);
            var status = Native.Rs2mSyndromes(Nu(m), polynomial, Nu(n), Nu(k), Nu(firstRoot), word, (nuint)word.Length, buf, (nuint)buf.Length, ref detail);
            if (status == 0)
            {
                return buf[..Len(n - k)];
            }

            cap = Native.NextCapacity(status, in detail, cap);
        }
    }

    /// <summary>`rs2m_decode`: decoding over GF(2^m) with errors and erasure positions (from 0).</summary>
    public static DecodedSymbols16 Rs2mDecode(ulong m, uint polynomial, ulong n, ulong k, ulong firstRoot, ReadOnlySpan<ushort> word, ReadOnlySpan<nuint> erasures)
    {
        for (var cap = Native.InitialCapacity; ;)
        {
            var buf = new ushort[cap];
            var scratch = new ushort[Native.ScratchLength(n, k)];
            var detail = default(Detail);
            var status = Native.Rs2mDecode(Nu(m), polynomial, Nu(n), Nu(k), Nu(firstRoot), word, (nuint)word.Length, erasures, (nuint)erasures.Length, buf, (nuint)buf.Length, scratch, (nuint)scratch.Length, out var outErrors, ref detail);
            if (status == 0)
            {
                return new DecodedSymbols16(buf[..Len(n)], (ulong)outErrors);
            }

            cap = Native.NextCapacity(status, in detail, cap);
        }
    }

    /// <summary>`rs2m_encode_bytes`: systematic encoding over GF(2^8) on bytes.</summary>
    public static byte[] Rs2mEncodeBytes(ulong m, uint polynomial, ulong n, ulong k, ulong firstRoot, ReadOnlySpan<byte> message)
    {
        for (var cap = Native.InitialCapacity; ;)
        {
            var buf = new byte[cap];
            var scratch = new ushort[Native.ScratchLength(n, k)];
            var detail = default(Detail);
            var status = Native.Rs2mEncodeBytes(Nu(m), polynomial, Nu(n), Nu(k), Nu(firstRoot), message, (nuint)message.Length, buf, (nuint)buf.Length, scratch, (nuint)scratch.Length, ref detail);
            if (status == 0)
            {
                return buf[..Len(n)];
            }

            cap = Native.NextCapacity(status, in detail, cap);
        }
    }

    /// <summary>`rs2m_syndromes_bytes`: the n-k syndromes of a byte word over GF(2^8).</summary>
    public static ushort[] Rs2mSyndromesBytes(ulong m, uint polynomial, ulong n, ulong k, ulong firstRoot, ReadOnlySpan<byte> word)
    {
        for (var cap = Native.InitialCapacity; ;)
        {
            var buf = new ushort[cap];
            var detail = default(Detail);
            var status = Native.Rs2mSyndromesBytes(Nu(m), polynomial, Nu(n), Nu(k), Nu(firstRoot), word, (nuint)word.Length, buf, (nuint)buf.Length, ref detail);
            if (status == 0)
            {
                return buf[..Len(n - k)];
            }

            cap = Native.NextCapacity(status, in detail, cap);
        }
    }

    /// <summary>`rs2m_decode_bytes`: decoding on bytes over GF(2^8) with erasure positions (from 0).</summary>
    public static DecodedBytes Rs2mDecodeBytes(ulong m, uint polynomial, ulong n, ulong k, ulong firstRoot, ReadOnlySpan<byte> word, ReadOnlySpan<nuint> erasures)
    {
        for (var cap = Native.InitialCapacity; ;)
        {
            var buf = new byte[cap];
            var scratch = new ushort[Native.ScratchLength(n, k)];
            var detail = default(Detail);
            var status = Native.Rs2mDecodeBytes(Nu(m), polynomial, Nu(n), Nu(k), Nu(firstRoot), word, (nuint)word.Length, erasures, (nuint)erasures.Length, buf, (nuint)buf.Length, scratch, (nuint)scratch.Length, out var outErrors, ref detail);
            if (status == 0)
            {
                return new DecodedBytes(buf[..Len(n)], (ulong)outErrors);
            }

            cap = Native.NextCapacity(status, in detail, cap);
        }
    }

    /// <summary>`ntt`: number-theoretic transform of `data` over GF(p) with a primitive root of unity.</summary>
    public static uint[] Ntt(uint field, ReadOnlySpan<uint> data, uint root)
    {
        for (var cap = Native.PowerOfTwoCapacity(data.Length); ;)
        {
            var buf = new uint[cap];
            var detail = default(Detail);
            var status = Native.Ntt(field, data, (nuint)data.Length, root, buf, (nuint)buf.Length, out var outLen, ref detail);
            if (status == 0)
            {
                return buf[..Native.Len(outLen)];
            }

            cap = Native.NextCapacity(status, in detail, cap);
        }
    }

    /// <summary>`intt`: inverse number-theoretic transform of `data` over GF(p).</summary>
    public static uint[] Intt(uint field, ReadOnlySpan<uint> data, uint root)
    {
        for (var cap = Native.PowerOfTwoCapacity(data.Length); ;)
        {
            var buf = new uint[cap];
            var detail = default(Detail);
            var status = Native.Intt(field, data, (nuint)data.Length, root, buf, (nuint)buf.Length, out var outLen, ref detail);
            if (status == 0)
            {
                return buf[..Native.Len(outLen)];
            }

            cap = Native.NextCapacity(status, in detail, cap);
        }
    }

    /// <summary>`convolve_mod`: exact product of two polynomials over GF(p) by the transform.</summary>
    public static uint[] ConvolveMod(uint field, ReadOnlySpan<uint> a, ReadOnlySpan<uint> b)
    {
        for (var cap = Native.PowerOfTwoCapacity(a.Length + b.Length); ;)
        {
            var buf = new uint[cap];
            var scratch = new uint[cap];
            var detail = default(Detail);
            var status = Native.ConvolveMod(field, a, (nuint)a.Length, b, (nuint)b.Length, buf, (nuint)buf.Length, scratch, (nuint)scratch.Length, out var outLen, ref detail);
            if (status == 0)
            {
                return buf[..Native.Len(outLen)];
            }

            cap = Native.NextCapacity(status, in detail, cap);
        }
    }

    /// <summary>`ntt_root`: a root of unity of order n for the transform over GF(p).</summary>
    public static uint NttRoot(uint field, ulong n)
    {
        var detail = default(Detail);
        Native.Check(Native.NttRoot(field, Nu(n), out var value, ref detail), in detail);
        return value;
    }

    /// <summary>`convolve_cyclic_mod`: cyclic convolution of two equal-length power-of-two sequences over GF(p).</summary>
    public static uint[] ConvolveCyclicMod(uint field, ReadOnlySpan<uint> a, ReadOnlySpan<uint> b)
    {
        for (var cap = Native.PowerOfTwoCapacity(a.Length); ;)
        {
            var buf = new uint[cap];
            var scratch = new uint[cap];
            var detail = default(Detail);
            var status = Native.ConvolveCyclicMod(field, a, (nuint)a.Length, b, (nuint)b.Length, buf, (nuint)buf.Length, scratch, (nuint)scratch.Length, out var outLen, ref detail);
            if (status == 0)
            {
                return buf[..Native.Len(outLen)];
            }

            cap = Native.NextCapacity(status, in detail, cap);
        }
    }
}
