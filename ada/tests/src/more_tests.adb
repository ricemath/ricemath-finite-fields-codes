with Ada.Text_IO;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with AUnit.Assertions;             use AUnit.Assertions;
with Fixture_Reader;
with Replay;
with Ricemath_Finite_Fields_Codes; use Ricemath_Finite_Fields_Codes;
with Ricemath_Finite_Fields_Codes.Bounds;
with Ricemath_Finite_Fields_Codes.Field;
with Ricemath_Finite_Fields_Codes.Hamming;
with Ricemath_Finite_Fields_Codes.Irreducible_Search;
with Ricemath_Finite_Fields_Codes.Ntt;
with Ricemath_Finite_Fields_Codes.Poly;

package body More_Tests is
   package Fld renames Ricemath_Finite_Fields_Codes.Field;
   use type U32;

   function Trim (S : String) return String
   is (Ada.Strings.Fixed.Trim (S, Ada.Strings.Left));

   function Arg (Args, Key : String) return String;
   function Arg (Args, Key : String) return String is
      Text  : constant String := ";" & Args;
      First : constant Natural :=
        Ada.Strings.Fixed.Index (Text, ";" & Key & "=");
      Last  : Natural;
   begin
      Last := First + Key'Length + 2;
      while Last <= Text'Last and then Text (Last) /= ';' loop
         Last := Last + 1;
      end loop;
      return Text (First + Key'Length + 2 .. Last - 1);
   end Arg;

   function Items (S : String) return Natural
   is (if S = "[]" then 0 else Ada.Strings.Fixed.Count (S, ",") + 1);

   function Item (S : String; I : Natural) return String;
   function Item (S : String; I : Natural) return String is
      First : Natural := S'First + 1;
      Seen  : Natural := 0;
      Last  : Natural;
   begin
      while Seen < I loop
         if S (First) = ',' then
            Seen := Seen + 1;
         end if;
         First := First + 1;
      end loop;
      Last := First;
      while S (Last) /= ',' and then S (Last) /= ']' loop
         Last := Last + 1;
      end loop;
      return S (First .. Last - 1);
   end Item;

   function Vector_Of (S : String) return Poly.Vector
   is ([for I in 0 .. Items (S) - 1 => U32'Value (Item (S, I))]);

   function Error_Text (E : Error) return String
   is (case E.Kind is
         when Invalid_Input     => "InvalidInput:" & Image (E.Name),
         when Buffer_Too_Small  => "BufferTooSmall:" & Image (E.Buffer_Name),
         when Overflow          => "Overflow",
         when No_Value          => "NoValue",
         when No_Inverse        => "NoInverse",
         when Decoding_Failure  => "DecodingFailure",
         when Ok                => "Ok");

   function List (V : Poly.Vector) return String;
   function List (V : Poly.Vector) return String is
      Text : Ada.Strings.Unbounded.Unbounded_String :=
        Ada.Strings.Unbounded.To_Unbounded_String ("[");
   begin
      for I in V'Range loop
         Ada.Strings.Unbounded.Append
           (Text, (if I = V'First then "" else ",") & Trim (V (I)'Image));
      end loop;
      Ada.Strings.Unbounded.Append (Text, "]");
      return Ada.Strings.Unbounded.To_String (Text);
   end List;

   function Value_Text (Result : Bounds.Count_Result) return String
   is (if Result.Status.Kind /= Ok
       then Error_Text (Result.Status)
       else "value=" & Trim (Bounds.U128'Image (Result.Value)));

   function Number (Args, Key : String) return U32
   is (U32'Value (Arg (Args, Key)));

   function Evaluate_Bounds
     (Name, Args : String) return String;
   function Evaluate_Bounds (Name, Args : String) return String is
      Last : constant String := Name (Ada.Strings.Fixed.Index (Name, ":") + 2
                                      .. Name'Last);
   begin
      if Last = "sphere_volume" then
         return Value_Text
           (Bounds.Sphere_Volume
              (Number (Args, "q"), Number (Args, "n"), Number (Args, "r")));
      elsif Last = "singleton_bound" then
         return Value_Text
           (Bounds.Singleton_Bound
              (Number (Args, "q"), Number (Args, "n"), Number (Args, "d")));
      elsif Last = "hamming_bound" then
         return Value_Text
           (Bounds.Hamming_Bound
              (Number (Args, "q"), Number (Args, "n"), Number (Args, "d")));
      elsif Last = "gilbert_varshamov_bound" then
         return Value_Text
           (Bounds.Gilbert_Varshamov_Bound
              (Number (Args, "q"), Number (Args, "n"), Number (Args, "d")));
      elsif Last = "plotkin_bound" then
         return Value_Text
           (Bounds.Plotkin_Bound (Number (Args, "n"), Number (Args, "d")));
      end if;
      declare
         R : constant Bounds.Length_Result :=
           Bounds.Griesmer_Length
             (Number (Args, "q"), Number (Args, "k"),
              U64'Value (Arg (Args, "d")));
      begin
         return (if R.Status.Kind /= Ok then Error_Text (R.Status)
                 else "value=" & Trim (U64'Image (R.Value)));
      end;
   end Evaluate_Bounds;

   function Evaluate_Hamming (Name, Args : String) return String;
   function Evaluate_Hamming (Name, Args : String) return String is
      R : constant U32 := Number (Args, "r");
   begin
      if Name = "hamming::hamming_syndrome" then
         declare
            S : constant Hamming.Syndrome_Result :=
              Hamming.Hamming_Syndrome (R, U64'Value (Arg (Args, "word")));
         begin
            return (if S.Status.Kind /= Ok then Error_Text (S.Status)
                    else "value=" & Trim (U32'Image (S.Value)));
         end;
      elsif Name = "hamming::extended_hamming_encode" then
         declare
            W : constant Hamming.Word_Result :=
              Hamming.Extended_Hamming_Encode
                (R, U64'Value (Arg (Args, "message")));
         begin
            return (if W.Status.Kind /= Ok then Error_Text (W.Status)
                    else "value=" & Trim (U64'Image (W.Value)));
         end;
      end if;
      declare
         D : constant Hamming.Decoded_Result :=
           Hamming.Extended_Hamming_Decode
             (R, U64'Value (Arg (Args, "word")));
      begin
         return (if D.Status.Kind /= Ok then Error_Text (D.Status)
                 else "codeword=" & Trim (U64'Image (D.Codeword))
                      & ";message=" & Trim (U64'Image (D.Message))
                      & ";errors=" & Trim (U32'Image (D.Errors)));
      end;
   end Evaluate_Hamming;

   function Evaluate_First (Name, Args : String) return String;
   function Evaluate_First (Name, Args : String) return String is
      Field  : constant Fld.Field_Result := Fld.New_Fp (Number (Args, "p"));
      Output : Poly.Vector (0 .. 64) := [others => 7];
      Len    : Natural;
      Status : Error;
   begin
      if Field.Status.Kind /= Ok then
         return Error_Text (Field.Status);
      end if;
      if Name = "irreducible::first_irreducible" then
         Irreducible_Search.First_Irreducible
           (Field.Value, Natural (Number (Args, "m")), Output, Len, Status);
      else
         Irreducible_Search.First_Primitive
           (Field.Value, Natural (Number (Args, "m")), Output, Len, Status);
      end if;
      if Status.Kind /= Ok then
         return Error_Text (Status);
      end if;
      Assert (Len = Natural (Number (Args, "m")) + 1, "length is m + 1");
      for I in Len .. Output'Last loop
         Assert (Output (I) = 0, "tail of out is zero");
      end loop;
      return "out=" & List (Output (0 .. Len - 1));
   end Evaluate_First;

   function Evaluate_Cyclic (Args : String) return String;
   function Evaluate_Cyclic (Args : String) return String is
      Field  : constant Fld.Field_Result := Fld.New_Fp (Number (Args, "p"));
      A      : constant Poly.Vector := Vector_Of (Arg (Args, "a"));
      B      : constant Poly.Vector := Vector_Of (Arg (Args, "b"));
      Output : Poly.Vector (0 .. 1023) := [others => 0];
      Spare  : Poly.Vector (0 .. 1023) := [others => 0];
      Status : Error;
   begin
      if Field.Status.Kind /= Ok then
         return Error_Text (Field.Status);
      end if;
      Ntt.Convolve_Cyclic_Mod (Field.Value, A, B, Output, Spare, Status);
      return (if Status.Kind /= Ok then Error_Text (Status)
              else "out=" & List (Output (0 .. A'Length - 1)));
   end Evaluate_Cyclic;

   function Evaluate
     (Data : Fixture_Reader.Table; Row : Positive) return String;
   function Evaluate
     (Data : Fixture_Reader.Table; Row : Positive) return String
   is
      Name : constant String := Fixture_Reader.Field (Data, Row, "function");
      Args : constant String := Fixture_Reader.Field (Data, Row, "args");
   begin
      if Name = "ntt::convolve_cyclic_mod" then
         return Evaluate_Cyclic (Args);
      elsif Name (Name'First .. Name'First + 6) = "bounds:" then
         return Evaluate_Bounds (Name, Args);
      elsif Name (Name'First .. Name'First + 6) = "hamming" then
         return Evaluate_Hamming (Name, Args);
      end if;
      declare
         R : constant String := Evaluate_First (Name, Args);
      begin
         if not Replay.Same_Value (Replay.Expected (Data, Row), R) then
            Ada.Text_IO.Put_Line (Name & " " & Args & " got " & R);
         end if;
         return R;
      end;
   end Evaluate;

   procedure Replay_Rows
     (Data : Fixture_Reader.Table; Name : String; Minimum : Natural);
   procedure Replay_Rows
     (Data : Fixture_Reader.Table; Name : String; Minimum : Natural)
   is
      Seen, Failed : Natural;
   begin
      Replay.Run (Data, Name, Evaluate'Access, Seen, Failed);
      Assert (Failed = 0, Name & ": every row passes");
      Assert (Seen >= Minimum, Name & ": row count");
   end Replay_Rows;

   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Values : constant Fixture_Reader.Table :=
        Fixture_Reader.Read ("tests/fixtures/values.tsv");
      More   : constant Fixture_Reader.Table :=
        Fixture_Reader.Read ("tests/data/ntt_more.tsv");
   begin
      --  Given the shared fixture rows, every row replays exactly.
      Replay_Rows (Values, "bounds::sphere_volume", 5);
      Replay_Rows (Values, "bounds::singleton_bound", 5);
      Replay_Rows (Values, "bounds::hamming_bound", 5);
      Replay_Rows (Values, "bounds::gilbert_varshamov_bound", 5);
      Replay_Rows (Values, "bounds::plotkin_bound", 3);
      Replay_Rows (Values, "bounds::griesmer_length", 3);
      Replay_Rows (Values, "hamming::hamming_syndrome", 10);
      Replay_Rows (Values, "hamming::extended_hamming_encode", 5);
      Replay_Rows (Values, "hamming::extended_hamming_decode", 5);
      Replay_Rows (Values, "irreducible::first_irreducible", 10);
      Replay_Rows (Values, "irreducible::first_primitive", 10);
      Replay_Rows (More, "ntt::convolve_cyclic_mod", 10);
      --  Given an invalid input, the error names the argument.
      Assert
        (Error_Text (Bounds.Hamming_Bound (1, 7, 3).Status)
         = "InvalidInput:q",
         "q below 2");
      Assert
        (Bounds.Sphere_Volume (2, 3, 4).Status.Kind = Invalid_Input,
         "r above n");
      Assert
        (Bounds.Plotkin_Bound (20, 3).Status.Kind = No_Value,
         "Plotkin needs n <= 2d + 1");
      Assert
        (Bounds.Griesmer_Length (2, 0, 3).Status.Kind = Invalid_Input,
         "k is 0");
      Assert
        (Hamming.Hamming_Syndrome (7, 0).Status.Kind = Invalid_Input,
         "r above 6");
      Assert
        (Hamming.Extended_Hamming_Encode (2, 2).Status.Kind = Invalid_Input,
         "message too large");
      declare
         F      : constant Fp := Fld.New_Fp (17).Value;
         Output : Poly.Vector (0 .. 2) := [others => 0];
         Spare  : Poly.Vector (0 .. 3) := [others => 0];
         Status : Error;
      begin
         Ntt.Convolve_Cyclic_Mod
           (F, [1, 2, 3, 4], [1, 1, 1, 1], Output, Spare, Status);
         Assert (Error_Text (Status) = "BufferTooSmall:out", "small output");
      end;
   end Run;
end More_Tests;
