with Interfaces;
with Ricemath_Finite_Fields_Codes.Field;

package body Ricemath_Finite_Fields_Codes.Weights
  with SPARK_Mode => Off  --  128-bit checked arithmetic.
is
   use type U32;
   use type U64;
   use type Interfaces.Unsigned_128;

   subtype U128 is Interfaces.Unsigned_128;

   Overflowed   : constant Error := Overflow_Error ("weight arithmetic");
   Max_Messages : constant := 2**24;

   --  The checked operations of i128: Fits is False when the result does not
   --  fit.
   procedure Mul_Checked (A, B : Int128; R : out Int128; Fits : out Boolean);
   procedure Mul_Checked (A, B : Int128; R : out Int128; Fits : out Boolean) is
   begin
      R := 0;
      Fits := True;
      if A = 0 or else B = 0 then
         return;
      elsif A > 0 and then B > 0 then
         Fits := B <= Int128'Last / A;
      elsif A < 0 and then B < 0 then
         Fits :=
           A > Int128'First
           and then B > Int128'First
           and then -B <= Int128'Last / (-A);
      elsif A > 0 then
         Fits := B >= Int128'First / A;
      else
         Fits := A >= Int128'First / B;
      end if;
      if Fits then
         R := A * B;
      end if;
   end Mul_Checked;

   procedure Add_Checked (A, B : Int128; R : out Int128; Fits : out Boolean);
   procedure Add_Checked (A, B : Int128; R : out Int128; Fits : out Boolean) is
   begin
      Fits := (if B > 0 then A <= Int128'Last - B else A >= Int128'First - B);
      R := (if Fits then A + B else 0);
   end Add_Checked;

   --  C (N, K) with the checked products of Rust. Fits is False on overflow.
   procedure Choose (N, K : U32; R : out Int128; Fits : out Boolean);
   procedure Choose (N, K : U32; R : out Int128; Fits : out Boolean) is
      Steps : constant U32 := U32'Min (K, N - K);
   begin
      R := 1;
      Fits := True;
      --  I is 1-based: U32 is modular, so Steps - 1 wraps when Steps is 0.
      for I in 1 .. Steps loop
         Mul_Checked (R, Int128 (N - (I - 1)), R, Fits);
         if not Fits then
            return;
         end if;
         R := R / Int128 (I);
      end loop;
   end Choose;

   --  One term (q-1)**(j-s) C (x, s) C (n-x, j-s).
   procedure Term (Q, N, J, X, S : U32; R : out Int128; Fits : out Boolean);
   procedure Term (Q, N, J, X, S : U32; R : out Int128; Fits : out Boolean) is
      Value : Int128 := 1;
      Part  : Int128;
   begin
      R := 0;
      Fits := True;
      for I in 1 .. J - S loop
         Mul_Checked (Value, Int128 (Q - 1), Value, Fits);
         if not Fits then
            return;
         end if;
      end loop;
      Choose (X, S, Part, Fits);
      if Fits then
         Mul_Checked (Value, Part, Value, Fits);
      end if;
      if Fits then
         Choose (N - X, J - S, Part, Fits);
      end if;
      if Fits then
         Mul_Checked (Value, Part, R, Fits);
      end if;
   end Term;

   function Krawtchouk (Q, N, J, X : U32) return Int128_Result is
      Result : Int128_Result := (Value => 0, Status => (Kind => Ok));
      First  : constant Integer :=
        Integer'Max (0, Integer (J) - (Integer (N) - Integer (X)));
      Last   : constant Integer := Integer (U32'Min (J, X));
      Value  : Int128;
      Fits   : Boolean;
   begin
      if Q < 2 then
         Result.Status := Invalid ("q", "must be at least 2");
      elsif N > 64 then
         Result.Status := Invalid ("n", "must be at most 64");
      elsif J > N then
         Result.Status := Invalid ("j", "must be at most n");
      elsif X > N then
         Result.Status := Invalid ("x", "must be at most n");
      end if;
      if Result.Status.Kind /= Ok then
         return Result;
      end if;
      for S in First .. Last loop
         Term (Q, N, J, X, U32 (S), Value, Fits);
         if Fits then
            Add_Checked
              (Result.Value,
               (if S mod 2 = 0 then Value else -Value),
               Result.Value,
               Fits);
         end if;
         if not Fits then
            return (Value => 0, Status => Overflowed);
         end if;
      end loop;
      return Result;
   end Krawtchouk;

   procedure Check_Weight_Input
     (F             : Fp;
      N, K          : Natural;
      Generator     : Poly.Vector;
      Output_Length : Natural;
      Messages      : out U64;
      Status        : out Error);

   procedure Check_Weight_Input
     (F             : Fp;
      N, K          : Natural;
      Generator     : Poly.Vector;
      Output_Length : Natural;
      Messages      : out U64;
      Status        : out Error)
   is
   begin
      Messages := 1;
      Status := (Kind => Ok);
      if N < 1 or else N > Max_Degree then
         Status := Invalid ("n", "must be in 1..=64");
      elsif K < 1 or else K > N then
         Status := Invalid ("k", "must be in 1..=n");
      end if;
      if Status.Kind /= Ok then
         return;
      end if;
      for I in 1 .. K loop
         Messages := Messages * U64 (F.P);
         exit when Messages > Max_Messages;
      end loop;
      if Messages > Max_Messages then
         Status := Invalid ("k", "too many messages");
      elsif Generator'Length /= K * N
        or else (for some C of Generator => C >= F.P)
      then
         Status := Invalid ("generator", "must have k*n entries below p");
      elsif Output_Length < N + 1 then
         Status := Buffer_Too_Small_Error ("out", Count (N + 1));
      end if;
      if Status.Kind /= Ok then
         return;
      end if;
   end Check_Weight_Input;

   procedure Weight_Distribution
     (F         : Fp;
      N, K      : Natural;
      Generator : Poly.Vector;
      Output    : in out Count_Vector;
      Status    : out Error)
   is
      Messages : U64;
      Word     : array (0 .. Max_Degree - 1) of U32 := [others => 0];
      Counter  : array (0 .. Max_Degree - 1) of U32 := [others => 0];
      Weight   : Natural;
      Row      : Natural;
   begin
      Check_Weight_Input (F, N, K, Generator, Output'Length, Messages, Status);
      if Status.Kind /= Ok then
         return;
      end if;
      Output := [others => 0];
      for M in 1 .. Messages loop
         Weight := 0;
         for J in 0 .. N - 1 loop
            if Word (J) /= 0 then
               Weight := Weight + 1;
            end if;
         end loop;
         Output (Output'First + Weight) := Output (Output'First + Weight) + 1;
         for I in 0 .. K - 1 loop
            Row := Generator'First + I * N;
            for J in 0 .. N - 1 loop
               Word (J) := Field.Add (F, Word (J), Generator (Row + J));
            end loop;
            Counter (I) := Counter (I) + 1;
            exit when Counter (I) < F.P;
            Counter (I) := 0;
         end loop;
      end loop;
   end Weight_Distribution;

   procedure Check_Macwilliams_Input
     (Q             : U32;
      N             : Natural;
      K             : U32;
      A             : Count_Vector;
      Output_Length : Natural;
      Size          : out U128;
      Status        : out Error);

   procedure Check_Macwilliams_Input
     (Q             : U32;
      N             : Natural;
      K             : U32;
      A             : Count_Vector;
      Output_Length : Natural;
      Size          : out U128;
      Status        : out Error)
   is
      Total   : U128 := 0;
      Size_Ok : Boolean := True;
      Bad_A   : constant Error :=
        Invalid ("a", "must be a distribution of size q^k");
   begin
      Size := 0;
      Status := (Kind => Ok);
      if Q < 2 then
         Status := Invalid ("q", "must be at least 2");
      elsif N > 64 then
         Status := Invalid ("n", "must be at most 64");
      elsif A'Length /= N + 1 then
         Status := Bad_A;
      end if;
      if Status.Kind /= Ok then
         return;
      end if;
      Size := 1;
      for I in 1 .. K loop
         exit when not Size_Ok;
         Size_Ok := Size <= U128'Last / U128 (Q);
         Size := (if Size_Ok then Size * U128 (Q) else 0);
      end loop;
      for V of A loop
         Total := Total + U128 (V);
      end loop;
      if not Size_Ok or else Total /= Size then
         Status := Bad_A;
      elsif Output_Length < N + 1 then
         Status := Buffer_Too_Small_Error ("out", Count (N + 1));
      elsif Size > U128 (Int128'Last) then
         Status := Overflowed;
      end if;
      if Status.Kind /= Ok then
         return;
      end if;
   end Check_Macwilliams_Input;

   procedure Macwilliams
     (Q      : U32;
      N      : Natural;
      K      : U32;
      A      : Count_Vector;
      Output : in out Count_Vector;
      Status : out Error)
   is
      Size, Total : U128 := 0;
      Size_Ok     : Boolean := True;
      Divisor     : Int128;
      Sum, Term   : Int128;
      Fits        : Boolean;
      K_Value     : Int128_Result;
      Quotient    : Int128;
      Bad_A       : constant Error :=
        Invalid ("a", "must be a distribution of size q^k");
   begin
      Check_Macwilliams_Input (Q, N, K, A, Output'Length, Size, Status);
      if Status.Kind /= Ok then
         return;
      end if;
      Divisor := Int128 (Size);
      Output := [others => 0];
      for J in 0 .. N loop
         Sum := 0;
         for I in 0 .. N loop
            K_Value := Krawtchouk (Q, U32 (N), U32 (J), U32 (I));
            if K_Value.Status.Kind /= Ok then
               Status := K_Value.Status;
               return;
            end if;
            Mul_Checked (Int128 (A (A'First + I)), K_Value.Value, Term, Fits);
            if Fits then
               Add_Checked (Sum, Term, Sum, Fits);
            end if;
            if not Fits then
               Status := Overflowed;
               return;
            end if;
         end loop;
         if Sum < 0 or else Sum mod Divisor /= 0 then
            Status := Bad_A;
            return;
         end if;
         Quotient := Sum / Divisor;
         if Quotient > Int128 (U64'Last) then
            Status := Overflowed;
            return;
         end if;
         Output (Output'First + J) := U64 (Quotient);
      end loop;
   end Macwilliams;
end Ricemath_Finite_Fields_Codes.Weights;
