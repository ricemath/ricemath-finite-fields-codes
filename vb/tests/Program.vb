Imports System.IO
Imports System.Reflection
Imports System.Text.RegularExpressions
Imports RiceMath.FiniteFieldsCodes

' Visual Basic tests: one function of each form of the C# class, replayed against the shared data,
' one rejected input, and a check that each function name of the page exists in the assembly.
Module Program
    Private failures As Integer

    Function Main(args As String()) As Integer
        Dim root As String = If(args.Length > 0, args(0), ".")
        Run("replay", Sub() Replay(Path.Combine(root, "target/vb/fixture_results.tsv")))
        Run("errors", AddressOf Errors)
        Run("page_names", Sub() PageNames(Path.Combine(root, "vb/README.md")))
        Console.WriteLine(If(failures = 0, "Visual Basic tests: all passed", "Visual Basic tests: " & failures & " failed"))
        Return If(failures = 0, 0, 1)
    End Function

    Private Sub Run(name As String, test As Action)
        Try
            test()
            Console.WriteLine("ok " & name)
        Catch failure As Exception
            failures += 1
            Console.WriteLine("FAILED " & name & ": " & failure.ToString())
        End Try
    End Sub

    Private Sub Require(condition As Boolean, message As String)
        If Not condition Then Throw New InvalidOperationException(message)
    End Sub

    Private Function Slots(text As String) As ULong()
        If text = "-" Then Return New ULong() {}
        Return text.Split(","c).Select(Function(s) Convert.ToUInt64(s, 16)).ToArray()
    End Function

    ' The values of the data are numbers sent as 64-bit floats, except the values marked raw.
    Private Function Num(bits As ULong) As ULong
        Dim value As Double = BitConverter.UInt64BitsToDouble(bits)
        Return CULng(value)
    End Function

    Private Function Bits(value As ULong) As ULong
        Return BitConverter.DoubleToUInt64Bits(CDbl(value))
    End Function

    Private Function Bits(values As IEnumerable(Of UInteger)) As List(Of ULong)
        Return values.Select(Function(v) Bits(CULng(v))).ToList()
    End Function

    Private Function U32(slice As IEnumerable(Of ULong)) As UInteger()
        Return slice.Select(Function(v) CUInt(Num(v))).ToArray()
    End Function

    ' Function numbers of the data: 0 is_prime, 1 rs_generator, 10 weight_distribution,
    ' 22 poly_div_rem, 30 qr_generators, 39 hamming_encode, 41 hamming_decode.
    Private Function Call_(number As Integer, a As ULong()) As List(Of ULong)
        Dim out As New List(Of ULong)
        Select Case number
            Case 0 ' numbers only, bool result
                out.Add(Bits(If(FieldsAndCodes.IsPrime(CUInt(Num(a(0)))), 1UL, 0UL)))
            Case 1 ' array result
                out.AddRange(Bits(FieldsAndCodes.RsGenerator(CUInt(Num(a(0))), Num(a(1)), Num(a(2)), CUInt(Num(a(3))))))
            Case 10 ' 64-bit array result, raw
                out.AddRange(FieldsAndCodes.WeightDistribution(CUInt(Num(a(0))), Num(a(1)), Num(a(2)), U32(a.Skip(3))))
            Case 22 ' structure with two arrays
                Dim la As Integer = CInt(Num(a(1)))
                Dim result As DivRem = FieldsAndCodes.PolyDivRem(CUInt(Num(a(0))), U32(a.Skip(2).Take(la)), U32(a.Skip(2 + la)))
                out.Add(Bits(CULng(result.Quotient.Length)))
                out.AddRange(Bits(result.Quotient))
                out.AddRange(Bits(result.Remainder))
            Case 30 ' structure of two numbers, raw
                Dim result As QrGenerators = FieldsAndCodes.QrGenerators(CUInt(Num(a(0))))
                out.Add(result.G1)
                out.Add(result.G2)
            Case 39 ' raw number
                out.Add(FieldsAndCodes.HammingEncode(CUInt(Num(a(0))), a(1)))
            Case 41 ' record with two raw numbers and a count
                Dim result As BinaryDecoded = FieldsAndCodes.HammingDecode(CUInt(Num(a(0))), a(1))
                out.Add(result.Codeword)
                out.Add(result.Message)
                out.Add(Bits(CULng(result.Errors)))
            Case Else
                Throw New InvalidOperationException("No such function " & number)
        End Select
        Return out
    End Function

    Private Sub Replay(path As String)
        Dim wanted As New HashSet(Of Integer)({0, 1, 10, 22, 30, 39, 41})
        Dim seen As New HashSet(Of Integer)
        Dim count As Integer = 0
        For Each line As String In File.ReadAllLines(path)
            If line.StartsWith("END ", StringComparison.Ordinal) Then Continue For
            Dim cells As String() = line.Split(ControlChars.Tab)
            Dim number As Integer = Integer.Parse(cells(1))
            If Not wanted.Contains(number) Then Continue For
            Dim status As Integer = Integer.Parse(cells(5))
            Try
                Dim got As List(Of ULong) = Call_(number, Slots(cells(3)))
                Dim expected As ULong() = Slots(cells(4))
                Require(status = 0 AndAlso got.SequenceEqual(expected), "row " & number & " [" & cells(2) & "]: expected " & cells(4))
            Catch failure As FiniteFieldsCodesException
                Dim field As String = If(cells(6) = "-", String.Empty, cells(6))
                Require(failure.Code = status AndAlso failure.Field = field, "error mismatch " & number & ": " & failure.ToString())
            End Try
            seen.Add(number)
            count += 1
        Next
        Require(seen.Count = wanted.Count, "Missing replay functions")
        Console.WriteLine("Visual Basic replay: " & count & " rows, " & seen.Count & " functions, exact bits")
    End Sub

    Private Sub Errors()
        Dim caught As FiniteFieldsCodesException = Nothing
        Try
            FieldsAndCodes.HammingEncode(7UI, 1UL)
        Catch failure As FiniteFieldsCodesException
            caught = failure
        End Try
        Require(caught IsNot Nothing, "No exception")
        Require(caught.Kind = ErrorKind.InvalidInput, "Kind " & caught.Kind.ToString())
        Require(caught.Field = "r" AndAlso caught.Reason.Length > 0, "Field " & caught.ToString())
        Require(FieldsAndCodes.IsPrime(7UI), "Call after error")
    End Sub

    Private Sub PageNames(page As String)
        Dim text As String = File.ReadAllText(page)
        Dim body As String = text.Substring(text.IndexOf(vbLf & "## Functions", StringComparison.Ordinal) + 1)
        body = body.Substring(3)
        Dim stop_ As Integer = body.IndexOf(vbLf & "## ", StringComparison.Ordinal)
        If stop_ >= 0 Then body = body.Substring(0, stop_)
        Dim methods As New HashSet(Of String)(GetType(FieldsAndCodes).GetMethods().Select(Function(m) m.Name))
        Dim names As List(Of String) = Regex.Matches(body, "^### (\w+)\s*$", RegexOptions.Multiline).Select(Function(m) m.Groups(1).Value).ToList()
        Require(names.Count > 50, "Functions of the page not found")
        For Each name As String In names
            Require(methods.Contains(name), "Page names a function that the assembly does not have: " & name)
        Next
        Console.WriteLine("Visual Basic page: " & names.Count & " function names")
    End Sub
End Module
