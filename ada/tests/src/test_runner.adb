with Ada.Exceptions;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Fixture_Reader;
with Replay;
with Replay_Fns;
with AUnit.Assertions;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Cases;
with AUnit.Test_Suites;
with Ricemath_Finite_Fields_Codes;
with Ricemath_Finite_Fields_Codes.Field;

procedure Test_Runner is

   use AUnit.Assertions;
   use Ricemath_Finite_Fields_Codes;
   use Ricemath_Finite_Fields_Codes.Field;
   use type U32;
   use type U64;

   type Rust_Test is new AUnit.Test_Cases.Test_Case with null record;
   overriding
   procedure Register_Tests (T : in out Rust_Test);
   overriding
   function Name (T : Rust_Test) return AUnit.Message_String;

   --  Run-time equality, so that the compiler does not fold the test.
   function Same (A, B : Long_Long_Integer) return Boolean;
   pragma No_Inline (Same);
   function Cargo_Version return String;
   procedure Test_Version (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Texts (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Constants (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Row_Count (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Bad_Row (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Reader_Edges (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Floats (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class);
   function Suite return AUnit.Test_Suites.Access_Test_Suite;
   Rust_Case : aliased Rust_Test;
   function Same (A, B : Long_Long_Integer) return Boolean
   is (A = B);

   --  Max_Degree as a Real, built from a Long_Float constant (as in Rust).
   generic
      type Real is digits <>;
   function Max_Degree_Real return Long_Long_Integer;
   function Max_Degree_Real return Long_Long_Integer is
      C64 : constant Long_Float := Long_Float (Max_Degree);
   begin
      return Long_Long_Integer (Real (C64));
   end Max_Degree_Real;

   function Float_Degree is new Max_Degree_Real (Float);
   function Long_Degree is new Max_Degree_Real (Long_Float);

   --  The text of the version line of Cargo.toml.
   function Cargo_Version return String is
      File : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "Cargo.toml");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > 11
              and then Line (Line'First .. Line'First + 9) = "version = "
            then
               Ada.Text_IO.Close (File);
               return Line (Line'First + 11 .. Line'Last - 1);
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      return "";
   end Cargo_Version;

   procedure Test_Version (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Version = Cargo_Version, "Version differs from Cargo.toml");
   end Test_Version;

   procedure Test_Texts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert
        (Message (Invalid ("p", "not prime")) = "invalid input p: not prime",
         "InvalidInput");
      Assert
        (Message (Buffer_Too_Small_Error ("out", 7))
         = "output out is too short: 7 entries needed",
         "BufferTooSmall");
      Assert (Message ((Kind => No_Inverse)) = "no inverse", "NoInverse");
      Assert
        (Message (No_Value_Error ("bound")) = "no value: bound", "NoValue");
      Assert
        (Message (Overflow_Error ("size")) = "overflow: size", "Overflow");
      Assert
        (Message ((Kind => Decoding_Failure))
         = "no codeword within the correction radius",
         "DecodingFailure");
      Assert (Message ((Kind => Ok)) = "", "Ok has no text");
   end Test_Texts;

   procedure Test_Constants (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Same (Max_Degree, 64), "MAX_DEGREE");
      Assert (Same (Max_Len, 65), "MAX_LEN");
      Assert (Same (Max_Ext_Degree, 32), "MAX_EXT_DEGREE");
      Assert (Same (Float_Degree, 64), "Float constant");
      Assert (Same (Long_Degree, 64), "Long_Float constant");
   end Test_Constants;

   --  The row count that MANIFEST records for tests/fixtures/values.tsv.
   function Manifest_Rows return Natural;
   procedure Expect_Line (Text, Line : String);
   function Manifest_Rows return Natural is
      File : Ada.Text_IO.File_Type;
      Tail : constant String := "  tests/fixtures/values.tsv";
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "tests/fixtures/MANIFEST");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line  : constant String := Ada.Text_IO.Get_Line (File);
            Last  : constant Integer := Line'Last - Tail'Length;
            First : Natural := Last;
         begin
            if Last >= Line'First and then Line (Last + 1 .. Line'Last) = Tail
            then
               while Line (First - 1) /= ' ' loop
                  First := First - 1;
               end loop;
               Ada.Text_IO.Close (File);
               return Natural'Value (Line (First .. Last));
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      return 0;
   end Manifest_Rows;

   procedure Test_Row_Count (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Data : constant Fixture_Reader.Table :=
        Fixture_Reader.Read ("tests/fixtures/values.tsv");
   begin
      Assert (Natural (Data.Rows.Length) = Manifest_Rows, "row count");
      Assert (Fixture_Reader.Col (Data, "routes") = 6, "column index");
   end Test_Row_Count;

   procedure Expect_Line (Text, Line : String) is
      Data : Fixture_Reader.Table;
   begin
      Data := Fixture_Reader.Parse (Text);
      Assert (Data.Columns.Is_Empty, "no error raised");
   exception
      when E : Fixture_Reader.Fixture_Error =>
         Assert
           (Ada.Strings.Fixed.Index
              (Ada.Exceptions.Exception_Message (E), "line " & Line)
            > 0,
            "message names the line");
   end Expect_Line;

   procedure Test_Bad_Row (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      LF : constant Character := ASCII.LF;
      HT : constant Character := ASCII.HT;
   begin
      Expect_Line ("# c" & LF & "a" & HT & "b" & LF & "1" & LF, "3");
      Expect_Line ("a" & HT & "b" & LF & "1" & HT & "2" & LF & "3" & LF, "3");
   end Test_Bad_Row;

   procedure Test_Reader_Edges (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      CR   : constant Character := ASCII.CR;
      LF   : constant Character := ASCII.LF;
      HT   : constant Character := ASCII.HT;
      Data : constant Fixture_Reader.Table :=
        Fixture_Reader.Parse
          ("# comment"
           & CR
           & LF
           & "left"
           & HT
           & "right"
           & CR
           & LF
           & "x"
           & HT
           & CR
           & LF
           & "# skip"
           & CR
           & LF
           & HT
           & "y");
   begin
      Assert (Natural (Data.Rows.Length) = 2, "CRLF and final line");
      Assert (Fixture_Reader.Field (Data, 1, "right") = "", "empty last");
      Assert (Fixture_Reader.Field (Data, 2, "left") = "", "empty first");
      Assert (Fixture_Reader.Field (Data, 2, "right") = "y", "last field");
      Assert (Fixture_Reader.Col (Data, "missing") = 0, "missing column");
      Expect_Line ("" & LF, "1");
      Expect_Line ("a" & LF & "x" & HT & "y", "2");
   end Test_Reader_Edges;

   procedure Test_Floats (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      V : Long_Float;
      P : Boolean;
   begin
      Fixture_Reader.Parse_Float ("nan", V, P);
      Assert (P and then V /= V, "nan");
      Fixture_Reader.Parse_Float ("-inf", V, P);
      Assert (P and then V < Long_Float'First, "-inf");
      Fixture_Reader.Parse_Float ("-", V, P);
      Assert (not P, "dash is absent");
      Assert (not Replay.Same_Value ("nan", "NaN"), "exact text");
      Assert
        (not Replay.Same_Value ("9007199254740992", "9007199254740993"),
         "distinct integers above float precision");
      Assert (not Replay.Same_Value ("1.5", "1.25"), "differ");
   end Test_Floats;

   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Data         : constant Fixture_Reader.Table :=
        Fixture_Reader.Read ("tests/fixtures/values.tsv");
      Name         : constant String :=
        Fixture_Reader.Field (Data, 1, "function");
      Rows, Failed : Natural;
   begin
      Replay.Run (Data, Name, Replay_Fns.Echo_Out'Access, Rows, Failed);
      Assert (Rows > 0 and then Failed = 0, "replay accepts equal rows");
      Replay.Run (Data, Name, Replay_Fns.Wrong'Access, Rows, Failed);
      Assert (Failed = Rows, "replay rejects wrong rows");
   end Test_Replay;

   function Arg
     (Data : Fixture_Reader.Table; Row : Positive; Key : String) return U64;
   function Error_Text (E : Error) return String;
   function Value (R : Element_Result) return String;
   function Evaluate
     (Data : Fixture_Reader.Table; Row : Positive) return String;
   procedure Check_Replay;
   procedure Check_Laws;
   procedure Check_Primes;
   procedure Check_Errors;

   function Arg
     (Data : Fixture_Reader.Table; Row : Positive; Key : String) return U64
   is
      Args  : constant String := Fixture_Reader.Field (Data, Row, "args");
      Start : constant Natural := Ada.Strings.Fixed.Index (Args, Key & "=");
      Last  : Natural := Start + Key'Length + 1;
   begin
      Assert (Start > 0, "missing argument " & Key);
      while Last <= Args'Last and then Args (Last) /= ';' loop
         Last := Last + 1;
      end loop;
      return U64'Value (Args (Start + Key'Length + 1 .. Last - 1));
   end Arg;

   function Error_Text (E : Error) return String is
   begin
      case E.Kind is
         when Ok            =>
            return "";

         when Invalid_Input =>
            return "InvalidInput:" & Image (E.Name);

         when No_Inverse    =>
            return "NoInverse";

         when others        =>
            return Message (E);
      end case;
   end Error_Text;

   function Value (R : Element_Result) return String is
   begin
      if R.Status.Kind /= Ok then
         return Error_Text (R.Status);
      end if;
      return
        "value=" & Ada.Strings.Fixed.Trim (R.Value'Image, Ada.Strings.Left);
   end Value;

   function Evaluate
     (Data : Fixture_Reader.Table; Row : Positive) return String
   is
      Name   : constant String := Fixture_Reader.Field (Data, Row, "function");
      F      : Fp;
      A, B   : U32 := 0;
      Result : Element_Result;
   begin
      if Name = "field::is_prime" then
         if Is_Prime (U32 (Arg (Data, Row, "n"))) then
            return "value=true";
         end if;
         return "value=false";
      end if;
      declare
         Built : constant Field_Result := New_Fp (U32 (Arg (Data, Row, "p")));
      begin
         if Built.Status.Kind /= Ok then
            return Error_Text (Built.Status);
         end if;
         F := Built.Value;
      end;
      if Name = "field::new" then
         return
           "p=" & Ada.Strings.Fixed.Trim (Modulus (F)'Image, Ada.Strings.Left);
      elsif Name = "field::primitive_root" then
         return Value ((Value => Primitive_Root (F), Status => (Kind => Ok)));
      end if;
      A := U32 (Arg (Data, Row, "a"));
      if Name = "field::add"
        or else Name = "field::sub"
        or else Name = "field::mul"
        or else Name = "field::div"
      then
         B := U32 (Arg (Data, Row, "b"));
      end if;
      if Name = "field::add" then
         Result.Value := Add (F, A, B);
      elsif Name = "field::sub" then
         Result.Value := Sub (F, A, B);
      elsif Name = "field::mul" then
         Result.Value := Mul (F, A, B);
      elsif Name = "field::div" then
         Result := Divide (F, A, B);
      elsif Name = "field::neg" then
         Result.Value := Neg (F, A);
      elsif Name = "field::inv" then
         Result := Inv (F, A);
      elsif Name = "field::pow" then
         Result.Value := Pow (F, A, Arg (Data, Row, "e"));
      elsif Name = "field::order" then
         declare
            R : constant Order_Result := Order (F, A);
         begin
            if R.Status.Kind /= Ok then
               return Error_Text (R.Status);
            end if;
            return
              "value="
              & Ada.Strings.Fixed.Trim (R.Value'Image, Ada.Strings.Left);
         end;
      else
         Assert (False, "unhandled field function " & Name);
      end if;
      return Value (Result);
   end Evaluate;

   procedure Check_Replay is
      Data                 : constant Fixture_Reader.Table :=
        Fixture_Reader.Read ("tests/fixtures/values.tsv");
      Names                : constant array (Positive range <>) of Text :=
        [To_Text ("new"),
         To_Text ("is_prime"),
         To_Text ("add"),
         To_Text ("sub"),
         To_Text ("mul"),
         To_Text ("div"),
         To_Text ("neg"),
         To_Text ("inv"),
         To_Text ("order"),
         To_Text ("pow"),
         To_Text ("primitive_root")];
      Counts               : constant array (Names'Range) of Natural :=
        [14, 14, 63, 63, 63, 63, 54, 54, 54, 54, 9];
      Rows, Failed, Errors : Natural;
   begin
      for I in Names'Range loop
         declare
            Name : constant String := "field::" & Image (Names (I));
         begin
            Replay.Run
              (Data, Name, Evaluate'Unrestricted_Access, Rows, Failed);
            Assert (Rows = Counts (I), Name & " row count");
            Assert (Failed = 0, Name & " fixture mismatch");
            Errors := 0;
            for R in 1 .. Natural (Data.Rows.Length) loop
               if Fixture_Reader.Field (Data, R, "function") = Name
                 and then Fixture_Reader.Field (Data, R, "error") /= "-"
               then
                  Errors := Errors + 1;
               end if;
            end loop;
            case I is
               when 1      =>
                  Assert (Errors = 9, "new errors");

               when 6      =>
                  Assert (Errors = 12, "div errors");

               when 8 | 9  =>
                  Assert (Errors = 20, "inv/order errors");

               when others =>
                  Assert (Errors = 0, "unexpected error rows");
            end case;
         end;
      end loop;
   end Check_Replay;

   procedure Check_Laws is
      Primes : constant array (Positive range <>) of U32 :=
        [2, 3, 7, 65_521, 4_294_967_291];
   begin
      for P of Primes loop
         declare
            F  : constant Fp := New_Fp (P).Value;
            Xs : constant array (Positive range <>) of U32 :=
              [0, 1, 2 mod P, P - 1, P / 2, 123_456_789 mod P];
         begin
            Assert (Modulus (F) = P, "modulus");
            Assert
              (U64 (Reduce (F, U64'Last)) = U64'Last mod U64 (P),
               "wide reduction");
            for A of Xs loop
               Assert (Add (F, A, Neg (F, A)) = 0, "additive inverse");
               Assert (Sub (F, A, A) = 0, "subtract self");
               Assert (Pow (F, A, U64 (P)) = A, "Fermat");
               Assert (Pow (F, A, 0) = 1, "zero exponent");
               if A /= 0 then
                  Assert (Inv (F, A).Status.Kind = Ok, "inverse status");
                  Assert (Mul (F, A, Inv (F, A).Value) = 1, "inverse");
                  Assert (U64 (P - 1) mod Order (F, A).Value = 0, "order");
               end if;
               for B of Xs loop
                  Assert
                    (Mul (F, A, B) = Mul (F => F, A => B, B => A),
                     "commutative");
                  Assert
                    (Add (F, Mul (F, A, B), A) = Mul (F, A, Add (F, B, 1)),
                     "distributive");
               end loop;
            end loop;
            Assert
              (Order (F, Primitive_Root (F)).Value = U64 (P - 1),
               "primitive root order");
         end;
      end loop;
   end Check_Laws;

   procedure Check_Primes is
      Pseudoprimes : constant array (Positive range <>) of U32 :=
        [561,
         1_105,
         1_729,
         2_047,
         1_373_653,
         25_326_001,
         3_215_031_751,
         U32'Last];
      Trial        : Boolean;
      D            : U32;
   begin
      for N in U32 range 0 .. 9_999 loop
         Trial := N >= 2;
         D := 2;
         while D * D <= N loop
            Trial := Trial and then N mod D /= 0;
            D := D + 1;
         end loop;
         Assert (Is_Prime (N) = Trial, "prime trial" & N'Image);
      end loop;
      for N of Pseudoprimes loop
         Assert (not Is_Prime (N), "pseudoprime" & N'Image);
      end loop;
      Assert (Is_Prime (U32'Last - 4), "largest u32 prime");
   end Check_Primes;

   procedure Check_Errors is
      F : constant Fp := New_Fp (7).Value;
   begin
      Assert (New_Fp (4).Status = New_Fp (1).Status, "same invalid p");
      Assert
        (Message (New_Fp (4).Status) = "invalid input p: must be a prime",
         "new error text");
      Assert
        (Order (F, 14).Status
         = Invalid ("a", "zero has no multiplicative order"),
         "order reduces first and names a");
      Assert (Inv (F, 0).Status.Kind = No_Inverse, "zero inverse");
      Assert (Inv (F, 14).Status.Kind = No_Inverse, "multiple inverse");
      Assert
        (Divide (F, U32'Last, 14).Status.Kind = No_Inverse,
         "division checks denominator");
   end Check_Errors;
   procedure Test_Field (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Field (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Check_Replay;
      Check_Laws;
      Check_Primes;
      Check_Errors;
   end Test_Field;

   overriding
   procedure Register_Tests (T : in out Rust_Test) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T,
         Test_Field'Unrestricted_Access,
         "Field fixtures and Rust properties");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Row_Count'Unrestricted_Access, "Fixture row count");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Bad_Row'Unrestricted_Access, "Bad row names the line");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Reader_Edges'Unrestricted_Access, "Fixture reader edges");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Floats'Unrestricted_Access, "Float fields and bits");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Replay'Unrestricted_Access, "Replay helper");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Version'Unrestricted_Access, "Version equals Cargo.toml");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Texts'Unrestricted_Access, "Error texts equal Rust");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Constants'Unrestricted_Access, "Constants equal Rust");
   end Register_Tests;

   overriding
   function Name (T : Rust_Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Rust parity");
   end Name;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (Rust_Case'Unchecked_Access);
      return Result;
   end Suite;

   procedure Run is new AUnit.Run.Test_Runner (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   Run (Reporter);
end Test_Runner;
