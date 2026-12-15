with Ada.Strings.Fixed;
with AUnit.Assertions;
with AUnit.Test_Cases;
with Fixture_Reader;
with Replay;
with Ricemath_Finite_Fields_Codes.Field;

--  Given the field fixtures, replay each exact row. Then check the Rust laws.
procedure Test_Field (T : in out AUnit.Test_Cases.Test_Case'Class) is
   pragma Unreferenced (T);
   use AUnit.Assertions;
   use Ricemath_Finite_Fields_Codes;
   use Ricemath_Finite_Fields_Codes.Field;
   use type U32;
   use type U64;

   function Arg
     (Data : Fixture_Reader.Table; Row : Positive; Key : String) return U64;
   function Evaluate
     (Data : Fixture_Reader.Table; Row : Positive) return String;
   procedure Check_Replay;
   procedure Check_Laws;
   procedure Check_Primes;
   procedure Check_Errors;

   function Arg
     (Data : Fixture_Reader.Table; Row : Positive; Key : String) return U64
   is
      Args : constant String := Fixture_Reader.Field (Data, Row, "args");
      Start : constant Natural :=
        Ada.Strings.Fixed.Index (Args, Key & "=");
      Last : Natural := Start + Key'Length + 1;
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
         when Ok => return "";
         when Invalid_Input => return "InvalidInput:" & Image (E.Name);
         when No_Inverse => return "NoInverse";
         when others => return Message (E);
      end case;
   end Error_Text;

   function Value (R : Element_Result) return String is
   begin
      if R.Status.Kind /= Ok then
         return Error_Text (R.Status);
      end if;
      return "value=" & Ada.Strings.Fixed.Trim (R.Value'Image, Ada.Strings.Left);
   end Value;

   function Evaluate
     (Data : Fixture_Reader.Table; Row : Positive) return String
   is
      Name : constant String := Fixture_Reader.Field (Data, Row, "function");
      F : Fp;
      A, B : U32 := 0;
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
         return "p=" & Ada.Strings.Fixed.Trim (Modulus (F)'Image, Ada.Strings.Left);
      elsif Name = "field::primitive_root" then
         return Value ((Value => Primitive_Root (F), Status => (Kind => Ok)));
      end if;
      A := U32 (Arg (Data, Row, "a"));
      if Name = "field::add" or else Name = "field::sub"
        or else Name = "field::mul" or else Name = "field::div"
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
            return "value=" & Ada.Strings.Fixed.Trim (R.Value'Image, Ada.Strings.Left);
         end;
      else
         Assert (False, "unhandled field function " & Name);
      end if;
      return Value (Result);
   end Evaluate;

   procedure Check_Replay is
      Data : constant Fixture_Reader.Table :=
        Fixture_Reader.Read ("tests/fixtures/values.tsv");
      Names : constant array (Positive range <>) of Text :=
        [To_Text ("new"), To_Text ("is_prime"), To_Text ("add"),
         To_Text ("sub"), To_Text ("mul"), To_Text ("div"), To_Text ("neg"),
         To_Text ("inv"), To_Text ("order"), To_Text ("pow"),
         To_Text ("primitive_root")];
      Counts : constant array (Names'Range) of Natural :=
        [14, 14, 63, 63, 63, 63, 54, 54, 54, 54, 9];
      Rows, Failed, Errors : Natural;
   begin
      for I in Names'Range loop
         declare
            Name : constant String := "field::" & Image (Names (I));
         begin
            Replay.Run (Data, Name, Evaluate'Unrestricted_Access, Rows, Failed);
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
               when 1 => Assert (Errors = 9, "new errors");
               when 6 => Assert (Errors = 12, "div errors");
               when 8 | 9 => Assert (Errors = 20, "inv/order errors");
               when others => Assert (Errors = 0, "unexpected error rows");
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
            F : constant Fp := New_Fp (P).Value;
            Xs : constant array (Positive range <>) of U32 :=
              [0, 1, 2 mod P, P - 1, P / 2, 123_456_789 mod P];
         begin
            Assert (Modulus (F) = P, "modulus");
            Assert (U64 (Reduce (F, U64'Last)) = U64'Last mod U64 (P),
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
                  Assert (Mul (F, A, B) = Mul (F, B, A), "commutative");
                  Assert (Add (F, Mul (F, A, B), A) =
                            Mul (F, A, Add (F, B, 1)), "distributive");
               end loop;
            end loop;
            Assert (Order (F, Primitive_Root (F)).Value = U64 (P - 1),
                    "primitive root order");
         end;
      end loop;
   end Check_Laws;

   procedure Check_Primes is
      Pseudoprimes : constant array (Positive range <>) of U32 :=
        [561, 1_105, 1_729, 2_047, 1_373_653, 25_326_001,
         3_215_031_751, U32'Last];
      Trial : Boolean;
      D : U32;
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
      Assert (Message (New_Fp (4).Status) =
                "invalid input p: must be a prime", "new error text");
      Assert (Order (F, 14).Status =
                Invalid ("a", "zero has no multiplicative order"),
              "order reduces first and names a");
      Assert (Inv (F, 0).Status.Kind = No_Inverse, "zero inverse");
      Assert (Inv (F, 14).Status.Kind = No_Inverse, "multiple inverse");
      Assert (Divide (F, U32'Last, 14).Status.Kind = No_Inverse,
              "division checks denominator");
   end Check_Errors;
begin
   Check_Replay;
   Check_Laws;
   Check_Primes;
   Check_Errors;
end Test_Field;
