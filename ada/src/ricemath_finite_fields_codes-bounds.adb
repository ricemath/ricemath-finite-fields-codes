package body Ricemath_Finite_Fields_Codes.Bounds
  with SPARK_Mode => Off
is
   use type U32;
   use type U64;
   use type U128;

   Max : constant U128 := U128'Last;

   function Fail (E : Error) return Count_Result
   is (Value => 0, Status => E);

   function Overflow_Count (Why : String) return Count_Result
   is (Value => 0, Status => Overflow_Error (Why));

   --  R := A * B; False when the product does not fit.
   procedure Mul_Checked (A, B : U128; R : out U128; Ok : out Boolean);
   procedure Mul_Checked (A, B : U128; R : out U128; Ok : out Boolean) is
   begin
      if A = 0 or else B = 0 then
         R := 0;
         Ok := True;
      elsif A > Max / B then
         R := 0;
         Ok := False;
      else
         R := A * B;
         Ok := True;
      end if;
   end Mul_Checked;

   function Invalid_Q (Q : U32) return Error
   is (if Q < 2 then Invalid ("q", "must be at least 2") else (Kind => Ok));

   function Invalid_N (N : U32) return Error
   is (if N = 0 then Invalid ("n", "must be at least 1") else (Kind => Ok));

   function Invalid_D (N, D : U32) return Error
   is (if D = 0 or else D > N
       then Invalid ("d", "must be in 1..=n")
       else (Kind => Ok));

   --  Checks of the arguments, in the order of Rust.
   function Check (Q, N, D : U32) return Error;
   function Check (Q, N, D : U32) return Error is
      E : Error := Invalid_Q (Q);
   begin
      if E.Kind = Ok then
         E := Invalid_N (N);
      end if;
      if E.Kind = Ok then
         E := Invalid_D (N, D);
      end if;
      return E;
   end Check;

   function Power (Base : U128; Exp : U32) return Count_Result;
   function Power (Base : U128; Exp : U32) return Count_Result is
      Value : U128 := 1;
      Fits  : Boolean;
   begin
      for I in 1 .. Exp loop
         Mul_Checked (Value, Base, Value, Fits);
         if not Fits then
            return Overflow_Count ("bound");
         end if;
      end loop;
      return (Value => Value, Status => (Kind => Ok));
   end Power;

   --  The volume with the inputs already checked.
   function Sphere_Valid (Q, N, R : U32) return Count_Result;
   function Sphere_Valid (Q, N, R : U32) return Count_Result is
      Choose : U128 := 1;
      Q_Term : U128 := 1;
      Sum    : U128 := 1;
      Term   : U128;
      Fits   : Boolean;
   begin
      for I in 1 .. R loop
         declare
            Numerator : constant U128 := U128 (N - I + 1);
            A         : U128 := Choose;
            Divisor   : U128 := U128 (I);
            Common    : U128;
         begin
            while Divisor /= 0 loop
               declare
                  Rem_Value : constant U128 := A mod Divisor;
               begin
                  A := Divisor;
                  Divisor := Rem_Value;
               end;
            end loop;
            Common := A;
            Mul_Checked
              (Choose / Common, Numerator / (U128 (I) / Common), Choose, Fits);
            if not Fits then
               return Overflow_Count ("sphere volume");
            end if;
            Mul_Checked (Q_Term, U128 (Q - 1), Q_Term, Fits);
            if not Fits then
               return Overflow_Count ("sphere volume");
            end if;
            Mul_Checked (Choose, Q_Term, Term, Fits);
            if not Fits or else Sum > Max - Term then
               return Overflow_Count ("sphere volume");
            end if;
            Sum := Sum + Term;
         end;
      end loop;
      return (Value => Sum, Status => (Kind => Ok));
   end Sphere_Valid;

   function Sphere_Volume (Q, N, R : U32) return Count_Result is
   begin
      if Q < 2 then
         return Fail (Invalid ("q", "must be at least 2"));
      elsif R > N then
         return Fail (Invalid ("r", "must be at most n"));
      end if;
      return Sphere_Valid (Q, N, R);
   end Sphere_Volume;

   function Singleton_Bound (Q, N, D : U32) return Count_Result is
      E : constant Error := Check (Q, N, D);
   begin
      if E.Kind /= Ok then
         return Fail (E);
      end if;
      return Power (U128 (Q), N - D + 1);
   end Singleton_Bound;

   function Hamming_Bound (Q, N, D : U32) return Count_Result is
      E : constant Error := Check (Q, N, D);
   begin
      if E.Kind /= Ok then
         return Fail (E);
      end if;
      declare
         Words  : constant Count_Result := Power (U128 (Q), N);
         Volume : Count_Result;
      begin
         if Words.Status.Kind /= Ok then
            return Words;
         end if;
         Volume := Sphere_Valid (Q, N, (D - 1) / 2);
         if Volume.Status.Kind /= Ok then
            return Volume;
         end if;
         return (Value => Words.Value / Volume.Value, Status => (Kind => Ok));
      end;
   end Hamming_Bound;

   function Gilbert_Varshamov_Bound (Q, N, D : U32) return Count_Result is
      E : constant Error := Check (Q, N, D);
   begin
      if E.Kind /= Ok then
         return Fail (E);
      end if;
      declare
         Words  : constant Count_Result := Power (U128 (Q), N);
         Volume : Count_Result;
      begin
         if Words.Status.Kind /= Ok then
            return Words;
         end if;
         Volume := Sphere_Valid (Q, N, D - 1);
         if Volume.Status.Kind /= Ok then
            return Volume;
         end if;
         return
           (Value  =>
              Words.Value
              / Volume.Value
              + (if Words.Value mod Volume.Value /= 0 then 1 else 0),
            Status => (Kind => Ok));
      end;
   end Gilbert_Varshamov_Bound;

   function Plotkin_Bound (N, D : U32) return Count_Result is
      E                      : constant Error := Check (2, N, D);
      Numerator, Denominator : U128;
      N2                     : constant U128 := U128 (N);
      D2                     : constant U128 := U128 (D);
   begin
      if E.Kind /= Ok then
         return Fail (E);
      end if;
      if D mod 2 = 0 and then N2 < 2 * D2 then
         Numerator := D2;
         Denominator := 2 * D2 - N2;
      elsif D mod 2 = 0 and then N2 = 2 * D2 then
         return (Value => 4 * D2, Status => (Kind => Ok));
      elsif D mod 2 = 1 and then N2 < 2 * D2 + 1 then
         Numerator := D2 + 1;
         Denominator := 2 * D2 + 1 - N2;
      elsif D mod 2 = 1 and then N2 = 2 * D2 + 1 then
         return (Value => 4 * D2 + 4, Status => (Kind => Ok));
      else
         return
           Fail (No_Value_Error ("Plotkin bound condition does not hold"));
      end if;
      return (Value => 2 * (Numerator / Denominator), Status => (Kind => Ok));
   end Plotkin_Bound;

   function Griesmer_Length (Q, K : U32; D : U64) return Length_Result is
      Power_Q  : U128 := 1;
      Total    : U128 := 0;
      Distance : constant U128 := U128 (D);
      Done     : U32 := 0;
   begin
      if Q < 2 then
         return (0, Invalid ("q", "must be at least 2"));
      elsif K = 0 then
         return (0, Invalid ("k", "must be at least 1"));
      elsif D = 0 then
         return (0, Invalid ("d", "must be at least 1"));
      end if;
      while Done < K and then Power_Q < Distance loop
         Total :=
           Total
           + Distance / Power_Q
           + (if Distance mod Power_Q /= 0 then 1 else 0);
         Power_Q :=
           (if Power_Q > Max / U128 (Q) then Max else Power_Q * U128 (Q));
         Done := Done + 1;
      end loop;
      --  Once Q**I is at least D, each remaining term is 1.
      Total := Total + U128 (K - Done);
      if Total > U128 (U64'Last) then
         return (0, Overflow_Error ("length"));
      end if;
      return (U64 (Total), (Kind => Ok));
   end Griesmer_Length;
end Ricemath_Finite_Fields_Codes.Bounds;
