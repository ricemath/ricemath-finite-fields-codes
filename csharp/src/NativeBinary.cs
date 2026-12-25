using System.Runtime.InteropServices;

namespace RiceMath.FiniteFieldsCodes;

/// <summary>The calls for GF(2^m), Reed-Solomon over GF(2^m) and the number-theoretic transform.</summary>
internal static partial class Native
{
    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_gf2m_add")]
    internal static partial int Gf2mAdd(nuint m, uint polynomial, ushort a, ushort b, out ushort result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_gf2m_mul")]
    internal static partial int Gf2mMul(nuint m, uint polynomial, ushort a, ushort b, out ushort result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_gf2m_pow")]
    internal static partial int Gf2mPow(nuint m, uint polynomial, ushort a, ulong e, out ushort result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_gf2m_inv")]
    internal static partial int Gf2mInv(nuint m, uint polynomial, ushort a, out ushort result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_gf2m_fill_tables")]
    internal static partial int Gf2mFillTables(nuint m, uint polynomial, Span<ushort> exp, nuint exp_cap, Span<ushort> log, nuint log_cap, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_gf2m_mul_tables")]
    internal static partial int Gf2mMulTables(nuint m, uint polynomial, ReadOnlySpan<ushort> exp, nuint exp_len, ReadOnlySpan<ushort> log, nuint log_len, ushort a, ushort b, out ushort result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_rs2m_generator")]
    internal static partial int Rs2mGenerator(nuint m, uint polynomial, nuint parity, nuint first_root, Span<ushort> result, nuint out_cap, out nuint out_len, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_rs2m_encode")]
    internal static partial int Rs2mEncode(nuint m, uint polynomial, nuint n, nuint k, nuint first_root, ReadOnlySpan<ushort> message, nuint message_len, Span<ushort> result, nuint out_cap, Span<ushort> scratch, nuint scratch_cap, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_rs2m_syndromes")]
    internal static partial int Rs2mSyndromes(nuint m, uint polynomial, nuint n, nuint k, nuint first_root, ReadOnlySpan<ushort> word, nuint word_len, Span<ushort> result, nuint out_cap, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_rs2m_decode")]
    internal static partial int Rs2mDecode(nuint m, uint polynomial, nuint n, nuint k, nuint first_root, ReadOnlySpan<ushort> word, nuint word_len, ReadOnlySpan<nuint> erasures, nuint erasures_len, Span<ushort> result, nuint out_cap, Span<ushort> scratch, nuint scratch_cap, out nuint out_errors, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_rs2m_encode_bytes")]
    internal static partial int Rs2mEncodeBytes(nuint m, uint polynomial, nuint n, nuint k, nuint first_root, ReadOnlySpan<byte> message, nuint message_len, Span<byte> result, nuint out_cap, Span<ushort> scratch, nuint scratch_cap, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_rs2m_syndromes_bytes")]
    internal static partial int Rs2mSyndromesBytes(nuint m, uint polynomial, nuint n, nuint k, nuint first_root, ReadOnlySpan<byte> word, nuint word_len, Span<ushort> result, nuint out_cap, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_rs2m_decode_bytes")]
    internal static partial int Rs2mDecodeBytes(nuint m, uint polynomial, nuint n, nuint k, nuint first_root, ReadOnlySpan<byte> word, nuint word_len, ReadOnlySpan<nuint> erasures, nuint erasures_len, Span<byte> result, nuint out_cap, Span<ushort> scratch, nuint scratch_cap, out nuint out_errors, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_ntt")]
    internal static partial int Ntt(uint field, ReadOnlySpan<uint> data, nuint data_len, uint root, Span<uint> result, nuint out_cap, out nuint out_len, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_intt")]
    internal static partial int Intt(uint field, ReadOnlySpan<uint> data, nuint data_len, uint root, Span<uint> result, nuint out_cap, out nuint out_len, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_convolve_mod")]
    internal static partial int ConvolveMod(uint field, ReadOnlySpan<uint> a, nuint a_len, ReadOnlySpan<uint> b, nuint b_len, Span<uint> result, nuint out_cap, Span<uint> scratch, nuint scratch_cap, out nuint out_len, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_ntt_root")]
    internal static partial int NttRoot(uint field, nuint n, out uint result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_convolve_cyclic_mod")]
    internal static partial int ConvolveCyclicMod(uint field, ReadOnlySpan<uint> a, nuint a_len, ReadOnlySpan<uint> b, nuint b_len, Span<uint> result, nuint out_cap, Span<uint> scratch, nuint scratch_cap, out nuint out_len, ref Detail detail);

    /// <summary>The scratch length for a Reed-Solomon call: 8 (n - k + 1) symbols, the larger of the two needs.</summary>
    internal static int ScratchLength(ulong n, ulong k) => n > k && n - k < (1UL << 16) ? checked(8 * (int)(n - k + 1)) : 8;

    /// <summary>The first output capacity for a transform of this many values: a power of two.</summary>
    internal static int PowerOfTwoCapacity(int length)
    {
        var cap = 128;
        while (cap < length)
        {
            cap *= 2;
        }

        return cap;
    }
}
