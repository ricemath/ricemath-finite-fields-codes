using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RiceMath.FiniteFieldsCodes;

[InlineArray(32)]
internal struct Bytes32
{
    public byte Element;
}

[InlineArray(128)]
internal struct Bytes128
{
    public byte Element;
}

[InlineArray(65)]
internal struct Coefficients65
{
    public uint Element;
}

/// <summary>The caller-owned C diagnostic.</summary>
[StructLayout(LayoutKind.Sequential)]
internal struct Detail
{
    public int Code;
    public uint Set;
    public ulong Expected;
    public ulong Found;
    public ulong Index;
    public double ExpectedValue;
    public double FoundValue;
    public Bytes32 Field;
    public Bytes128 Reason;
}

/// <summary>One factor as the C library writes it.</summary>
[StructLayout(LayoutKind.Sequential)]
internal struct NativeFactor
{
    public uint Multiplicity;
    public nuint Length;
    public Coefficients65 Coefficients;
}

/// <summary>The calls into the C library, the loader and the shared helpers.</summary>
internal static partial class Native
{
    internal const string Lib = "ricemath_finite_fields_codes_capi";
    internal const string EnvironmentVariable = "RICEMATH_FINITE_FIELDS_CODES_LIB";
    internal const int InitialCapacity = 129;
    private const int MaxCapacity = 1 << 22;

    static Native()
    {
        NativeLibrary.SetDllImportResolver(typeof(Native).Assembly, Resolve);
    }

    /// <summary>The file name of the C library on this system.</summary>
    internal static string FileName()
    {
        if (OperatingSystem.IsWindows())
        {
            return Lib + ".dll";
        }

        return OperatingSystem.IsMacOS() ? "lib" + Lib + ".dylib" : "lib" + Lib + ".so";
    }

    /// <summary>The text of the error when the C library cannot be loaded.</summary>
    internal static string MissingMessage() =>
        $"Cannot load the C library. Set the environment variable {EnvironmentVariable} to the full path of the file {FileName()}, "
        + $"or put {FileName()} in the runtimes/{RuntimeInformation.RuntimeIdentifier}/native folder beside the application, or install it where the system finds it.";

    private static IntPtr Resolve(string name, System.Reflection.Assembly assembly, DllImportSearchPath? searchPath)
    {
        if (name != Lib)
        {
            return IntPtr.Zero;
        }

        var file = FileName();
        var fromEnvironment = Environment.GetEnvironmentVariable(EnvironmentVariable);
        if (!string.IsNullOrEmpty(fromEnvironment) && NativeLibrary.TryLoad(fromEnvironment, out var handle))
        {
            return handle;
        }

        var baseFolder = AppContext.BaseDirectory;
        foreach (var path in new[]
        {
            Path.Combine(baseFolder, "runtimes", RuntimeInformation.RuntimeIdentifier, "native", file),
            Path.Combine(baseFolder, file),
        })
        {
            if (File.Exists(path) && NativeLibrary.TryLoad(path, out handle))
            {
                return handle;
            }
        }

        if (NativeLibrary.TryLoad(file, assembly, searchPath, out handle) || NativeLibrary.TryLoad(Lib, assembly, searchPath, out handle))
        {
            return handle;
        }

        throw new DllNotFoundException(MissingMessage());
    }

    /// <summary>Throw the exception for a C status other than success.</summary>
    internal static void Check(int status, in Detail detail)
    {
        if (status != 0)
        {
            throw new FiniteFieldsCodesException(status, in detail);
        }
    }

    /// <summary>Return the next output capacity after a failed call, or throw for any other failure.</summary>
    internal static int NextCapacity(int status, in Detail detail, int capacity)
    {
        if ((status & 255) == 2 && capacity < MaxCapacity)
        {
            var wanted = (detail.Set & 1) != 0 && detail.Expected > (ulong)capacity ? detail.Expected : (ulong)capacity * 2;
            return (int)Math.Min(wanted, MaxCapacity);
        }

        throw new FiniteFieldsCodesException(status, in detail);
    }

    internal static nuint Nu(ulong value) => checked((nuint)value);

    internal static int Len(ulong value) => checked((int)value);

    internal static int Len(nuint value) => checked((int)value);

    internal static Factor[] ToFactors(NativeFactor[] items, int count)
    {
        var result = new Factor[count];
        for (var i = 0; i < count; i++)
        {
            ReadOnlySpan<uint> all = items[i].Coefficients;
            result[i] = new Factor(items[i].Multiplicity, all[..Len(items[i].Length)].ToArray());
        }

        return result;
    }

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_is_prime")]
    internal static partial int IsPrime(uint n, out uint result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_rs_generator")]
    internal static partial int RsGenerator(uint field, nuint n, nuint k, uint alpha, Span<uint> result, nuint out_cap, out nuint out_len, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_rs_encode")]
    internal static partial int RsEncode(uint field, nuint n, nuint k, uint alpha, ReadOnlySpan<uint> message, nuint message_len, Span<uint> result, nuint out_cap, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_rs_syndromes")]
    internal static partial int RsSyndromes(uint field, nuint n, nuint k, uint alpha, ReadOnlySpan<uint> word, nuint word_len, Span<uint> result, nuint out_cap, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_rs_decode")]
    internal static partial int RsDecode(uint field, nuint n, nuint k, uint alpha, ReadOnlySpan<uint> word, nuint word_len, Span<uint> result, nuint out_cap, out nuint out_errors, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_rs_decode_erasures")]
    internal static partial int RsDecodeErasures(uint field, nuint n, nuint k, uint alpha, ReadOnlySpan<uint> word, nuint word_len, ReadOnlySpan<nuint> erasures, nuint erasures_len, Span<uint> result, nuint out_cap, out nuint out_errors, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_squarefree_factorization")]
    internal static partial int SquarefreeFactorization(uint field, ReadOnlySpan<uint> f, nuint f_len, Span<NativeFactor> result, nuint out_cap, out nuint out_len, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_distinct_degree_factorization")]
    internal static partial int DistinctDegreeFactorization(uint field, ReadOnlySpan<uint> f, nuint f_len, Span<NativeFactor> result, nuint out_cap, out nuint out_len, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_equal_degree_factorization")]
    internal static partial int EqualDegreeFactorization(uint field, ReadOnlySpan<uint> f, nuint f_len, nuint d, Span<NativeFactor> result, nuint out_cap, out nuint out_len, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_factor")]
    internal static partial int Factor(uint field, ReadOnlySpan<uint> f, nuint f_len, Span<NativeFactor> result, nuint out_cap, out nuint out_len, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_weight_distribution")]
    internal static partial int WeightDistribution(uint field, nuint n, nuint k, ReadOnlySpan<uint> generator, nuint generator_len, Span<ulong> result, nuint out_cap, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_krawtchouk")]
    internal static partial int Krawtchouk(uint q, uint n, uint j, uint x, out I128 result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_macwilliams")]
    internal static partial int Macwilliams(uint q, nuint n, uint k, ReadOnlySpan<ulong> a, nuint a_len, Span<ulong> result, nuint out_cap, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_poly_degree")]
    internal static partial int PolyDegree(ReadOnlySpan<uint> a, nuint a_len, out nuint result, out int found, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_poly_scale")]
    internal static partial int PolyScale(uint field, ReadOnlySpan<uint> a, nuint a_len, uint c, Span<uint> result, nuint out_cap, out nuint out_len, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_poly_div_rem")]
    internal static partial int PolyDivRem(uint field, ReadOnlySpan<uint> a, nuint a_len, ReadOnlySpan<uint> b, nuint b_len, Span<uint> q, nuint q_cap, out nuint q_len, Span<uint> r, nuint r_cap, out nuint r_len, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_poly_eval")]
    internal static partial int PolyEval(uint field, ReadOnlySpan<uint> a, nuint a_len, uint x, out uint result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_poly_mul_mod")]
    internal static partial int PolyMulMod(uint field, ReadOnlySpan<uint> a, nuint a_len, ReadOnlySpan<uint> b, nuint b_len, ReadOnlySpan<uint> m, nuint m_len, Span<uint> result, nuint out_cap, out nuint out_len, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_poly_pow_mod")]
    internal static partial int PolyPowMod(uint field, ReadOnlySpan<uint> a, nuint a_len, ulong e, ReadOnlySpan<uint> m, nuint m_len, Span<uint> result, nuint out_cap, out nuint out_len, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_bch_generator")]
    internal static partial int BchGenerator(uint m, uint prim, uint t, out ulong result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_bch_dimension")]
    internal static partial int BchDimension(uint m, uint prim, uint t, out uint result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_bch_encode")]
    internal static partial int BchEncode(uint m, uint prim, uint t, ulong message, out ulong result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_bch_syndromes")]
    internal static partial int BchSyndromes(uint m, uint prim, uint t, ulong word, Span<uint> result, nuint out_cap, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_qr_generators")]
    internal static partial int QrGenerators(uint n, out QrGenerators result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_cyclic_encode")]
    internal static partial int CyclicEncode(uint n, ulong g, ulong message, out ulong result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_bch_decode")]
    internal static partial int BchDecode(uint m, uint prim, uint t, ulong word, out BinaryDecoded result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_sphere_volume")]
    internal static partial int SphereVolume(uint q, uint n, uint r, out U128 result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_plotkin_bound")]
    internal static partial int PlotkinBound(uint n, uint d, out U128 result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_griesmer_length")]
    internal static partial int GriesmerLength(uint q, uint k, ulong d, out ulong result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_hamming_encode")]
    internal static partial int HammingEncode(uint r, ulong message, out ulong result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_hamming_syndrome")]
    internal static partial int HammingSyndrome(uint r, ulong word, out uint result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_hamming_decode")]
    internal static partial int HammingDecode(uint r, ulong word, out BinaryDecoded result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_extended_hamming_encode")]
    internal static partial int ExtendedHammingEncode(uint r, ulong message, out ulong result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_extended_hamming_decode")]
    internal static partial int ExtendedHammingDecode(uint r, ulong word, out BinaryDecoded result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_is_irreducible")]
    internal static partial int IsIrreducible(uint field, ReadOnlySpan<uint> f, nuint f_len, out int result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_order_of_x")]
    internal static partial int OrderOfX(uint field, ReadOnlySpan<uint> f, nuint f_len, out ulong result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_is_primitive")]
    internal static partial int IsPrimitive(uint field, ReadOnlySpan<uint> f, nuint f_len, out int result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_first_irreducible")]
    internal static partial int FirstIrreducible(uint field, nuint m, Span<uint> result, nuint out_cap, out nuint out_len, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_first_primitive")]
    internal static partial int FirstPrimitive(uint field, nuint m, Span<uint> result, nuint out_cap, out nuint out_len, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_count_irreducible")]
    internal static partial int CountIrreducible(uint field, nuint m, out U128 result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_count_primitive")]
    internal static partial int CountPrimitive(uint field, nuint m, out ulong result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_rm_dimension")]
    internal static partial int RmDimension(uint r, uint m, out uint result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_rm_generator")]
    internal static partial int RmGenerator(uint r, uint m, Span<ulong> rows, nuint rows_cap, out nuint rows_len, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_rm_encode")]
    internal static partial int RmEncode(uint r, uint m, ulong message, out ulong result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_rm_decode")]
    internal static partial int RmDecode(uint r, uint m, ulong word, out BinaryDecoded result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_rm1_decode_ml")]
    internal static partial int Rm1DecodeMl(uint m, ulong word, out BinaryDecoded result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_rm1_decode_soft")]
    internal static partial int Rm1DecodeSoft(uint m, ReadOnlySpan<int> soft, nuint soft_len, out BinaryDecoded result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_poly_add")]
    internal static partial int PolyAdd(uint field, ReadOnlySpan<uint> a, nuint a_len, ReadOnlySpan<uint> b, nuint b_len, Span<uint> result, nuint out_cap, out nuint out_len, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_poly_sub")]
    internal static partial int PolySub(uint field, ReadOnlySpan<uint> a, nuint a_len, ReadOnlySpan<uint> b, nuint b_len, Span<uint> result, nuint out_cap, out nuint out_len, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_poly_mul")]
    internal static partial int PolyMul(uint field, ReadOnlySpan<uint> a, nuint a_len, ReadOnlySpan<uint> b, nuint b_len, Span<uint> result, nuint out_cap, out nuint out_len, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_poly_rem")]
    internal static partial int PolyRem(uint field, ReadOnlySpan<uint> a, nuint a_len, ReadOnlySpan<uint> b, nuint b_len, Span<uint> result, nuint out_cap, out nuint out_len, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_poly_gcd")]
    internal static partial int PolyGcd(uint field, ReadOnlySpan<uint> a, nuint a_len, ReadOnlySpan<uint> b, nuint b_len, Span<uint> result, nuint out_cap, out nuint out_len, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_poly_monic")]
    internal static partial int PolyMonic(uint field, ReadOnlySpan<uint> a, nuint a_len, Span<uint> result, nuint out_cap, out nuint out_len, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_poly_derivative")]
    internal static partial int PolyDerivative(uint field, ReadOnlySpan<uint> a, nuint a_len, Span<uint> result, nuint out_cap, out nuint out_len, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_singleton_bound")]
    internal static partial int SingletonBound(uint q, uint n, uint d, out U128 result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_hamming_bound")]
    internal static partial int HammingBound(uint q, uint n, uint d, out U128 result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_gilbert_varshamov_bound")]
    internal static partial int GilbertVarshamovBound(uint q, uint n, uint d, out U128 result, ref Detail detail);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_error_kind_name")]
    internal static partial nint ErrorKindName(int code);

    [LibraryImport(Lib, EntryPoint = "rm_finitefieldscodes_version")]
    internal static partial nint Version();
}
