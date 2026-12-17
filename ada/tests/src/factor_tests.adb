with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with AUnit.Assertions;             use AUnit.Assertions;
with Fixture_Reader;
with Replay;
with Ricemath_Finite_Fields_Codes; use Ricemath_Finite_Fields_Codes;
with Ricemath_Finite_Fields_Codes.Factor_Poly;
with Ricemath_Finite_Fields_Codes.Field;
with Ricemath_Finite_Fields_Codes.Poly;
with Ricemath_Finite_Fields_Codes.Sqfree;
with Ricemath_Finite_Fields_Codes.Weights;

package body Factor_Tests is
   package SF renames Ricemath_Finite_Fields_Codes.Sqfree;
   package FC renames Ricemath_Finite_Fields_Codes.Factor_Poly;
   package W renames Ricemath_Finite_Fields_Codes.Weights;
   use type U32;
   use type U64;
   use type SF.Factor_Vector;
   use type W.Count_Vector;

   Empty_Factor : constant Factor := (others => <>);

   function Trim (S : String) return String
   is (Ada.Strings.Fixed.Trim (S, Ada.Strings.Left));

   --  The value text of Key in a "k=v;k=v" argument string.
   function Arg (Args, Key : String) return String;
   function Arg (Args, Key : String) return String is
      Text  : constant String := ";" & Args;
      First : constant Natural :=
        Ada.Strings.Fixed.Index (Text, ";" & Key & "=");
      Last  : Natural;
   begin
      if First = 0 then
         return "";
      end if;
      Last := First + Key'Length + 2;
      while Last <= Text'Last and then Text (Last) /= ';' loop
         Last := Last + 1;
      end loop;
      return Text (First + Key'Length + 2 .. Last - 1);
   end Arg;

   function Number (Args, Key : String) return U64
   is (U64'Value (Arg (Args, Key)));

   function Items (S : String) return Natural;
   function Items (S : String) return Natural is
   begin
      if S = "[]" then
         return 0;
      end if;
      return Ada.Strings.Fixed.Count (S, ",") + 1;
   end Items;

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

   function Counts_Of (S : String) return W.Count_Vector
   is ([for I in 0 .. Items (S) - 1 => U64'Value (Item (S, I))]);

   function Error_Text (E : Error) return String;
   function Error_Text (E : Error) return String is
   begin
      case E.Kind is
         when Invalid_Input    =>
            return "InvalidInput:" & Image (E.Name);

         when Buffer_Too_Small =>
            return "BufferTooSmall:" & Image (E.Buffer_Name);

         when Decoding_Failure =>
            return "DecodingFailure";

         when Overflow         =>
            return "Overflow";

         when others           =>
            return E.Kind'Image;
      end case;
   end Error_Text;

   --  True when E has this kind and, for two kinds, this input name.
   function Is_Error (E : Error; Text : String) return Boolean
   is (Error_Text (E) = Text);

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

   function Factors_Text
     (Output : SF.Factor_Vector; N : Natural) return String;
   function Factors_Text
     (Output : SF.Factor_Vector; N : Natural) return String
   is
      Text : Ada.Strings.Unbounded.Unbounded_String :=
        Ada.Strings.Unbounded.To_Unbounded_String ("factors=");
   begin
      if N = 0 then
         return "factors=-";
      end if;
      for I in 0 .. N - 1 loop
         declare
            G : constant Factor := Output (Output'First + I);
         begin
            Ada.Strings.Unbounded.Append
              (Text,
               (if I = 0 then "" else "|")
               & List (Poly.Vector (G.Coeffs (0 .. G.Len - 1)))
               & "^"
               & Trim (G.Multiplicity'Image));
         end;
      end loop;
      return Ada.Strings.Unbounded.To_String (Text);
   end Factors_Text;

   function Evaluate_Factor
     (Data : Fixture_Reader.Table; Row : Positive) return String;
   function Evaluate_Factor
     (Data : Fixture_Reader.Table; Row : Positive) return String
   is
      Name   : constant String := Fixture_Reader.Field (Data, Row, "function");
      Args   : constant String := Fixture_Reader.Field (Data, Row, "args");
      Made   : constant Field.Field_Result :=
        Field.New_Fp (U32 (Number (Args, "p")));
      F      : constant Poly.Vector := Vector_Of (Arg (Args, "f"));
      Output : SF.Factor_Vector (0 .. 69) := [others => Empty_Factor];
      Count  : Natural;
      Status : Error;
   begin
      Assert (Made.Status.Kind = Ok, "fixture prime");
      if Name = "sqfree::squarefree_factorization" then
         SF.Squarefree_Factorization (Made.Value, F, Output, Count, Status);
      elsif Name = "sqfree::distinct_degree_factorization" then
         SF.Distinct_Degree_Factorization
           (Made.Value, F, Output, Count, Status);
      elsif Name = "factor::equal_degree_factorization" then
         FC.Equal_Degree_Factorization
           (Made.Value, F, Natural (Number (Args, "d")), Output, Count,
            Status);
      else
         FC.Factor (Made.Value, F, Output, Count, Status);
      end if;
      if Status.Kind /= Ok then
         return Error_Text (Status);
      end if;
      Assert
        ((for all I in Count .. 69 => Output (I) = Empty_Factor),
         "tail cleared");
      return Factors_Text (Output, Count);
   end Evaluate_Factor;

   function Evaluate_Weights
     (Data : Fixture_Reader.Table; Row : Positive) return String;
   function Evaluate_Weights
     (Data : Fixture_Reader.Table; Row : Positive) return String
   is
      Name   : constant String := Fixture_Reader.Field (Data, Row, "function");
      Args   : constant String := Fixture_Reader.Field (Data, Row, "args");
      Output : W.Count_Vector (0 .. 64) := [others => 7];
      Status : Error;

      function Counts (N : Natural) return String
      is (List ([for I in 0 .. N => U32 (Output (I))]));
   begin
      if Name = "weights::krawtchouk" then
         declare
            R : constant W.Int128_Result :=
              W.Krawtchouk
                (U32 (Number (Args, "q")),
                 U32 (Number (Args, "n")),
                 U32 (Number (Args, "j")),
                 U32 (Number (Args, "x")));
         begin
            return
              (if R.Status.Kind /= Ok
               then Error_Text (R.Status)
               else "value=" & Trim (R.Value'Image));
         end;
      end if;
      declare
         N : constant Natural := Natural (Number (Args, "n"));
      begin
         if Name = "weights::weight_distribution" then
            W.Weight_Distribution
              (Field.New_Fp (U32 (Number (Args, "p"))).Value,
               N,
               Natural (Number (Args, "k")),
               Vector_Of (Arg (Args, "generator")),
               Output,
               Status);
         else
            W.Macwilliams
              (U32 (Number (Args, "q")),
               N,
               U32 (Number (Args, "k")),
               Counts_Of (Arg (Args, "a")),
               Output,
               Status);
         end if;
         if Status.Kind /= Ok then
            return Error_Text (Status);
         end if;
         Assert
           ((for all I in N + 1 .. 64 => Output (I) = 0), "tail cleared");
         return "out=" & Counts (N);
      end;
   end Evaluate_Weights;

   procedure Replay_Rows
     (Data : Fixture_Reader.Table;
      Name : String;
      Item : Replay.Row_Function;
      Rows : Natural);
   procedure Replay_Rows
     (Data : Fixture_Reader.Table;
      Name : String;
      Item : Replay.Row_Function;
      Rows : Natural)
   is
      Seen, Failed : Natural;
   begin
      Replay.Run (Data, Name, Item, Seen, Failed);
      Assert (Failed = 0, Name & ": every row passes");
      Assert (Seen = Rows, Name & ": row count");
   end Replay_Rows;

   --  Ports of the Rust input-check tests of sqfree and factor.
   procedure Input_Checks;
   procedure Input_Checks is
      F3    : constant Fp := Field.New_Fp (3).Value;
      F2    : constant Fp := Field.New_Fp (2).Value;
      None  : SF.Factor_Vector (1 .. 0);
      One   : SF.Factor_Vector (0 .. 0) := [others => Empty_Factor];
      Two   : SF.Factor_Vector (0 .. 1) :=
        [others => (Multiplicity => 9, others => <>)];
      Long  : constant Poly.Vector (0 .. 65) := [others => 1];
      Count : Natural;
      E     : Error;
   begin
      --  Given a zero, out-of-field or non-square-free f, then f is named.
      SF.Squarefree_Factorization (F3, [0, 0], None, Count, E);
      Assert (Is_Error (E, "InvalidInput:f"), "zero f");
      SF.Squarefree_Factorization (F3, [3, 1], None, Count, E);
      Assert (Is_Error (E, "InvalidInput:f"), "coefficient not below p");
      SF.Distinct_Degree_Factorization (F3, [1, 2, 1], None, Count, E);
      Assert (Is_Error (E, "InvalidInput:f"), "not square-free");
      --  Given a short output, then out is named with the needed count.
      SF.Squarefree_Factorization (F3, [1, 1], None, Count, E);
      Assert
        (Is_Error (E, "BufferTooSmall:out") and then E.Needed = 1,
         "needed 1");
      SF.Squarefree_Factorization (F3, [0, 0, 2, 1], One, Count, E);
      Assert
        (Is_Error (E, "BufferTooSmall:out") and then E.Needed = 2,
         "needed 2");
      --  Given a constant f, then count is 0 and the output is cleared.
      SF.Squarefree_Factorization (F3, [2], Two, Count, E);
      Assert
        (E.Kind = Ok
         and then Count = 0
         and then Two = [Empty_Factor, Empty_Factor],
         "constant");
      --  Given the Rust factor input cases over GF (2).
      FC.Factor (F2, Long, None, Count, E);
      Assert (Is_Error (E, "InvalidInput:f"), "too long");
      FC.Equal_Degree_Factorization (F2, [1, 1, 1], 0, None, Count, E);
      Assert (Is_Error (E, "InvalidInput:d"), "d zero");
      FC.Equal_Degree_Factorization (F2, [1, 0, 0, 1], 2, None, Count, E);
      Assert (Is_Error (E, "InvalidInput:d"), "d not dividing");
      FC.Equal_Degree_Factorization (F2, [1, 0, 1], 1, None, Count, E);
      Assert (Is_Error (E, "InvalidInput:f"), "not square-free");
      FC.Factor (F2, [0, 1, 1], None, Count, E);
      Assert
        (Is_Error (E, "BufferTooSmall:out") and then E.Needed = 2,
         "factor needed");
      Two := [others => (Multiplicity => 99, others => <>)];
      FC.Factor (F2, [1, 0], Two, Count, E);
      Assert
        (E.Kind = Ok
         and then Count = 0
         and then Two = [Empty_Factor, Empty_Factor],
         "factor constant");
   end Input_Checks;

   --  Given x^64 + 1 over GF (2), the result is (x + 1)^64.
   procedure Characteristic_Roots;
   procedure Characteristic_Roots is
      F2     : constant Fp := Field.New_Fp (2).Value;
      Output : SF.Factor_Vector (0 .. 69) := [others => Empty_Factor];
      Count  : Natural;
      E      : Error;
      Poly64 : constant Poly.Vector (0 .. 64) := [0 | 64 => 1, others => 0];
   begin
      SF.Squarefree_Factorization (F2, Poly64, Output, Count, E);
      Assert
        (E.Kind = Ok
         and then Count = 1
         and then Output (0).Multiplicity = 64
         and then Output (0).Len = 2
         and then Output (0).Coeffs (0) = 1
         and then Output (0).Coeffs (1) = 1,
         "x^64 + 1 = (x + 1)^64");
   end Characteristic_Roots;

   --  Ports of the Rust input-check tests of weights.
   procedure Weight_Checks;
   procedure Weight_Checks is
      F2     : constant Fp := Field.New_Fp (2).Value;
      Out3   : W.Count_Vector (0 .. 2) := [others => 99];
      Empty  : W.Count_Vector (1 .. 0);
      Big    : W.Count_Vector (0 .. 69) := [others => 99];
      A      : W.Count_Vector (0 .. 64) := [others => 0];
      Status : Error;
      K      : W.Int128_Result;
   begin
      W.Weight_Distribution (F2, 0, 0, [], Empty, Status);
      Assert (Is_Error (Status, "InvalidInput:n"), "n");
      W.Weight_Distribution (F2, 1, 0, [], Empty, Status);
      Assert (Is_Error (Status, "InvalidInput:k"), "k");
      W.Weight_Distribution (F2, 1, 1, [2], Empty, Status);
      Assert (Is_Error (Status, "InvalidInput:generator"), "generator");
      W.Weight_Distribution (F2, 1, 1, [1], Empty, Status);
      Assert
        (Is_Error (Status, "BufferTooSmall:out") and then Status.Needed = 2,
         "weight out");
      --  Given dependent rows, the message multiplicity is kept.
      W.Weight_Distribution (F2, 2, 2, [1, 0, 1, 0], Out3, Status);
      Assert (Status.Kind = Ok and then Out3 = [2, 2, 0], "dependent");
      K := W.Krawtchouk (1, 65, 66, 66);
      Assert (Is_Error (K.Status, "InvalidInput:q"), "q");
      K := W.Krawtchouk (2, 65, 66, 66);
      Assert (Is_Error (K.Status, "InvalidInput:n"), "n");
      K := W.Krawtchouk (2, 1, 2, 2);
      Assert (Is_Error (K.Status, "InvalidInput:j"), "j");
      K := W.Krawtchouk (2, 1, 1, 2);
      Assert (Is_Error (K.Status, "InvalidInput:x"), "x");
      K := W.Krawtchouk (U32'Last, 64, 64, 0);
      Assert (K.Status.Kind = Overflow, "overflow");
      W.Macwilliams (1, 65, 0, [], Empty, Status);
      Assert (Is_Error (Status, "InvalidInput:q"), "mac q");
      W.Macwilliams (2, 65, 0, [], Empty, Status);
      Assert (Is_Error (Status, "InvalidInput:n"), "mac n");
      W.Macwilliams (2, 1, 128, [1, 1], Empty, Status);
      Assert (Is_Error (Status, "InvalidInput:a"), "mac a");
      W.Macwilliams (2, 1, 0, [1, 0], Empty, Status);
      Assert
        (Is_Error (Status, "BufferTooSmall:out") and then Status.Needed = 2,
         "mac out");
      W.Macwilliams (2, 2, 1, [0, 1, 1], Big, Status);
      Assert (Is_Error (Status, "InvalidInput:a"), "sum not q**k");
      W.Macwilliams (4, 0, 0, [1], Big, Status);
      Assert
        (Status.Kind = Ok
         and then Big (0) = 1
         and then (for all I in 1 .. 69 => Big (I) = 0),
         "n = 0");
      A (0) := 1;
      W.Macwilliams (3, 64, 0, A, Big, Status);
      Assert (Status.Kind = Overflow, "q = 3 overflow");
   end Weight_Checks;

   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Values : constant Fixture_Reader.Table :=
        Fixture_Reader.Read ("tests/fixtures/values.tsv");
   begin
      --  Given the fixture rows of the three modules, every row replays
      --  exactly, errors by kind and input name.
      Replay_Rows
        (Values, "sqfree::squarefree_factorization",
         Evaluate_Factor'Access, 31);
      Replay_Rows
        (Values, "sqfree::distinct_degree_factorization",
         Evaluate_Factor'Access, 32);
      Replay_Rows
        (Values, "factor::equal_degree_factorization",
         Evaluate_Factor'Access, 13);
      Replay_Rows
        (Values, "factor::factor", Evaluate_Factor'Access, 31);
      Replay_Rows
        (Values, "weights::weight_distribution",
         Evaluate_Weights'Access, 15);
      Replay_Rows
        (Values, "weights::krawtchouk", Evaluate_Weights'Access, 14);
      Replay_Rows
        (Values, "weights::macwilliams", Evaluate_Weights'Access, 14);
      Input_Checks;
      Characteristic_Roots;
      Weight_Checks;
   end Run;
end Factor_Tests;
