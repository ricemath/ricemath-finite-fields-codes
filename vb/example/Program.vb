Imports RiceMath.FiniteFieldsCodes

Module Example
    Sub Main()
        Dim word As ULong = FieldsAndCodes.HammingEncode(3UI, 5UL)
        Dim decoded As BinaryDecoded = FieldsAndCodes.HammingDecode(3UI, word Xor 4UL)
        Console.WriteLine("{0} {1} {2}", word, decoded.Message, decoded.Errors)
        Try
            FieldsAndCodes.HammingEncode(7UI, 1UL)
        Catch failure As FiniteFieldsCodesException
            Console.WriteLine("{0} {1} {2}", failure.Kind, failure.Field, failure.Reason)
        End Try
    End Sub
End Module
