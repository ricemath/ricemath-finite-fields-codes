with Ada.Strings.Fixed;
with AUnit.Assertions;             use AUnit.Assertions;
with Fixture_Reader;
with Replay;
with Ricemath_Finite_Fields_Codes; use Ricemath_Finite_Fields_Codes;
with Ricemath_Finite_Fields_Codes.Poly;
with Ricemath_Finite_Fields_Codes.Irreducible;

package body Irreducible_Tests is
   use type U32;
   use Poly;
   use Irreducible;
   use type Irreducible.Order_Result;
   function Evaluate
     (Data : Fixture_Reader.Table; Row : Positive) return String;
   function Evaluate
     (Data : Fixture_Reader.Table; Row : Positive) return String
   is
      Args  : constant String := Fixture_Reader.Field (Data, Row, "args");
      Split : constant Natural := Ada.Strings.Fixed.Index (Args, ";f=[");
      F     : constant Fp :=
        (P => U32'Value (Args (Args'First + 2 .. Split - 1)));
      A     : Vector (0 .. Args'Length) := [others => 0];
      N     : Natural := 0;
      First : Positive := Split + 4;
   begin
      for I in First .. Args'Last loop
         if Args (I) = ',' or else Args (I) = ']' then
            if I > First then
               A (N) := U32'Value (Args (First .. I - 1));
               N := N + 1;
            end if;
            First := I + 1;
         end if;
      end loop;
      if Fixture_Reader.Field (Data, Row, "function")
        = "irreducible::order_of_x"
      then
         declare
            R : constant Order_Result :=
              Order_Of_X (F, A (0 .. Integer (N) - 1));
         begin
            if R.Status.Kind = Invalid_Input then
               return "InvalidInput:" & Image (R.Status.Name);
            elsif R.Status.Kind = Overflow then
               return "Overflow";
            end if;
            Assert (R.Status.Kind = Ok, "order status");
            return
              "value="
              & Ada.Strings.Fixed.Trim (R.Value'Image, Ada.Strings.Left);
         end;
      end if;
      declare
         R : constant Boolean_Result :=
           (if Fixture_Reader.Field (Data, Row, "function")
              = "irreducible::is_primitive"
            then Is_Primitive (F, A (0 .. Integer (N) - 1))
            else Is_Irreducible (F, A (0 .. Integer (N) - 1)));
      begin
         if R.Status.Kind = Invalid_Input then
            return "InvalidInput:" & Image (R.Status.Name);
         end if;
         if R.Status.Kind = Overflow then
            return "Overflow";
         end if;
         Assert (R.Status.Kind = Ok, "unexpected error");
         return (if R.Value then "value=true" else "value=false");
      end;
   end Evaluate;
   function Candidate (Code, P : U32; N : Positive) return Vector;
   function Candidate (Code, P : U32; N : Positive) return Vector is
      A : Vector (0 .. N) := [others => 0];
      X : U32 := Code;
   begin
      for I in 0 .. N - 1 loop
         A (I) := X mod P;
         X := X / P;
      end loop;
      A (N) := 1;
      return A;
   end Candidate;
   function Mobius (N : Positive) return Integer;
   function Mobius (N : Positive) return Integer is
      Remaining : Positive := N;
      Sign      : Integer := 1;
   begin
      for Q in 2 .. N loop
         if Remaining mod Q = 0 then
            Remaining := Remaining / Q;
            Sign := -Sign;
            if Remaining mod Q = 0 then
               return 0;
            end if;
         end if;
      end loop;
      return Sign;
   end Mobius;
   function Trial_Irreducible (F : Fp; A : Vector) return Boolean;
   function Trial_Irreducible (F : Fp; A : Vector) return Boolean is
      R   : Vector (0 .. Max_Degree);
      Len : Natural;
      E   : Error;
   begin
      --  Independent route: try every monic divisor up to half the degree.
      for D in 1 .. Degree (A) / 2 loop
         for Code in U32 range 0 .. F.P**D - 1 loop
            Remainder (F, A, Candidate (Code, F.P, D), R, Len, E);
            Assert (E.Kind = Ok, "trial remainder");
            if Len = 0 then
               return False;
            end if;
         end loop;
      end loop;
      return True;
   end Trial_Irreducible;
   procedure Gauss_Counts;
   procedure Gauss_Counts is
      Count, Sum : Natural;
   begin
      --  Given all monic polynomials, Rabin counts equal the Gauss formula.
      for P in U32 range 2 .. 3 loop
         for N in 1 .. (if P = 2 then 8 else 5) loop
            Count := 0;
            Sum := 0;
            for Code in U32 range 0 .. P**N - 1 loop
               declare
                  R : constant Boolean_Result :=
                    Is_Irreducible ((P => P), Candidate (Code, P, N));
               begin
                  Assert (R.Status.Kind = Ok, "valid candidate");
                  if N <= 5 then
                     Assert
                       (R.Value
                        = Trial_Irreducible ((P => P), Candidate (Code, P, N)),
                        "trial division agrees");
                  end if;
                  if R.Value then
                     Count := Count + 1;
                  end if;
               end;
            end loop;
            for D in 1 .. N loop
               if N mod D = 0 then
                  Sum := Sum + Mobius (D) * Integer (P**(N / D));
               end if;
            end loop;
            Assert (Count = Sum / N, "Gauss count" & P'Image & N'Image);
         end loop;
      end loop;
   end Gauss_Counts;
   procedure Products;
   procedure Products is
      F       : constant Fp := (P => 7);
      Seed    : U32 := 17;
      Product : Vector (0 .. 9);
      Len     : Natural;
      E       : Error;
   begin
      --  Given nonconstant factors, their product must be reducible.
      for I in 0 .. 19 loop
         Seed := (Seed * 109 + 89) mod 65_521;
         declare
            A : constant Vector := Candidate (Seed, 7, 1 + I mod 4);
         begin
            Seed := (Seed * 109 + 89) mod 65_521;
            Mul (F, A, Candidate (Seed, 7, 1 + I mod 3), Product, Len, E);
            Assert (E.Kind = Ok, "product");
            declare
               R : constant Boolean_Result :=
                 Is_Irreducible (F, Product (0 .. Len - 1));
            begin
               Assert (R.Status.Kind = Ok and then not R.Value, "reducible");
            end;
         end;
      end loop;
   end Products;
   procedure Validation;
   procedure Validation is
      F    : constant Fp := (P => 7);
      Long : Vector (0 .. Max_Degree + 1) := [others => 1];
      High : constant Vector (Natural'Last - 2 .. Natural'Last) := [0, 3, 0];
   begin
      --  Given invalid degrees, count calls reject both endpoints.
      for M in 0 .. Max_Degree + 1 loop
         if M = 0 or else M = Max_Degree + 1 then
            Assert
              (Count_Irreducible (F, M).Status.Kind = Invalid_Input,
               "invalid irreducible count degree");
            Assert
              (Count_Primitive (F, M).Status.Kind = Invalid_Input,
               "invalid primitive count degree");
         end if;
      end loop;
      --  Given different array bounds, the polynomial has the same order.
      Assert (Order_Of_X (F, High) = Order_Of_X (F, [0, 3]), "order bounds");
      Assert
        (Is_Primitive (F, High) = Is_Primitive (F, [0, 3]),
         "primitive bounds");
      --  Given bad coefficients and degrees, preserve Rust error order/text.
      Long (0) := 7;
      Assert
        (Is_Irreducible (F, Long).Status
         = Invalid ("f", "each coefficient must be below p"),
         "coefficient first");
      Long (0) := 1;
      Assert
        (Is_Irreducible (F, Long).Status
         = Invalid ("f", "degree above MAX_DEGREE"),
         "degree");
      Assert
        (Is_Irreducible (F, []).Status
         = Invalid ("f", "is the zero polynomial"),
         "zero");
      Assert
        (Is_Irreducible (F, [1]).Status
         = Invalid ("f", "degree must be at least 1"),
         "constant");
      Assert (Is_Irreducible (F, High).Value, "high bounds and trailing zero");
      Assert (Is_Irreducible ((P => 2), [0, 1, 0]).Value, "linear x");
      --  Given a nonzero scalar, scaling preserves the answer.
      for Code in U32 range 0 .. 48 loop
         declare
            A      : constant Vector := Candidate (Code, 7, 2);
            Scaled : Vector (4 .. 7) := [others => 0];
         begin
            for I in A'Range loop
               Scaled (4 + I) := (A (I) * 3) mod 7;
            end loop;
            Assert
              (Is_Irreducible (F, A) = Is_Irreducible (F, Scaled), "scaling");
         end;
      end loop;
   end Validation;
   function Evaluate_Count
     (Data : Fixture_Reader.Table; Row : Positive) return String;
   function Evaluate_Count
     (Data : Fixture_Reader.Table; Row : Positive) return String
   is
      Args  : constant String := Fixture_Reader.Field (Data, Row, "args");
      Split : constant Natural := Ada.Strings.Fixed.Index (Args, ";m=");
      F     : constant Fp :=
        (P => U32'Value (Args (Args'First + 2 .. Split - 1)));
      M     : constant Natural :=
        Natural'Value (Args (Split + 3 .. Args'Last));
      R     : constant Count_Result :=
        (if Fixture_Reader.Field (Data, Row, "function")
           = "irreducible::count_irreducible"
         then Count_Irreducible (F, M)
         else Count_Primitive (F, M));
   begin
      if R.Status.Kind = Invalid_Input then
         return "InvalidInput:" & Image (R.Status.Name);
      elsif R.Status.Kind = Overflow then
         return "Overflow";
      end if;
      Assert (R.Status.Kind = Ok, "count status");
      return
        "value=" & Ada.Strings.Fixed.Trim (R.Value'Image, Ada.Strings.Left);
   end Evaluate_Count;
   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Data         : constant Fixture_Reader.Table :=
        Fixture_Reader.Read ("tests/fixtures/values.tsv");
      Rows, Failed : Natural;
   begin
      --  Given integer fixtures, replay each value and error exactly.
      Replay.Run
        (Data, "irreducible::is_irreducible", Evaluate'Access, Rows, Failed);
      Assert (Rows = 70 and then Failed = 0, "all irreducibility fixtures");
      Replay.Run
        (Data, "irreducible::is_primitive", Evaluate'Access, Rows, Failed);
      Assert (Rows > 0 and then Failed = 0, "primitive fixtures");
      Replay.Run
        (Data, "irreducible::order_of_x", Evaluate'Access, Rows, Failed);
      Assert (Rows > 0 and then Failed = 0, "order fixtures");
      declare
         Counts : constant Fixture_Reader.Table :=
           Fixture_Reader.Read ("tests/data/poly_counts.tsv");
      begin
         Replay.Run
           (Counts,
            "irreducible::count_irreducible",
            Evaluate_Count'Access,
            Rows,
            Failed);
         Assert (Rows > 0 and then Failed = 0, "irreducible count fixtures");
         Replay.Run
           (Counts,
            "irreducible::count_primitive",
            Evaluate_Count'Access,
            Rows,
            Failed);
         Assert (Rows > 0 and then Failed = 0, "primitive count fixtures");
      end;
      Gauss_Counts;
      Products;
      Validation;
   end Run;
end Irreducible_Tests;
