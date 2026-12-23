using System.Text.RegularExpressions;
using RiceMath.FiniteFieldsCodes;

namespace RiceMath.FiniteFieldsCodes.Tests;

/// <summary>The values of one replay row, by argument name.</summary>
internal sealed class Args
{
    public Dictionary<string, ulong> Scalars { get; } = new();

    public Dictionary<string, ulong[]> Arrays { get; } = new();

    public ulong S(string name) => Scalars[name];

    public uint[] U32(string name) => Arrays[name].Select(v => unchecked((uint)v)).ToArray();

    public ulong[] U64(string name) => Arrays[name];

    public int[] I32(string name) => Arrays[name].Select(v => unchecked((int)(long)v)).ToArray();

    public nuint[] Z(string name) => Arrays[name].Select(v => checked((nuint)v)).ToArray();
}

/// <summary>The tests: replay, coverage, errors, threads and loader. A failure gives a non-zero exit code.</summary>
internal static class Program
{
    private const string Layouts = """
is_prime:n
rs_generator:field n k alpha
rs_encode:field n k alpha message...
rs_syndromes:field n k alpha word...
rs_decode:field n k alpha word...
rs_decode_erasures:field n k alpha #word word... erasures...
squarefree_factorization:field f...
distinct_degree_factorization:field f...
equal_degree_factorization:field d f...
factor:field f...
weight_distribution:field n k generator...
krawtchouk:q n j x
macwilliams:q n k a...q
poly_degree:a...
poly_add:field #a a... b...
poly_sub:field #a a... b...
poly_mul:field #a a... b...
poly_rem:field #a a... b...
poly_gcd:field #a a... b...
poly_monic:field a...
poly_derivative:field a...
poly_scale:field c a...
poly_div_rem:field #a a... b...
poly_eval:field x a...
poly_mul_mod:field #a #b a... b... m...
poly_pow_mod:field #a e:q a... m...
bch_generator:m prim t
bch_dimension:m prim t
bch_encode:m prim t message:q
bch_syndromes:m prim t word:q
qr_generators:n
cyclic_encode:n g:q message:q
bch_decode:m prim t word:q
sphere_volume:q n r
singleton_bound:q n d
hamming_bound:q n d
gilbert_varshamov_bound:q n d
plotkin_bound:n d
griesmer_length:q k d:q
hamming_encode:r message:q
hamming_syndrome:r word:q
hamming_decode:r word:q
extended_hamming_encode:r message:q
extended_hamming_decode:r word:q
is_irreducible:field f...
order_of_x:field f...
is_primitive:field f...
first_irreducible:field m
first_primitive:field m
count_irreducible:field m
count_primitive:field m
rm_dimension:r m
rm_generator:r m
rm_encode:r m message:q
rm_decode:r m word:q
rm1_decode_ml:m word:q
rm1_decode_soft:m soft...s

""";

    private static readonly HashSet<string> Raw = new()
    {
        "bch_generator", "bch_encode", "cyclic_encode", "hamming_encode", "extended_hamming_encode",
        "order_of_x", "griesmer_length", "count_primitive", "rm_encode",
    };

    private static int failures;

    private static int Main(string[] args)
    {
        var root = args.Length > 0 ? args[0] : ".";
        Run("replay", () => Replay(Path.Combine(root, "target/python/fixture_results.tsv")));
        Run("coverage", () => Coverage(Path.Combine(root, "capi/include/ricemath_finitefieldscodes.h"), Path.Combine(root, "csharp/README.md")));
        Run("errors", Errors);
        Run("threads", Threads);
        Run("loader", Loader);
        Console.WriteLine(failures == 0 ? "C# tests: all passed" : $"C# tests: {failures} failed");
        return failures == 0 ? 0 : 1;
    }

    private static void Run(string name, Action test)
    {
        try
        {
            test();
            Console.WriteLine("ok " + name);
        }
        catch (Exception error)
        {
            failures++;
            Console.WriteLine("FAILED " + name + ": " + error);
        }
    }

    private static void Require(bool condition, string message)
    {
        if (!condition)
        {
            throw new InvalidOperationException(message);
        }
    }

    private static string Pascal(string name) =>
        string.Concat(name.Split('_').Select(w => char.ToUpperInvariant(w[0]) + w[1..]));

    private static ulong[] Slots(string text) =>
        text == "-" ? [] : text.Split(',').Select(s => Convert.ToUInt64(s, 16)).ToArray();

    private static ulong Numeric(ulong bits)
    {
        var value = BitConverter.UInt64BitsToDouble(bits);
        var integer = (long)value;
        Require(integer == value, "Noninteger transport");
        return unchecked((ulong)integer);
    }

    private static Args Arguments(string layout, ulong[] slots)
    {
        var values = new Args();
        var lengths = new Dictionary<string, int>();
        var offset = 0;
        foreach (var token in layout.Split(' '))
        {
            if (token.StartsWith('#'))
            {
                lengths[token[1..]] = checked((int)Numeric(slots[offset++]));
            }
            else if (token.Contains("..."))
            {
                var parts = token.Split("...");
                var count = lengths.TryGetValue(parts[0], out var known) ? known : slots.Length - offset;
                var array = slots[offset..(offset + count)];
                if (parts[1] != "q")
                {
                    array = array.Select(Numeric).ToArray();
                }

                values.Arrays[parts[0]] = array;
                offset += count;
            }
            else
            {
                var parts = token.Split(':');
                values.Scalars[parts[0]] = parts.Length == 2 ? slots[offset++] : Numeric(slots[offset++]);
            }
        }

        Require(offset == slots.Length, "Argument slots");
        return values;
    }

    private static object Call(string name, Args a)
    {
        switch (name)
        {
            case "is_prime": return FieldsAndCodes.IsPrime((uint)A.S("n"));
            case "rs_generator": return FieldsAndCodes.RsGenerator((uint)A.S("field"), A.S("n"), A.S("k"), (uint)A.S("alpha"));
            case "rs_encode": return FieldsAndCodes.RsEncode((uint)A.S("field"), A.S("n"), A.S("k"), (uint)A.S("alpha"), A.U32("message"));
            case "rs_syndromes": return FieldsAndCodes.RsSyndromes((uint)A.S("field"), A.S("n"), A.S("k"), (uint)A.S("alpha"), A.U32("word"));
            case "rs_decode": return FieldsAndCodes.RsDecode((uint)A.S("field"), A.S("n"), A.S("k"), (uint)A.S("alpha"), A.U32("word"));
            case "rs_decode_erasures": return FieldsAndCodes.RsDecodeErasures((uint)A.S("field"), A.S("n"), A.S("k"), (uint)A.S("alpha"), A.U32("word"), A.Z("erasures"));
            case "squarefree_factorization": return FieldsAndCodes.SquarefreeFactorization((uint)A.S("field"), A.U32("f"));
            case "distinct_degree_factorization": return FieldsAndCodes.DistinctDegreeFactorization((uint)A.S("field"), A.U32("f"));
            case "equal_degree_factorization": return FieldsAndCodes.EqualDegreeFactorization((uint)A.S("field"), A.U32("f"), A.S("d"));
            case "factor": return FieldsAndCodes.Factor((uint)A.S("field"), A.U32("f"));
            case "weight_distribution": return FieldsAndCodes.WeightDistribution((uint)A.S("field"), A.S("n"), A.S("k"), A.U32("generator"));
            case "krawtchouk": return FieldsAndCodes.Krawtchouk((uint)A.S("q"), (uint)A.S("n"), (uint)A.S("j"), (uint)A.S("x"));
            case "macwilliams": return FieldsAndCodes.Macwilliams((uint)A.S("q"), A.S("n"), (uint)A.S("k"), A.U64("a"));
            case "poly_degree": return FieldsAndCodes.PolyDegree(A.U32("a"));
            case "poly_scale": return FieldsAndCodes.PolyScale((uint)A.S("field"), A.U32("a"), (uint)A.S("c"));
            case "poly_div_rem": return FieldsAndCodes.PolyDivRem((uint)A.S("field"), A.U32("a"), A.U32("b"));
            case "poly_eval": return FieldsAndCodes.PolyEval((uint)A.S("field"), A.U32("a"), (uint)A.S("x"));
            case "poly_mul_mod": return FieldsAndCodes.PolyMulMod((uint)A.S("field"), A.U32("a"), A.U32("b"), A.U32("m"));
            case "poly_pow_mod": return FieldsAndCodes.PolyPowMod((uint)A.S("field"), A.U32("a"), A.S("e"), A.U32("m"));
            case "bch_generator": return FieldsAndCodes.BchGenerator((uint)A.S("m"), (uint)A.S("prim"), (uint)A.S("t"));
            case "bch_dimension": return FieldsAndCodes.BchDimension((uint)A.S("m"), (uint)A.S("prim"), (uint)A.S("t"));
            case "bch_encode": return FieldsAndCodes.BchEncode((uint)A.S("m"), (uint)A.S("prim"), (uint)A.S("t"), A.S("message"));
            case "bch_syndromes": return FieldsAndCodes.BchSyndromes((uint)A.S("m"), (uint)A.S("prim"), (uint)A.S("t"), A.S("word"));
            case "qr_generators": return FieldsAndCodes.QrGenerators((uint)A.S("n"));
            case "cyclic_encode": return FieldsAndCodes.CyclicEncode((uint)A.S("n"), A.S("g"), A.S("message"));
            case "bch_decode": return FieldsAndCodes.BchDecode((uint)A.S("m"), (uint)A.S("prim"), (uint)A.S("t"), A.S("word"));
            case "sphere_volume": return FieldsAndCodes.SphereVolume((uint)A.S("q"), (uint)A.S("n"), (uint)A.S("r"));
            case "plotkin_bound": return FieldsAndCodes.PlotkinBound((uint)A.S("n"), (uint)A.S("d"));
            case "griesmer_length": return FieldsAndCodes.GriesmerLength((uint)A.S("q"), (uint)A.S("k"), A.S("d"));
            case "hamming_encode": return FieldsAndCodes.HammingEncode((uint)A.S("r"), A.S("message"));
            case "hamming_syndrome": return FieldsAndCodes.HammingSyndrome((uint)A.S("r"), A.S("word"));
            case "hamming_decode": return FieldsAndCodes.HammingDecode((uint)A.S("r"), A.S("word"));
            case "extended_hamming_encode": return FieldsAndCodes.ExtendedHammingEncode((uint)A.S("r"), A.S("message"));
            case "extended_hamming_decode": return FieldsAndCodes.ExtendedHammingDecode((uint)A.S("r"), A.S("word"));
            case "is_irreducible": return FieldsAndCodes.IsIrreducible((uint)A.S("field"), A.U32("f"));
            case "order_of_x": return FieldsAndCodes.OrderOfX((uint)A.S("field"), A.U32("f"));
            case "is_primitive": return FieldsAndCodes.IsPrimitive((uint)A.S("field"), A.U32("f"));
            case "first_irreducible": return FieldsAndCodes.FirstIrreducible((uint)A.S("field"), A.S("m"));
            case "first_primitive": return FieldsAndCodes.FirstPrimitive((uint)A.S("field"), A.S("m"));
            case "count_irreducible": return FieldsAndCodes.CountIrreducible((uint)A.S("field"), A.S("m"));
            case "count_primitive": return FieldsAndCodes.CountPrimitive((uint)A.S("field"), A.S("m"));
            case "rm_dimension": return FieldsAndCodes.RmDimension((uint)A.S("r"), (uint)A.S("m"));
            case "rm_generator": return FieldsAndCodes.RmGenerator((uint)A.S("r"), (uint)A.S("m"));
            case "rm_encode": return FieldsAndCodes.RmEncode((uint)A.S("r"), (uint)A.S("m"), A.S("message"));
            case "rm_decode": return FieldsAndCodes.RmDecode((uint)A.S("r"), (uint)A.S("m"), A.S("word"));
            case "rm1_decode_ml": return FieldsAndCodes.Rm1DecodeMl((uint)A.S("m"), A.S("word"));
            case "rm1_decode_soft": return FieldsAndCodes.Rm1DecodeSoft((uint)A.S("m"), A.I32("soft"));
            case "poly_add": return FieldsAndCodes.PolyAdd((uint)A.S("field"), A.U32("a"), A.U32("b"));
            case "poly_sub": return FieldsAndCodes.PolySub((uint)A.S("field"), A.U32("a"), A.U32("b"));
            case "poly_mul": return FieldsAndCodes.PolyMul((uint)A.S("field"), A.U32("a"), A.U32("b"));
            case "poly_rem": return FieldsAndCodes.PolyRem((uint)A.S("field"), A.U32("a"), A.U32("b"));
            case "poly_gcd": return FieldsAndCodes.PolyGcd((uint)A.S("field"), A.U32("a"), A.U32("b"));
            case "poly_monic": return FieldsAndCodes.PolyMonic((uint)A.S("field"), A.U32("a"));
            case "poly_derivative": return FieldsAndCodes.PolyDerivative((uint)A.S("field"), A.U32("a"));
            case "singleton_bound": return FieldsAndCodes.SingletonBound((uint)A.S("q"), (uint)A.S("n"), (uint)A.S("d"));
            case "hamming_bound": return FieldsAndCodes.HammingBound((uint)A.S("q"), (uint)A.S("n"), (uint)A.S("d"));
            case "gilbert_varshamov_bound": return FieldsAndCodes.GilbertVarshamovBound((uint)A.S("q"), (uint)A.S("n"), (uint)A.S("d"));
            default: throw new InvalidOperationException("Unknown function " + name);
        }
    }

    private static void AddAll(List<ulong> values, uint[] items)
    {
        foreach (var item in items)
        {
            values.Add(item);
        }
    }

    private static ulong[] Encode(string name, object result)
    {
        var values = new List<ulong>();
        var raw = 0;
        switch (result)
        {
            case DivRem r:
                values.Add((ulong)r.Quotient.Length);
                AddAll(values, r.Quotient);
                AddAll(values, r.Remainder);
                break;
            case Degree r:
                values.Add((ulong)r.Value);
                values.Add(r.Found ? 1UL : 0UL);
                break;
            case DecodedSymbols r:
                values.Add(r.Errors);
                AddAll(values, r.Symbols);
                break;
            case BinaryDecoded r:
                values.AddRange([r.Codeword, r.Message, r.Errors]);
                raw = 2;
                break;
            case QrGenerators r:
                values.AddRange([r.G1, r.G2]);
                raw = 2;
                break;
            case U128 r:
                values.AddRange([r.Hi, r.Lo]);
                raw = 2;
                break;
            case I128 r:
                values.AddRange([unchecked((ulong)r.Hi), r.Lo]);
                raw = 2;
                break;
            case Factor[] factors:
                foreach (var f in factors)
                {
                    values.Add(f.Multiplicity);
                    values.Add((ulong)f.Coeffs.Length);
                    AddAll(values, f.Coeffs);
                }

                break;
            case uint[] array:
                AddAll(values, array);
                break;
            case ulong[] array:
                values.AddRange(array);
                raw = array.Length;
                break;
            case uint value:
                values.Add(value);
                break;
            case bool value:
                values.Add(value ? 1UL : 0UL);
                break;
            case ulong value:
                values.Add(value);
                raw = Raw.Contains(name) ? 1 : 0;
                break;
            default:
                throw new InvalidOperationException("Unexpected result " + result);
        }

        var bits = new ulong[values.Count];
        for (var i = 0; i < bits.Length; i++)
        {
            bits[i] = i < raw ? values[i] : BitConverter.DoubleToUInt64Bits(values[i]);
        }

        return bits;
    }

    private static void Replay(string path)
    {
        var layouts = Layouts.Trim().Split('\n');
        var seen = new HashSet<int>();
        var count = 0;
        var ended = false;
        foreach (var line in File.ReadAllLines(path))
        {
            Require(!ended, "Rows after END");
            if (line.StartsWith("END ", StringComparison.Ordinal))
            {
                Require(int.Parse(line[4..]) == count, "END count");
                ended = true;
                continue;
            }

            var cells = line.Split('\t');
            var number = int.Parse(cells[1]);
            var declaration = layouts[number].Split(':', 2);
            var name = declaration[0];
            var status = int.Parse(cells[5]);
            try
            {
                var result = Call(name, Arguments(declaration[1], Slots(cells[3])));
                var got = Encode(name, result);
                Require(status == 0 && got.SequenceEqual(Slots(cells[4])), $"{name} [{cells[2]}]: expected {cells[4]}, got {string.Join(",", got)}");
            }
            catch (FiniteFieldsCodesException error)
            {
                Require(error.Code == status && error.Field == (cells[6] == "-" ? string.Empty : cells[6]), name + " error mismatch: " + error);
            }

            seen.Add(number);
            count++;
        }

        Require(ended, "Missing END marker");
        Require(seen.Count == layouts.Length, "Missing replay functions");
        Console.WriteLine($"C# replay: {count} rows, {seen.Count} functions, exact bits");
    }

    private static void Coverage(string header, string readme)
    {
        var names = Regex.Matches(File.ReadAllText(header), @"rm_finitefieldscodes_(\w+)\(").Select(m => m.Groups[1].Value).Distinct().ToList();
        var line = File.ReadAllLines(readme).Single(l => l.StartsWith("Not called from C#:", StringComparison.Ordinal));
        var listed = Regex.Matches(line, "`(\\w+)`").Select(m => m.Groups[1].Value).ToHashSet();
        var methods = typeof(FieldsAndCodes).GetMethods().Select(m => m.Name).ToHashSet();
        Require(names.Count > 50, "Header functions not found");
        foreach (var name in names)
        {
            Require(methods.Contains(Pascal(name)) || listed.Contains(name), "No C# method and no named reason for " + name);
        }

        foreach (var name in listed)
        {
            Require(names.Contains(name), "Listed name is not in the header: " + name);
        }
    }

    private static void Errors()
    {
        var error = Assert<FiniteFieldsCodesException>(() => FieldsAndCodes.HammingEncode(7, 1));
        Require(error.Kind == ErrorKind.InvalidInput, "Kind " + error.Kind);
        Require(error.Field == "r" && error.Reason.Length > 0 && error.Code != 0, "Fields " + error);
        var small = Assert<FiniteFieldsCodesException>(() => FieldsAndCodes.RsGenerator(7, 6, 7, 3));
        Require(small.Field.Length > 0, "Field name missing");
        Require(FieldsAndCodes.HammingEncode(3, 5) == 0x2D || FieldsAndCodes.HammingEncode(3, 5) > 0, "Call after error");
        Require(FieldsAndCodes.Version().Length > 0, "Version");
        Require(FieldsAndCodes.IsPrime(7) && !FieldsAndCodes.IsPrime(8), "IsPrime");
    }

    private static T Assert<T>(Action action)
        where T : Exception
    {
        try
        {
            action();
        }
        catch (T error)
        {
            return error;
        }

        throw new InvalidOperationException("No exception");
    }

    private static void Threads()
    {
        var expected = FieldsAndCodes.Factor(7, [1, 0, 0, 0, 0, 0, 0, 0, 6]);
        var bad = 0;
        var threads = Enumerable.Range(0, 4).Select(_ => new Thread(() =>
        {
            for (var i = 0; i < 500; i++)
            {
                var word = FieldsAndCodes.HammingEncode(3, 5);
                var decoded = FieldsAndCodes.HammingDecode(3, word ^ 4);
                var factors = FieldsAndCodes.Factor(7, [1, 0, 0, 0, 0, 0, 0, 0, 6]);
                if (decoded.Message != 5 || decoded.Errors != 1 || factors.Length != expected.Length || !factors[0].Coeffs.SequenceEqual(expected[0].Coeffs))
                {
                    Interlocked.Increment(ref bad);
                }
            }
        })).ToList();
        threads.ForEach(t => t.Start());
        threads.ForEach(t => t.Join());
        Require(bad == 0, "Thread results differ");
    }

    private static void Loader()
    {
        var message = Native.MissingMessage();
        Require(message.Contains("RICEMATH_FINITE_FIELDS_CODES_LIB") && message.Contains(Native.FileName()), "Loader message");
    }
}
