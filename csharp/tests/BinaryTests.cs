using RiceMath.FiniteFieldsCodes;

namespace RiceMath.FiniteFieldsCodes.Tests;

/// <summary>Tests of GF(2^m), Reed-Solomon over GF(2^m) and the number-theoretic transform.</summary>
internal static class BinaryTests
{
    private static ushort[] Symbols(string text) =>
        text == "-" ? [] : text.Split(',').Select(ushort.Parse).ToArray();

    private static string Join<T>(IEnumerable<T> items) => string.Join(",", items);

    private static string[] Words(string text) =>
        text.Split(';').Select(part => part[(part.IndexOf('=') + 1)..]).ToArray();

    /// <summary>Replay every row of tests/data/rs_gf2m.tsv and compare the result text.</summary>
    internal static void Gf2mRs2m(string path)
    {
        var count = 0;
        foreach (var line in File.ReadAllLines(path))
        {
            if (line.StartsWith('#') || line.StartsWith("kind", StringComparison.Ordinal) || line.StartsWith("prim\t", StringComparison.Ordinal))
            {
                continue;
            }

            var c = line.Split('\t');
            var m = ulong.Parse(c[1]);
            var poly = uint.Parse(c[2]);
            var fr = ulong.Parse(c[3]);
            var n = ulong.Parse(c[4]);
            var k = ulong.Parse(c[5]);
            string got;
            switch (c[0])
            {
                case "mul":
                    got = FieldsAndCodes.Gf2mMul(m, poly, ushort.Parse(c[6]), ushort.Parse(c[7])).ToString();
                    break;
                case "inv":
                    got = FieldsAndCodes.Gf2mInv(m, poly, ushort.Parse(c[6])).ToString();
                    break;
                case "pow":
                    got = FieldsAndCodes.Gf2mPow(m, poly, ushort.Parse(c[6]), ulong.Parse(c[7])).ToString();
                    break;
                case "gen":
                    got = Join(FieldsAndCodes.Rs2mGenerator(m, poly, n - k, fr));
                    break;
                case "enc":
                    got = Join(FieldsAndCodes.Rs2mEncode(m, poly, n, k, fr, Symbols(c[6])));
                    if (m == 8)
                    {
                        var bytes = FieldsAndCodes.Rs2mEncodeBytes(m, poly, n, k, fr, Symbols(c[6]).Select(s => (byte)s).ToArray());
                        Program.Require(Join(bytes) == got, "encode_bytes differs: " + line);
                    }

                    break;
                case "syn":
                    got = Join(FieldsAndCodes.Rs2mSyndromes(m, poly, n, k, fr, Symbols(c[6])));
                    break;
                default:
                    got = DecodeRow(c, m, poly, [n, k, fr]);
                    break;
            }

            Program.Require(got == c[8], $"{c[0]} row: expected {c[8]}, got {got}: {line}");
            count++;
        }

        Program.Require(count > 1000, "Too few rows");
        var tables = FieldsAndCodes.Gf2mFillTables(4, 19);
        Program.Require(tables.Exp.Length == 16 && tables.Log.Length == 16, "Table length");
        Program.Require(FieldsAndCodes.Gf2mMulTables(4, 19, tables.Exp, tables.Log, 7, 9) == FieldsAndCodes.Gf2mMul(4, 19, 7, 9), "Table product");
        Program.Require(FieldsAndCodes.Gf2mAdd(4, 19, 7, 9) == 14, "Sum");
        Console.WriteLine($"C# gf2m_rs2m replay: {count} rows");
        InvalidInputs();
    }

    private static string DecodeRow(string[] c, ulong m, uint poly, ulong[] code)
    {
        var word = Symbols(c[6]);
        var erasures = c[7] == "-" ? [] : c[7].Split(',').Select(s => (nuint)ulong.Parse(s)).ToArray();
        try
        {
            var decoded = FieldsAndCodes.Rs2mDecode(m, poly, code[0], code[1], code[2], word, erasures);
            if (m == 8)
            {
                var bytes = FieldsAndCodes.Rs2mDecodeBytes(m, poly, code[0], code[1], code[2], word.Select(s => (byte)s).ToArray(), erasures);
                Program.Require(Join(bytes.Bytes) == Join(decoded.Symbols), "decode_bytes differs");
            }

            return Join(decoded.Symbols);
        }
        catch (FiniteFieldsCodesException error) when (error.Kind == ErrorKind.DecodingFailure)
        {
            return "FAIL";
        }
    }

    private static void InvalidInputs()
    {
        var bad = Program.Assert<FiniteFieldsCodesException>(() => FieldsAndCodes.Gf2mMul(4, 19, 99, 1));
        Program.Require(bad.Kind == ErrorKind.InvalidInput && bad.Field.Length > 0, "gf2m_mul error: " + bad);
        Program.Assert<FiniteFieldsCodesException>(() => FieldsAndCodes.Gf2mInv(4, 19, 0));
        Program.Assert<FiniteFieldsCodesException>(() => FieldsAndCodes.Rs2mGenerator(4, 19, 0, 0));
        Program.Assert<FiniteFieldsCodesException>(() => FieldsAndCodes.Rs2mEncode(4, 19, 15, 11, 0, new ushort[10]));
        Program.Assert<FiniteFieldsCodesException>(() => FieldsAndCodes.Rs2mEncodeBytes(4, 19, 15, 11, 0, new byte[11]));
        Program.Assert<FiniteFieldsCodesException>(() => FieldsAndCodes.Rs2mSyndromes(4, 19, 15, 11, 0, new ushort[3]));
    }

    /// <summary>Replay every row of tests/data/ntt.tsv and compare the result text.</summary>
    internal static void Ntt(string path)
    {
        var count = 0;
        foreach (var line in File.ReadAllLines(path))
        {
            if (line.StartsWith('#') || line.StartsWith("function", StringComparison.Ordinal))
            {
                continue;
            }

            var c = line.Split('\t');
            var name = c[0][(c[0].IndexOf(':') + 2)..];
            var values = Words(c[2]);
            var field = uint.Parse(values[0]);
            Func<uint[]> call = name switch
            {
                "ntt" => () => FieldsAndCodes.Ntt(field, List(values[2]), uint.Parse(values[1])),
                "intt" => () => FieldsAndCodes.Intt(field, List(values[2]), uint.Parse(values[1])),
                _ => () => FieldsAndCodes.ConvolveMod(field, List(values[1]), List(values[2])),
            };
            if (c[3] != "-")
            {
                var expected = c[3].Split(':');
                var error = Program.Assert<FiniteFieldsCodesException>(() => call());
                Program.Require(error.Kind.ToString() == expected[0] && error.Field == expected[1], $"{name}: expected {c[3]}, got {error.Kind}:{error.Field}");
            }
            else
            {
                var got = call();
                Program.Require($"out=[{Join(got)}]" == c[4], $"{name}: expected {c[4]}, got {Join(got)}: {line}");
            }

            count++;
        }

        Program.Require(count > 100, "Too few rows");
        var root = FieldsAndCodes.NttRoot(17, 4);
        Program.Require(Join(FieldsAndCodes.Intt(17, FieldsAndCodes.Ntt(17, [1, 2, 3, 4], root), root)) == "1,2,3,4", "Round trip");
        Program.Require(Join(FieldsAndCodes.ConvolveCyclicMod(17, [1, 2, 0, 0], [3, 0, 0, 0])) == "3,6,0,0", "Cyclic");
        Program.Assert<FiniteFieldsCodesException>(() => FieldsAndCodes.Ntt(15, [1, 2], 1));
        Program.Assert<FiniteFieldsCodesException>(() => FieldsAndCodes.ConvolveMod(15, [1], [1]));
        Console.WriteLine($"C# ntt replay: {count} rows");
    }

    private static uint[] List(string text) =>
        text == "[]" ? [] : text.Trim('[', ']').Split(',').Select(uint.Parse).ToArray();

    /// <summary>A header with one more function must fail the coverage test and name it.</summary>
    internal static void CoverageNamesTheMissingFunction(string root)
    {
        var header = Path.Combine(root, "capi/include/ricemath_finitefieldscodes.h");
        var copy = Path.Combine(Path.GetTempPath(), "ffc-coverage-" + Environment.ProcessId + ".h");
        File.WriteAllText(copy, File.ReadAllText(header) + "\nint32_t rm_finitefieldscodes_gf2m_nothing(void);\n");
        try
        {
            var error = Program.Assert<InvalidOperationException>(() => Program.Coverage(copy, Path.Combine(root, "csharp/README.md")));
            Program.Require(error.Message.Contains("gf2m_nothing", StringComparison.Ordinal), "The failure does not name the function: " + error.Message);
        }
        finally
        {
            File.Delete(copy);
        }
    }
}
