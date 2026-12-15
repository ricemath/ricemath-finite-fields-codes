with Ada.Strings.Unbounded;
with Ricemath_Finite_Fields_Codes; use Ricemath_Finite_Fields_Codes;
with Ricemath_Finite_Fields_Codes.Field;
with Ricemath_Finite_Fields_Codes.Poly;
with Ricemath_Finite_Fields_Codes.Reed_Solomon;
with Ricemath_Finite_Fields_Codes.Rs_Decode;

package body Examples is

   function Run return String is
      package U renames Ada.Strings.Unbounded;
      Text : U.Unbounded_String;

      procedure Say (Line : String);
      procedure Say (Line : String) is
      begin
         U.Append (Text, Line & ASCII.LF);
      end Say;

      Fp7    : constant Field.Field_Result := Field.New_Fp (7);
      Alpha  : constant U32 := Field.Primitive_Root (Fp7.Value);
      Msg    : constant Poly.Vector := [1, 2, 3, 4];
      Code   : Poly.Vector (0 .. 5) := [others => 0];
      Fixed  : Poly.Vector (0 .. 5) := [others => 0];
      Status : Error;
      Moved  : Natural;
      Bad    : constant Field.Field_Result := Field.New_Fp (0);
   begin
      Say ("Is_Prime (97) = " & Boolean'Image (Field.Is_Prime (97)));
      Say ("Primitive root of GF (7) =" & U32'Image (Alpha));
      Reed_Solomon.Rs_Encode (Fp7.Value, 6, 4, Alpha, Msg, Code, Status);
      Say ("Code word:" & U32'Image (Code (0)) & U32'Image (Code (1))
           & U32'Image (Code (2)) & U32'Image (Code (3))
           & U32'Image (Code (4)) & U32'Image (Code (5)));
      Code (5) := Field.Add (Fp7.Value, Code (5), 1);
      Rs_Decode.Rs_Decode (Fp7.Value, 6, 4, Alpha, Code, Fixed, Moved, Status);
      Say ("Changed symbols:" & Natural'Image (Moved));
      Say ("Message back:" & U32'Image (Fixed (2)) & U32'Image (Fixed (3))
           & U32'Image (Fixed (4)) & U32'Image (Fixed (5)));
      Say ("Error: " & Message (Bad.Status));
      return U.To_String (Text);
   end Run;

end Examples;
