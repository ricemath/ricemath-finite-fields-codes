with AUnit.Assertions;                     use AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Finite_Fields_Codes;         use Ricemath_Finite_Fields_Codes;
with Ricemath_Finite_Fields_Codes.Rs_Gf2m;
use Ricemath_Finite_Fields_Codes.Rs_Gf2m;

package body Rs_Gf2m_Tests is
   use type U32;
   use type U64;
   use type Symbol;
   use type Byte;

   --  Items of "a,b,c" ("-" is empty).
   function Items (S : String) return Natural;
   function Items (S : String) return Natural is
      Count : Natural := 1;
   begin
      if S = "-" then
         return 0;
      end if;
      for C of S loop
         if C = ',' then
            Count := Count + 1;
         end if;
      end loop;
      return Count;
   end Items;

   function Item (S : String; I : Natural) return Natural;
   function Item (S : String; I : Natural) return Natural is
      First : Natural := S'First;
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
      while Last <= S'Last and then S (Last) /= ',' loop
         Last := Last + 1;
      end loop;
      return Natural'Value (S (First .. Last - 1));
   end Item;

   function Symbols (S : String) return Symbol_Vector
   is ([for I in 0 .. Items (S) - 1 => Symbol (Item (S, I))]);

   function Bytes (S : String) return Byte_Vector
   is ([for I in 0 .. Items (S) - 1 => Byte (Item (S, I))]);

   function Positions (S : String) return Position_Vector
   is ([for I in 0 .. Items (S) - 1 => Item (S, I)]);

   function Same (A : Symbol_Vector; B : Byte_Vector) return Boolean;
   function Same (A : Symbol_Vector; B : Byte_Vector) return Boolean is
   begin
      return
        A'Length = B'Length
        and then (for all I in A'Range =>
                    A (I) = Symbol (B (B'First + I - A'First)));
   end Same;

   procedure Replay_Row
     (Data : Fixture_Reader.Table; Row : Positive; F : Gf2m);
   procedure Replay_Row (Data : Fixture_Reader.Table; Row : Positive; F : Gf2m)
   is
      function Col (Name : String) return String
      is (Fixture_Reader.Field (Data, Row, Name));
      Kind    : constant String := Col ("kind");
      Want    : constant String := Col ("out");
      FR      : constant Natural := Natural'Value (Col ("first_root"));
      N       : constant Natural := Natural'Value (Col ("n"));
      K       : constant Natural := Natural'Value (Col ("k"));
      Status  : Error;
      Length  : Natural;
      Changed : Natural;
      R       : Symbol_Result;
   begin
      if Kind = "mul" or else Kind = "inv" or else Kind = "pow" then
         if Kind = "mul" then
            R := Mul (F, Symbol'Value (Col ("a")), Symbol'Value (Col ("b")));
         elsif Kind = "inv" then
            R := Inv (F, Symbol'Value (Col ("a")));
         else
            R := Pow (F, Symbol'Value (Col ("a")), U64'Value (Col ("b")));
         end if;
         Assert
           (R.Status.Kind = Ok and then R.Value = Symbol'Value (Want),
            "field row" & Row'Image);
         if Kind = "mul" and then F.M <= 8 then
            declare
               Exp     : Symbol_Vector (0 .. Order (F) - 1);
               Log     : Symbol_Vector (0 .. Order (F));
               Product : Symbol_Result;
            begin
               Fill_Tables (F, Exp, Log, Status);
               Assert (Status.Kind = Ok, "table status" & Row'Image);
               Product :=
                 Mul_Tables
                   (F,
                    Exp,
                    Log,
                    Symbol'Value (Col ("a")),
                    Symbol'Value (Col ("b")));
               Assert (Product = R, "table replay" & Row'Image);
               Product :=
                 Add
                   (F,
                    R.Value xor Symbol'Value (Col ("b")),
                    Symbol'Value (Col ("b")));
               Assert (Product = R, "addition replay" & Row'Image);
            end;
         end if;
      elsif Kind = "gen" then
         declare
            Out_V : Symbol_Vector (0 .. N - K + 3) := [others => 9];
         begin
            Generator (F, N - K, FR, Out_V, Length, Status);
            Assert
              (Status.Kind = Ok and then Length = N - K + 1,
               "generator status" & Row'Image);
            Assert
              (Out_V (0 .. Length - 1) = Symbols (Want),
               "generator row" & Row'Image);
            Assert
              ((for all I in Length .. Out_V'Last => Out_V (I) = 0),
               "generator tail" & Row'Image);
         end;
      elsif Kind = "enc" then
         declare
            Out_V : Symbol_Vector (0 .. N - 1) := [others => 9];
            Out_B : Byte_Vector (0 .. N - 1) := [others => 9];
         begin
            Encode (F, N, K, FR, Symbols (Col ("a")), Out_V, Status);
            Assert
              (Status.Kind = Ok and then Out_V = Symbols (Want),
               "encode row" & Row'Image);
            if F.M = 8 then
               Encode_Bytes (F, N, K, FR, Bytes (Col ("a")), Out_B, Status);
               Assert
                 (Status.Kind = Ok and then Same (Out_V, Out_B),
                  "encode bytes row" & Row'Image);
            end if;
         end;
      elsif Kind = "syn" then
         declare
            Out_V : Symbol_Vector (0 .. N - K - 1) := [others => 9];
            Out_B : Symbol_Vector (0 .. N - K - 1) := [others => 9];
         begin
            Syndromes (F, N, K, FR, Symbols (Col ("a")), Out_V, Status);
            Assert
              (Status.Kind = Ok and then Out_V = Symbols (Want),
               "syndrome row" & Row'Image);
            if F.M = 8 then
               Syndromes_Bytes (F, N, K, FR, Bytes (Col ("a")), Out_B, Status);
               Assert
                 (Status.Kind = Ok and then Out_B = Out_V,
                  "syndrome bytes row" & Row'Image);
            end if;
         end;
      else
         declare
            Out_V : Symbol_Vector (0 .. N - 1) := [others => 9];
            Out_B : Byte_Vector (0 .. N - 1) := [others => 9];
            Got   : Natural;
         begin
            Decode
              (F,
               N,
               K,
               FR,
               Symbols (Col ("a")),
               Positions (Col ("b")),
               Out_V,
               Changed,
               Status);
            if Want = "FAIL" then
               Assert
                 (Status.Kind = Decoding_Failure,
                  "decode failure row" & Row'Image);
               Assert
                 ((for all X of Out_V => X = 9),
                  "failure leaves out alone" & Row'Image);
            else
               Assert
                 (Status.Kind = Ok and then Out_V = Symbols (Want),
                  "decode row" & Row'Image);
            end if;
            if F.M = 8 then
               Decode_Bytes
                 (F,
                  N,
                  K,
                  FR,
                  Bytes (Col ("a")),
                  Positions (Col ("b")),
                  Out_B,
                  Got,
                  Status);
               Assert
                 (Status.Kind
                  = (if Want = "FAIL" then Decoding_Failure else Ok)
                  and then Got = Changed
                  and then (if Want = "FAIL"
                            then (for all X of Out_B => X = 9)
                            else Same (Out_V, Out_B)),
                  "decode bytes row" & Row'Image);
            end if;
         end;
      end if;
   end Replay_Row;

   --  One invalid input of each check.
   procedure Run_Invalid (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Run_Invalid (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      F8      : constant Gf2m := New_Gf2m (8, 16#11D#).Value;
      F4      : constant Gf2m := New_Gf2m (4, 16#13#).Value;
      Status  : Error;
      Length  : Natural;
      Changed : Natural;
      Big     : Symbol_Vector (0 .. 254) := [others => 0];
      Small   : Symbol_Vector (0 .. 9) := [others => 0];
      Bytes8  : Byte_Vector (0 .. 14) := [others => 0];
   begin
      Assert
        (New_Gf2m (8, 16#11B#).Status.Kind = Invalid_Input, "x not primitive");
      Assert (Mul (F8, 256, 1).Status.Kind = Invalid_Input, "symbol size");
      Assert (Inv (F8, 0).Status.Kind = No_Inverse, "inverse of zero");
      Encode (F8, 255, 239, 0, [0, 0, 0], Big, Status);
      Assert (Status.Kind = Invalid_Input, "short message");
      Encode (F8, 255, 239, 0, [1 .. 239 => 0], Small, Status);
      Assert (Status.Kind = Buffer_Too_Small, "short output");
      Generator (F4, 4, 0, Small, Length, Status);
      Assert (Status.Kind = Ok and then Length = 5, "generator");
      Encode_Bytes (F4, 15, 11, 0, [1 .. 11 => 0], Bytes8, Status);
      Assert (Status.Kind = Invalid_Input, "bytes need m = 8");
      Decode (F4, 15, 11, 0, [1 .. 15 => 0], [1, 1], Big, Changed, Status);
      Assert (Status.Kind = Invalid_Input, "duplicate erasure");
   end Run_Invalid;

   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class) is
      Data : constant Fixture_Reader.Table :=
        Fixture_Reader.Read ("tests/data/rs_gf2m.tsv");
      Rows : Natural := 0;
   begin
      for Row in 1 .. Natural (Data.Rows.Length) loop
         declare
            Kind  : constant String :=
              Fixture_Reader.Field (Data, Row, "kind");
            Built : constant Field_Result :=
              New_Gf2m
                (Natural'Value (Fixture_Reader.Field (Data, Row, "m")),
                 U32'Value (Fixture_Reader.Field (Data, Row, "poly")));
         begin
            Rows := Rows + 1;
            if Kind = "prim" then
               Assert
                 ((Built.Status.Kind = Ok)
                  = (Fixture_Reader.Field (Data, Row, "out") = "1"),
                  "primitive row" & Row'Image);
            else
               Assert (Built.Status.Kind = Ok, "field" & Row'Image);
               Replay_Row (Data, Row, Built.Value);
            end if;
         end;
      end loop;
      Assert (Rows >= 1600, "all rows replayed");
      Run_Invalid (T);
   end Run;

end Rs_Gf2m_Tests;
