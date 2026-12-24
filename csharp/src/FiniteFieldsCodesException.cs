using System.Text;

namespace RiceMath.FiniteFieldsCodes;

/// <summary>The kind of an error of the C library.</summary>
public enum ErrorKind
{
    /// <summary>An input is outside its range.</summary>
    InvalidInput = 1,

    /// <summary>The output capacity is too small.</summary>
    BufferTooSmall = 2,

    /// <summary>There is no inverse.</summary>
    NoInverse = 3,

    /// <summary>The result has no value.</summary>
    NoValue = 4,

    /// <summary>An integer result is too large.</summary>
    Overflow = 5,

    /// <summary>The word cannot be decoded.</summary>
    DecodingFailure = 6,

    /// <summary>A required pointer is null.</summary>
    NullPointer = 7,

    /// <summary>The C library stopped on an internal fault.</summary>
    Panic = 8,

    /// <summary>The error is not known.</summary>
    UnknownError = 9,
}

/// <summary>A call that the C library rejected. It carries the error kind and the fields of the C diagnostic.</summary>
public sealed class FiniteFieldsCodesException : Exception
{
    internal FiniteFieldsCodesException(int status, in Detail detail)
        : base(Describe(status, in detail))
    {
        var kind = status & 255;
        Kind = kind is >= 1 and <= 9 ? (ErrorKind)kind : ErrorKind.UnknownError;
        Code = detail.Code;
        Set = detail.Set;
        Expected = detail.Expected;
        Found = detail.Found;
        Index = detail.Index;
        ExpectedValue = detail.ExpectedValue;
        FoundValue = detail.FoundValue;
        Field = Text(detail.Field);
        Reason = Text(detail.Reason);
    }

    /// <summary>The error kind.</summary>
    public ErrorKind Kind { get; }

    /// <summary>The full C status, for diagnosis only. No method returns it.</summary>
    public int Code { get; }

    /// <summary>The presence bits of the numeric fields: 1 expected, 2 found, 4 index, 8 expected value, 16 found value.</summary>
    public uint Set { get; }

    /// <summary>The required integer or length, when bit 1 of <see cref="Set"/> is set.</summary>
    public ulong Expected { get; }

    /// <summary>The observed integer, when bit 2 of <see cref="Set"/> is set.</summary>
    public ulong Found { get; }

    /// <summary>The index at fault, when bit 4 of <see cref="Set"/> is set.</summary>
    public ulong Index { get; }

    /// <summary>The expected floating value, when bit 8 of <see cref="Set"/> is set.</summary>
    public double ExpectedValue { get; }

    /// <summary>The observed floating value, when bit 16 of <see cref="Set"/> is set.</summary>
    public double FoundValue { get; }

    /// <summary>The name of the argument at fault.</summary>
    public string Field { get; }

    /// <summary>The explanation of the error.</summary>
    public string Reason { get; }

    private static string Text(ReadOnlySpan<byte> bytes)
    {
        var end = bytes.IndexOf((byte)0);
        return Encoding.UTF8.GetString(end < 0 ? bytes : bytes[..end]);
    }

    private static string Describe(int status, in Detail detail)
    {
        var kind = status & 255;
        var name = kind is >= 1 and <= 9 ? ((ErrorKind)kind).ToString() : nameof(ErrorKind.UnknownError);
        return name + ": " + Text(detail.Field) + ": " + Text(detail.Reason);
    }
}
