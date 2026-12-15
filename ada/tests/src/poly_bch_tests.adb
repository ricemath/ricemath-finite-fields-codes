with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;        use Ada.Strings.Unbounded;
with AUnit.Assertions;             use AUnit.Assertions;
with AUnit.Test_Cases;
with Fixture_Reader;
with Replay;
with Ricemath_Finite_Fields_Codes; use Ricemath_Finite_Fields_Codes;
with Ricemath_Finite_Fields_Codes.Poly;
with Ricemath_Finite_Fields_Codes.Bch;

procedure Poly_Bch_Tests (T : in out AUnit.Test_Cases.Test_Case'Class) is
   pragma Unreferenced (T);
   use type U32;
   use type U64;
   use Poly;
   use Bch;
   function Arg (Args, Key : String) return String;
   function Arg (Args, Key : String) return String;
   function Arg (Args, Key : String) return String is
      First : constant Natural := Ada.Strings.Fixed.Index (Args, Key & "=");
      Last  : Natural := First + Key'Length + 1;
   begin
      if First = 0 then
         return "0";
      end if;
      while Last <= Args'Last and then Args (Last) /= ';' loop
         Last := Last + 1;
      end loop;
      return Args (First + Key'Length + 1 .. Last - 1);
   end Arg;
   function List (S : String) return Vector;
   function List (S : String) return Vector;
   function List (S : String) return Vector is
      A     : Vector (0 .. S'Length) := [others => 0];
      N     : Natural := 0;
      First : Positive := S'First + 1;
   begin
      for I in First .. S'Last loop
         if S (I) = ',' or else S (I) = ']' then
            if I > First then
               A (N) := U32'Value (S (First .. I - 1));
               N := N + 1;
            end if;
            First := I + 1;
         end if;
      end loop;
      return A (0 .. Integer (N) - 1);
   end List;
   function Num (V : U64) return String;
   function Num (V : U64) return String
   is (Ada.Strings.Fixed.Trim (V'Image, Ada.Strings.Left));
   function Text (A : Vector; N : Natural) return String;
   function Text (A : Vector; N : Natural) return String;
   function Text (A : Vector; N : Natural) return String;
   function Text (A : Vector; N : Natural) return String;
   function Text (A : Vector; N : Natural) return String is
      S : Unbounded_String := To_Unbounded_String ("[");
   begin
      for I in 0 .. Integer (N) - 1 loop
         if I > 0 then
            Append (S, ",");
         end if;
         Append (S, Num (U64 (A (A'First + I))));
      end loop;
      Assert ((for all I in A'First + N .. A'Last => A (I) = 0), "tail");
      return To_String (S) & "]";
   end Text;
   function Err (E : Error) return String;
   function Err (E : Error) return String
   is (if E.Kind = Invalid_Input
       then "InvalidInput:" & Image (E.Name)
       elsif E.Kind = Buffer_Too_Small
       then "BufferTooSmall:" & Image (E.Buffer_Name)
       elsif E.Kind = No_Value
       then "NoValue"
       else Message (E));
   function Evaluate
     (Data : Fixture_Reader.Table; Row : Positive) return String;
   function Evaluate
     (Data : Fixture_Reader.Table; Row : Positive) return String;
   function Evaluate
     (Data : Fixture_Reader.Table; Row : Positive) return String;
   function Evaluate
     (Data : Fixture_Reader.Table; Row : Positive) return String;
   function Evaluate
     (Data : Fixture_Reader.Table; Row : Positive) return String
   is
      Full    : constant String :=
        Fixture_Reader.Field (Data, Row, "function");
      Args    : constant String := Fixture_Reader.Field (Data, Row, "args");
      Name    : constant String := Full (Full'First + 6 .. Full'Last);
      function V (Key : String) return U64
      is (U64'Value (Arg (Args, Key)));
      A       : constant Vector := List (Arg (Args, "a"));
      B       : constant Vector := List (Arg (Args, "b"));
      M       : constant Vector := List (Arg (Args, "m"));
      Outp, R : Vector (0 .. 132) := [others => 7];
      N, NR   : Natural := 0;
      E       : Error;
      W       : Word_Result;
      Pair    : Pair_Result;
      F       : constant Fp := (P => U32 (V ("p")));
   begin
      if Full (Full'First .. Full'First + 4) = "poly:" then
         if Name = "degree" then
            return
              "value="
              & (if Degree (A) < 0 then "none" else Num (U64 (Degree (A))));
         elsif Name = "eval" then
            declare
               X : constant Element_Result := Eval (F, A, U32 (V ("x")));
            begin
               return
                 (if X.Status.Kind /= Ok
                  then Err (X.Status)
                  else "value=" & Num (U64 (X.Value)));
            end;
         elsif Name = "div_rem" then
            Div_Rem (F, A, B, Outp, R, N, NR, E);
         else
            Compute
              (F,
               (if Name = "rem" then Remainder else Operation'Value (Name)),
               A,
               B,
               M,
               (if Name = "scale" then V ("c") else V ("e")),
               Outp,
               N,
               E);
         end if;
         if E.Kind /= Ok then
            return Err (E);
         elsif Name = "div_rem" then
            return "q=" & Text (Outp, N) & ";r=" & Text (R, NR);
         end if;
         return "out=" & Text (Outp, N);
      elsif Full = "bch::qr_generators" then
         Pair := Qr_Generators (U32 (V ("n")));
         return
           (if Pair.Status.Kind /= Ok
            then Err (Pair.Status)
            else "g1=" & Num (Pair.First) & ";g2=" & Num (Pair.Second));
      elsif Full = "bch::cyclic_encode" then
         W := Cyclic_Encode (U32 (V ("n")), V ("g"), V ("message"));
      elsif Full = "bch::bch_syndromes" then
         Bch_Syndromes
           (U32 (V ("m")),
            U32 (V ("prim")),
            U32 (V ("t")),
            V ("word"),
            Outp,
            E);
         return
           (if E.Kind /= Ok
            then Err (E)
            else "out=" & Text (Outp, Natural (2 * V ("t"))));
      elsif Full = "bch::bch_generator" then
         W := Bch_Generator (U32 (V ("m")), U32 (V ("prim")), U32 (V ("t")));
      elsif Full = "bch::bch_dimension" then
         W := Bch_Dimension (U32 (V ("m")), U32 (V ("prim")), U32 (V ("t")));
      else
         W :=
           Bch_Encode
             (U32 (V ("m")), U32 (V ("prim")), U32 (V ("t")), V ("message"));
      end if;
      return
        (if W.Status.Kind /= Ok
         then Err (W.Status)
         else "value=" & Num (W.Value));
   end Evaluate;
   procedure Check_File (Path : String);
   procedure Check_File (Path : String);
   procedure Check_File (Path : String) is
      Data : constant Fixture_Reader.Table := Fixture_Reader.Read (Path);
      Rows : Natural := 0;
   begin
      --  Given generated rows, when replayed, then text and errors agree.
      for R in 1 .. Natural (Data.Rows.Length) loop
         declare
            Name : constant String :=
              Fixture_Reader.Field (Data, R, "function");
         begin
            if Ada.Strings.Fixed.Index (Name, "poly::") = 1
              or else Ada.Strings.Fixed.Index (Name, "bch::") = 1
            then
               Rows := Rows + 1;
               Assert
                 (Evaluate (Data, R) = Replay.Expected (Data, R),
                  Name & R'Image & " got " & Evaluate (Data, R));
            end if;
         end;
      end loop;
      Assert (Rows > 0, "replay must execute rows");
   end Check_File;
begin
   Check_File ("tests/fixtures/values.tsv");
   Check_File ("tests/data/qr_codes.tsv");
end Poly_Bch_Tests;
