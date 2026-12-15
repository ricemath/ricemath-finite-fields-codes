with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Cases;
with AUnit.Test_Suites;
with Ricemath_Finite_Fields_Codes;

procedure Test_Runner is

   use AUnit.Assertions;
   use Ricemath_Finite_Fields_Codes;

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
   function Suite return AUnit.Test_Suites.Access_Test_Suite;
   Rust_Case : aliased Rust_Test;
   function Same (A, B : Long_Long_Integer) return Boolean
   is (A = B);

   --  Max_Degree as a Real, built from a Long_Float constant as the Rust
   --  code builds a constant from an f64.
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

   overriding
   procedure Register_Tests (T : in out Rust_Test) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Version'Unrestricted_Access, "Version equals Cargo.toml");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Texts'Unrestricted_Access,
         "Error texts equal the Rust Display text");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Constants'Unrestricted_Access,
         "Constants equal the Rust values");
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
      Result.Add_Test
        (Rust_Case'Unchecked_Access);
      return Result;
   end Suite;

   procedure Run is new AUnit.Run.Test_Runner (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   Run (Reporter);
end Test_Runner;
