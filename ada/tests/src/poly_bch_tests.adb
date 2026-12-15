with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;        use Ada.Strings.Unbounded;
with AUnit.Assertions;             use AUnit.Assertions;
with Fixture_Reader;
with Replay;
with Ricemath_Finite_Fields_Codes; use Ricemath_Finite_Fields_Codes;
with Ricemath_Finite_Fields_Codes.Poly;
with Ricemath_Finite_Fields_Codes.Bch;

package body Poly_Bch_Tests is
   use type U32;
   use type U64;
   use Poly;
   use Bch;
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
   procedure Apply
     (F       : Fp;
      Name    : String;
      A, B, M : Vector;
      C       : U64;
      O       : in out Vector;
      N       : out Natural;
      E       : out Error);
   procedure Apply
     (F       : Fp;
      Name    : String;
      A, B, M : Vector;
      C       : U64;
      O       : in out Vector;
      N       : out Natural;
      E       : out Error) is
   begin
      if Name = "add" then
         Add (F, A, B, O, N, E);
      elsif Name = "sub" then
         Sub (F, A, B, O, N, E);
      elsif Name = "mul" then
         Mul (F, A, B, O, N, E);
      elsif Name = "rem" then
         Remainder (F, A, B, O, N, E);
      elsif Name = "gcd" then
         Gcd (F, A, B, O, N, E);
      elsif Name = "scale" then
         Scale (F, A, U32 (C), O, N, E);
      elsif Name = "monic" then
         Monic (F, A, O, N, E);
      elsif Name = "derivative" then
         Derivative (F, A, O, N, E);
      elsif Name = "mul_mod" then
         Mul_Mod (F, A, B, M, O, N, E);
      elsif Name = "pow_mod" then
         Pow_Mod (F, A, C, M, O, N, E);
      else
         raise Program_Error with "unknown polynomial operation";
      end if;
   end Apply;
   function Evaluate_Poly
     (Data : Fixture_Reader.Table; Row : Positive) return String;
   function Evaluate_Poly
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
      F       : constant Fp := (P => U32 (V ("p")));
   begin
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
         Apply
           (F,
            Name,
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
   end Evaluate_Poly;
   function Evaluate_Bch
     (Data : Fixture_Reader.Table; Row : Positive) return String;
   function Evaluate_Bch
     (Data : Fixture_Reader.Table; Row : Positive) return String
   is
      Full : constant String := Fixture_Reader.Field (Data, Row, "function");
      Args : constant String := Fixture_Reader.Field (Data, Row, "args");
      function V (Key : String) return U64
      is (U64'Value (Arg (Args, Key)));
      Outp : Vector (0 .. 132) := [others => 7];
      E    : Error;
      W    : Word_Result;
      Pair : Pair_Result;
   begin
      if Full = "bch::qr_generators" then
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
   end Evaluate_Bch;
   function Evaluate
     (Data : Fixture_Reader.Table; Row : Positive) return String;
   function Evaluate
     (Data : Fixture_Reader.Table; Row : Positive) return String
   is (if Ada.Strings.Fixed.Index
            (Fixture_Reader.Field (Data, Row, "function"), "poly::")
         = 1
       then Evaluate_Poly (Data, Row)
       else Evaluate_Bch (Data, Row));

   procedure Properties;
   procedure Properties is
      F                                         : constant Fp := (P => 13);
      A                                         : constant Vector :=
        [3, 0, 7, 1, 12, 5, 9];
      B                                         : constant Vector :=
        [2, 11, 4, 6];
      Q, R, Back, G, AB, DA, DB, D1, T1, T2, D2 : Vector (0 .. 132);
      NQ, NR, N, NG, NA, NB, N1, N2             : Natural;
      E                                         : Error;
   begin
      --  Given polynomials, division reconstructs A and gcd divides both.
      Div_Rem (F, A, B, Q, R, NQ, NR, E);
      Assert (E.Kind = Ok and then NR < B'Length, "division");
      Mul (F, Q (0 .. Integer (NQ) - 1), B, Back, N, E);
      Add (F, Back, R, T1, N, E);
      Assert (T1 (0 .. A'Last) = A, "A=QB+R");
      Gcd (F, A, B, G, NG, E);
      Assert (G (NG - 1) = 1, "monic gcd");
      Remainder (F, A, G (0 .. Integer (NG) - 1), R, N, E);
      Assert (E.Kind = Ok and then N = 0, "gcd divides A");
      Remainder (F, B, G (0 .. Integer (NG) - 1), R, N, E);
      Assert (E.Kind = Ok and then N = 0, "gcd divides B");
      Mul (F, A, B, AB, N, E);
      Derivative (F, AB, D1, N1, E);
      Derivative (F, A, DA, NA, E);
      Derivative (F, B, DB, NB, E);
      Mul (F, DA, B, T1, N, E);
      Mul (F, A, DB, T2, N, E);
      Add (F, T1, T2, D2, N2, E);
      Assert (D1 = D2 and then N1 = N2, "derivative product rule");
      Pow_Mod ((P => 7), [0, 1], 49, [1, 0, 1], R, N, E);
      Assert (E.Kind = Ok and then N = 2 and then R (1) = 1, "Frobenius");
      Mul ((P => 5), [1, 1], [1, 1], R (0 .. 1), N, E);
      Assert (E = Buffer_Too_Small_Error ("out", 3), "short product");
      Div_Rem ((P => 5), [1, 2, 3], [1, 1], Q (0 .. 0), R, NQ, NR, E);
      Assert (E = Buffer_Too_Small_Error ("q", 2), "short quotient");
   end Properties;
   function Binary_Rem (A, B : U64) return U64;
   procedure Code_Properties;
   procedure Code_Properties is
      R         : Vector (0 .. 132);
      E         : Error;
      W, Gen, K : Word_Result;
      M         : U32;
      Prim      : constant array (U32 range 3 .. 6) of U32 := [11, 19, 37, 67];
      Seed      : U64 := 17;
      High      : Vector (Natural'Last - 3 .. Natural'Last);
   begin
      --  Given codewords, syndromes vanish and bits recover messages.
      for J in Prim'Range loop
         M := J;
         Gen := Bch_Generator (M, Prim (M), M - 2);
         K := Bch_Dimension (M, Prim (M), M - 2);
         Assert
           (Binary_Rem (2**(2**Natural (M) - 1) or 1, Gen.Value) = 0,
            "BCH generator divides x^n+1");
         Assert
           (Bch_Generator (M, Prim (M), 1).Value = U64 (Prim (M)),
            "Hamming generator");
         for I in 0 .. 19 loop
            Seed := Seed * 6_364_136_223_846_793_005 + 1;
            declare
               Msg : constant U64 :=
                 (if I = 0
                  then 0
                  elsif I = 1
                  then 2**Natural (K.Value) - 1
                  else Seed mod 2**Natural (K.Value));
            begin
               W := Bch_Encode (M, Prim (M), M - 2, Msg);
               Assert
                 (W.Status.Kind = Ok
                  and then W.Value
                           / 2**(2**Natural (M) - 1 - Natural (K.Value))
                           = Msg,
                  "systematic message");
               Assert
                 (W = Cyclic_Encode (2**Natural (M) - 1, Gen.Value, Msg),
                  "cyclic convention");
               Bch_Syndromes (M, Prim (M), M - 2, W.Value, R, E);
               Assert
                 (E.Kind = Ok and then (for all C of R => C = 0),
                  "zero syndromes and tail");
            end;
         end loop;
      end loop;
      Bch_Syndromes (4, 19, 2, 1, High, E);
      Assert
        (E.Kind = Ok and then (for all C of High => C = 1),
         "high output bounds");
      R := [others => 99];
      Bch_Syndromes (4, 19, 2, 2**15, R (1 .. 0), E);
      Assert (E = Invalid ("word", "must be below 2^n"), "word before room");
      Bch_Syndromes (4, 19, 2, 0, R (0 .. 2), E);
      Assert
        (E = Buffer_Too_Small_Error ("out", 4)
         and then (for all C of R => C = 99),
         "unchanged short output");
   end Code_Properties;
   function Binary_Rem (A, B : U64) return U64 is
      R       : U64 := A;
      X, Lead : U64;
      Top     : U64 := 1;
   begin
      while Top <= B / 2 loop
         Top := Top * 2;
      end loop;
      while R >= Top loop
         X := B;
         Lead := Top;
         while Lead <= R / 2 loop
            X := X * 2;
            Lead := Lead * 2;
         end loop;
         R := R xor X;
      end loop;
      return R;
   end Binary_Rem;
   function Product (A, B : U64) return U64;
   function Product (A, B : U64) return U64 is
      R : U64 := 0;
      X : U64 := A;
      Y : U64 := B;
   begin
      while Y /= 0 loop
         if Y mod 2 = 1 then
            R := R xor X;
         end if;
         X := X * 2;
         Y := Y / 2;
      end loop;
      return R;
   end Product;
   procedure Qr_Properties;
   procedure Qr_Properties is
      Lengths                             :
        constant array (Positive range <>) of U32 := [7, 17, 23, 31, 41, 47];
      Pair                                : Pair_Result;
      W                                   : Word_Result;
      G, Messages, Bits, Weight, Distance : U64;
      D                                   : Natural;
   begin
      --  Given QR generators, encoding preserves messages and divisibility.
      for N of Lengths loop
         Pair := Qr_Generators (N);
         Assert
           (Pair.Status.Kind = Ok and then Pair.First < Pair.Second,
            "sorted QR generators");
         Assert
           (Product (Product (Pair.First, Pair.Second), 3)
            = (2**Natural (N) or 1),
            "QR factorization");
         D := Natural ((N - 1) / 2);
         for Which in 1 .. 2 loop
            G := (if Which = 1 then Pair.First else Pair.Second);
            Assert (G / 2**D = 1, "QR degree");
            Messages := (if N <= 31 then 2**(Natural (N) - D) else 256);
            Distance := U64 (N);
            for Msg in U64 range 0 .. Messages - 1 loop
               W := Cyclic_Encode (N, G, Msg);
               Assert
                 (W.Status.Kind = Ok
                  and then W.Value / 2**D = Msg
                  and then W.Value < 2**Natural (N)
                  and then Binary_Rem (W.Value, G) = 0,
                  "QR systematic codeword");
               if Msg /= 0 then
                  Bits := W.Value;
                  Weight := 0;
                  while Bits /= 0 loop
                     Weight := Weight + Bits mod 2;
                     Bits := Bits / 2;
                  end loop;
                  Distance := U64'Min (Distance, Weight);
               end if;
            end loop;
            Assert
              (N > 31 or else Distance * Distance >= U64 (N),
               "QR distance bound");
         end loop;
      end loop;
      --  Given the repetition generator, each supported length encodes one.
      for N in U32 range 2 .. 63 loop
         G := 2**Natural (N) - 1;
         W := Cyclic_Encode (N, G, 1);
         Assert
           (W.Status.Kind = Ok and then W.Value = G, "cyclic length boundary");
      end loop;
   end Qr_Properties;
   procedure Validation;
   procedure Validation is
      type Inputs is record
         M, Prim, T : U32;
      end record;
      Cases    : constant array (Positive range <>) of Inputs :=
        [(1, 0, 0),
         (7, 0, 0),
         (4, 0, 0),
         (4, 31, 0),
         (4, 19, 0),
         (4, 19, U32'Last)];
      Output   : Vector (0 .. 3) := [others => 99];
      E        : Error;
      W        : Word_Result;
      Expected : Error;
      Long     : Vector (0 .. 65) := [others => 1];
      N        : Natural;
   begin
      --  Given several invalid inputs, the first argument fails unchanged.
      for C of Cases loop
         Expected := Bch_Generator (C.M, C.Prim, C.T).Status;
         Assert (Expected.Kind = Invalid_Input, "invalid generator");
         Assert
           (Bch_Dimension (C.M, C.Prim, C.T).Status = Expected,
            "dimension error order");
         Assert
           (Bch_Encode (C.M, C.Prim, C.T, U64'Last).Status = Expected,
            "encode error order");
         Bch_Syndromes (C.M, C.Prim, C.T, U64'Last, Output, E);
         Assert
           (E = Expected and then (for all X of Output => X = 99),
            "syndrome error order and output");
      end loop;
      W := Bch_Encode (4, 19, 2, 128);
      Assert
        (W.Status = Invalid ("message", "must be below 2^k"),
         "message boundary");
      Mul ((P => 5), [1, 5], [1], Output (0 .. 0), N, E);
      Assert
        (E = Invalid ("a", "each coefficient must be below p"),
         "coefficient before buffer");
      Assert
        (Eval ((P => 5), Long, 1).Status
         = Invalid ("a", "degree above MAX_DEGREE"),
         "degree limit");
      Long := [others => 0];
      Long (0) := 1;
      Assert (Eval ((P => 5), Long, 1).Value = 1, "long zero tail");
      Sub ((P => 5), [1, 2], [1, 2], Output, N, E);
      Assert
        (E.Kind = Ok and then N = 0 and then (for all X of Output => X = 0),
         "zero result tail");
   end Validation;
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
   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Properties;
      Code_Properties;
      Qr_Properties;
      Validation;
      Check_File ("tests/fixtures/values.tsv");
      Check_File ("tests/data/qr_codes.tsv");
   end Run;
end Poly_Bch_Tests;
