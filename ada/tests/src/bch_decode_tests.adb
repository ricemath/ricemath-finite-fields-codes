with Ada.Strings.Fixed;
with AUnit.Assertions;                 use AUnit.Assertions;
with Fixture_Reader;
with Replay;
with Ricemath_Finite_Fields_Codes;     use Ricemath_Finite_Fields_Codes;
with Ricemath_Finite_Fields_Codes.Poly;
with Ricemath_Finite_Fields_Codes.Bch; use Ricemath_Finite_Fields_Codes.Bch;
with Ricemath_Finite_Fields_Codes.Bch_Decode;

package body Bch_Decode_Tests is
   package Decoder renames Ricemath_Finite_Fields_Codes.Bch_Decode;
   use Decoder;
   use type U32;
   use type U64;
   function Evaluate
     (Data : Fixture_Reader.Table; Row : Positive) return String;
   function Evaluate
     (Data : Fixture_Reader.Table; Row : Positive) return String
   is
      Args : constant String := Fixture_Reader.Field (Data, Row, "args");
      function V (Key : String) return U64;
      function V (Key : String) return U64 is
         First : constant Natural := Ada.Strings.Fixed.Index (Args, Key & "=");
         Last  : Natural := First + Key'Length + 1;
      begin
         while Last <= Args'Last and then Args (Last) /= ';' loop
            Last := Last + 1;
         end loop;
         return U64'Value (Args (First + Key'Length + 1 .. Last - 1));
      end V;
      function Num (X : U64) return String
      is (Ada.Strings.Fixed.Trim (X'Image, Ada.Strings.Left));
      R    : constant Decode_Result :=
        Decoder.Bch_Decode
          (U32 (V ("m")), U32 (V ("prim")), U32 (V ("t")), V ("word"));
   begin
      if R.Status.Kind = Invalid_Input then
         return "InvalidInput:" & Image (R.Status.Name);
      elsif R.Status.Kind /= Ok then
         Assert (R.Status.Kind = Decoding_Failure, "unexpected replay error");
         return "DecodingFailure";
      end if;
      return
        "codeword="
        & Num (R.Value.Codeword)
        & ";message="
        & Num (R.Value.Message)
        & ";errors="
        & Num (U64 (R.Value.Errors));
   end Evaluate;
   function Weight (Word : U64) return U32;
   function Weight (Word : U64) return U32 is
      X : U64 := Word;
      N : U32 := 0;
   begin
      while X /= 0 loop
         N := N + U32 (X mod 2);
         X := X / 2;
      end loop;
      return N;
   end Weight;
   procedure Correct (M, Prim, T : U32; Msg, Code, Mask : U64);
   procedure Correct (M, Prim, T : U32; Msg, Code, Mask : U64) is
      R : constant Decode_Result :=
        Decoder.Bch_Decode (M, Prim, T, Code xor Mask);
   begin
      Assert
        (R.Status.Kind = Ok and then R.Value = (Code, Msg, Weight (Mask)),
         "correct codeword, message and count");
   end Correct;
   procedure Exhaustive;
   procedure Exhaustive is
      K        : constant Word_Result := Bch_Dimension (4, 19, 2);
      Messages : constant array (1 .. 3) of U64 :=
        [0, 1, 2**Natural (K.Value) - 1];
   begin
      --  Given three messages, every error mask of weight <= 2 is corrected.
      for Msg of Messages loop
         declare
            C : constant U64 := Bch_Encode (4, 19, 2, Msg).Value;
         begin
            Correct (4, 19, 2, Msg, C, 0);
            for I in 0 .. 14 loop
               Correct (4, 19, 2, Msg, C, 2**I);
               for J in 0 .. I - 1 loop
                  Correct (4, 19, 2, Msg, C, 2**I or 2**J);
               end loop;
            end loop;
         end;
      end loop;
   end Exhaustive;
   function Next (Seed : in out U64) return U64;
   function Next (Seed : in out U64) return U64 is
   begin
      Seed := Seed * 6_364_136_223_846_793_005 + 1;
      return Seed;
   end Next;
   function Pattern (Seed : in out U64; N, W : U32) return U64;
   function Pattern (Seed : in out U64; N, W : U32) return U64 is
      Mask : U64 := 0;
   begin
      while Weight (Mask) < W loop
         Mask := Mask or 2**Natural (Next (Seed) mod U64 (N));
      end loop;
      return Mask;
   end Pattern;
   procedure Larger;
   procedure Larger is
      K        : constant Word_Result := Bch_Dimension (5, 37, 3);
      Messages : constant array (1 .. 3) of U64 :=
        [0, 1, 2**Natural (K.Value) - 1];
      Seed     : U64 := 29;
   begin
      --  Given seeded masks through radius three, recover all message bits.
      for Msg of Messages loop
         declare
            C : constant U64 := Bch_Encode (5, 37, 3, Msg).Value;
         begin
            Correct (5, 37, 3, Msg, C, 0);
            for W in U32 range 1 .. 3 loop
               for Trial in 1 .. 300 loop
                  Correct (5, 37, 3, Msg, C, Pattern (Seed, 31, W));
               end loop;
            end loop;
         end;
      end loop;
   end Larger;
   procedure Beyond;
   procedure Beyond is
      Seed  : U64 := 97;
      Prims : constant array (U32 range 4 .. 6) of U32 := [19, 37, 67];
      S     : Poly.Vector (0 .. 63);
      E     : Error;
   begin
      --  Given too many errors, return a nearby codeword or DecodingFailure.
      for M in Prims'Range loop
         declare
            N : constant U32 := 2**Natural (M) - 1;
            K : constant U64 := Bch_Dimension (M, Prims (M), M - 2).Value;
         begin
            for Trial in 1 .. 100 loop
               declare
                  Msg  : constant U64 := Next (Seed) mod 2**Natural (K);
                  C    : constant U64 :=
                    Bch_Encode (M, Prims (M), M - 2, Msg).Value;
                  Word : constant U64 := C xor Pattern (Seed, N, M - 1);
                  R    : constant Decode_Result :=
                    Decoder.Bch_Decode (M, Prims (M), M - 2, Word);
               begin
                  if R.Status.Kind = Ok then
                     Assert
                       (R.Value.Errors <= M - 2
                        and then Weight (Word xor R.Value.Codeword)
                                 = R.Value.Errors,
                        "bounded correction");
                     Assert
                       (Bch_Encode (M, Prims (M), M - 2, R.Value.Message).Value
                        = R.Value.Codeword,
                        "reencode");
                     Bch_Syndromes
                       (M, Prims (M), M - 2, R.Value.Codeword, S, E);
                     Assert
                       (E.Kind = Ok and then (for all X of S => X = 0),
                        "zero syndromes");
                  else
                     Assert (R.Status.Kind = Decoding_Failure, "failure kind");
                  end if;
               end;
            end loop;
         end;
      end loop;
   end Beyond;
   procedure Validation;
   procedure Validation is
      type Input is record
         M, Prim, T : U32;
         Word       : U64;
      end record;
      Cases : constant array (Positive range <>) of Input :=
        [(1, 0, 0, U64'Last),
         (7, 0, 0, U64'Last),
         (4, 0, 0, U64'Last),
         (4, 31, 0, U64'Last),
         (4, 19, 0, U64'Last),
         (4, 19, U32'Last, U64'Last),
         (4, 19, 8, U64'Last),
         (4, 19, 2, 2**15),
         (6, 67, 4, 2**63)];
      S     : Poly.Vector (0 .. 63);
      E     : Error;
   begin
      --  Given invalid inputs, match the syndrome API's first error and text.
      for C of Cases loop
         Bch_Syndromes (C.M, C.Prim, C.T, C.Word, S, E);
         Assert
           (E.Kind = Invalid_Input
            and then Decoder.Bch_Decode (C.M, C.Prim, C.T, C.Word).Status = E,
            "error order");
      end loop;
   end Validation;
   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Data                 : constant Fixture_Reader.Table :=
        Fixture_Reader.Read ("tests/fixtures/values.tsv");
      Rows, Failed, Errors : Natural := 0;
   begin
      --  Given decoder fixtures, exact replay includes each error kind/name.
      Replay.Run
        (Data, "bch_decode::bch_decode", Evaluate'Access, Rows, Failed);
      for I in 1 .. Natural (Data.Rows.Length) loop
         if Fixture_Reader.Field (Data, I, "function")
           = "bch_decode::bch_decode"
           and then Fixture_Reader.Field (Data, I, "error") /= "-"
         then
            Errors := Errors + 1;
         end if;
      end loop;
      Assert (Rows = 214 and then Errors = 35 and then Failed = 0, "replay");
      Exhaustive;
      Larger;
      Beyond;
      Validation;
   end Run;
end Bch_Decode_Tests;
