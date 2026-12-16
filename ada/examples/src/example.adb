with Ricemath_Finite_Fields_Codes; use Ricemath_Finite_Fields_Codes;
with Interfaces; use type Interfaces.Unsigned_64;
with Ricemath_Finite_Fields_Codes.Bch;
with Ricemath_Finite_Fields_Codes.Bch_Decode;
with Ricemath_Finite_Fields_Codes.Field;

package body Example is

   procedure Run (Put_Line : not null access procedure (Line : String)) is
      F   : constant Field.Field_Result := Field.New_Fp (97);
      Inv : constant Field.Element_Result := Field.Inv (F.Value, 5);
      Enc : constant Bch.Word_Result := Bch.Bch_Encode (4, 19, 1, 11);
      Bad : constant Bch_Decode.Decode_Result :=
        Bch_Decode.Bch_Decode (4, 19, 1, Enc.Value xor 4);
      Err : constant Field.Field_Result := Field.New_Fp (4);
   begin
      Put_Line ("Is_Prime (97) = " & Boolean'Image (Field.Is_Prime (97)));
      Put_Line ("Inv (5) mod 97 =" & U32'Image (Inv.Value));
      Put_Line ("Bch_Encode (11) =" & U64'Image (Enc.Value));
      Put_Line ("Bch_Decode message =" & U64'Image (Bad.Value.Message));
      Put_Line ("Bch_Decode errors =" & U32'Image (Bad.Value.Errors));
      Put_Line ("error: " & Message (Err.Status));
   end Run;

end Example;
