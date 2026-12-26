with Ricemath_Finite_Fields_Codes.Field;
with Ricemath_Finite_Fields_Codes.Reed_Solomon;

package body Ricemath_Finite_Fields_Codes.Rs_Decode
  with SPARK_Mode => Off
is
   use type U32;
   use type U64;
   use Reed_Solomon;

   Ok_Status : constant Error := (Kind => Ok);
   Zero_Buf  : constant Buf := [others => 0];
   Failure   : constant Error := (Kind => Decoding_Failure);

   function Len (B : Buf) return Natural
   is (Poly.Degree (B) + 1);

   function Coeff (B : Buf; I : Integer) return U32
   is (if I in B'Range then B (I) else 0);

   --  Horner sum of B at X.
   function Eval (F : Fp; B : Buf; X : U32) return U32;
   function Eval (F : Fp; B : Buf; X : U32) return U32 is
      Acc : U32 := 0;
   begin
      for I in reverse 0 .. Len (B) - 1 loop
         Acc := Field.Add (F, Field.Mul (F, Acc, X), B (I));
      end loop;
      return Acc;
   end Eval;

   --  A*B with the Rust capacity rule: Overflow when the product needs more
   --  than 2 * Max_Len coefficients.
   procedure Mul_Buf (F : Fp; A, B : Buf; R : out Buf; Status : out Error);
   procedure Mul_Buf (F : Fp; A, B : Buf; R : out Buf; Status : out Error) is
      LA  : constant Natural := Len (A);
      LB  : constant Natural := Len (B);
      Acc : U64;
   begin
      R := Zero_Buf;
      Status := Ok_Status;
      if LA = 0 or else LB = 0 then
         return;
      elsif LA + LB - 1 > 2 * Max_Len then
         Status :=
           Overflow_Error
             ("product degree above the stack polynomial capacity");
         return;
      end if;
      --  Rust keeps 2 * Max_Len coefficients. Only the first Max_Len
      --  are read later, so the others are not stored.
      for K in 0 .. Integer'Min (LA + LB - 2, Max_Len - 1) loop
         Acc := 0;
         for I in Integer'Max (0, K - (LB - 1)) .. Integer'Min (K, LA - 1) loop
            Acc := (Acc + U64 (A (I)) * U64 (B (K - I))) mod U64 (F.P);
         end loop;
         R (K) := Field.Reduce (F, Acc);
      end loop;
   end Mul_Buf;

   --  Berlekamp-Massey from the erasure locator Lambda; the first
   --  discrepancy is coefficient Erased of Gamma*S.
   procedure Locator
     (F      : Fp;
      S      : Buf;
      Count  : Natural;
      Lambda : in out Buf;
      Erased : Natural;
      Length : out Natural;
      Status : out Error);
   procedure Locator
     (F      : Fp;
      S      : Buf;
      Count  : Natural;
      Lambda : in out Buf;
      Erased : Natural;
      Length : out Natural;
      Status : out Error)
   is
      Previous : Buf := Lambda;
      Saved    : Buf;
      Shift    : Natural := 1;
      Last     : U32 := 1;
      D, Scale : U32;
      Q        : Field.Element_Result;
   begin
      Length := Erased;
      Status := Ok_Status;
      for I in Erased .. Count - 1 loop
         D := Coeff (S, I);
         for J in 1 .. Length loop
            D :=
              Field.Add
                (F, D, Field.Mul (F, Coeff (Lambda, J), Coeff (S, I - J)));
         end loop;
         if D = 0 then
            Shift := Shift + 1;
         else
            Saved := Lambda;
            Q := Field.Divide (F, D, Last);
            if Q.Status.Kind /= Ok then
               Status := Q.Status;
               return;
            end if;
            Scale := Q.Value;
            for J in 0 .. Len (Previous) - 1 loop
               if J + Shift in Lambda'Range then
                  Lambda (J + Shift) :=
                    Field.Sub
                      (F,
                       Lambda (J + Shift),
                       Field.Mul (F, Scale, Previous (J)));
               end if;
            end loop;
            if 2 * Length <= I + Erased then
               Length := I + 1 + Erased - Length;
               Previous := Saved;
               Last := D;
               Shift := 1;
            else
               Shift := Shift + 1;
            end if;
         end if;
      end loop;
   end Locator;

   function Check_Erasures
     (N, Count : Natural; Erasures : Position_Vector) return Error;
   function Check_Erasures
     (N, Count : Natural; Erasures : Position_Vector) return Error
   is
      Bad : Boolean := Erasures'Length > Count;
   begin
      for I in Erasures'Range loop
         if Erasures (I) >= N then
            Bad := True;
         end if;
         for J in Erasures'First .. I - 1 loop
            if Erasures (J) = Erasures (I) then
               Bad := True;
            end if;
         end loop;
      end loop;
      if Bad then
         return
           Invalid ("erasures", "must be distinct positions, count <= n-k");
      end if;
      return Ok_Status;
   end Check_Erasures;

   --  Gamma = prod (1 - alpha**position x) over the erasures.
   procedure Erasure_Locator
     (F        : Fp;
      Alpha    : U32;
      Erasures : Position_Vector;
      Gamma    : out Buf;
      Status   : out Error);
   procedure Erasure_Locator
     (F        : Fp;
      Alpha    : U32;
      Erasures : Position_Vector;
      Gamma    : out Buf;
      Status   : out Error)
   is
      Factor, Next : Buf;
   begin
      Gamma := Zero_Buf;
      Gamma (0) := 1;
      Status := Ok_Status;
      for Position of Erasures loop
         Factor := Zero_Buf;
         Factor (0) := 1;
         Factor (1) := Field.Neg (F, Field.Pow (F, Alpha, U64 (Position)));
         Mul_Buf (F, Gamma, Factor, Next, Status);
         if Status.Kind /= Ok then
            return;
         end if;
         Gamma := Next;
      end loop;
   end Erasure_Locator;

   function Derivative (F : Fp; A : Buf) return Buf;
   function Derivative (F : Fp; A : Buf) return Buf is
      R : Buf := Zero_Buf;
   begin
      for I in 1 .. Len (A) - 1 loop
         R (I - 1) := Field.Mul (F, Field.Reduce (F, U64 (I)), A (I));
      end loop;
      return R;
   end Derivative;

   --  Chien search and Forney: fix Corrected in place. Changed counts changed
   --  symbols; Errors counts those outside the erasures.
   procedure Correct
     (F                      : Fp;
      N                      : Natural;
      Alpha                  : U32;
      Lambda, Omega          : Buf;
      Erasures               : Position_Vector;
      Corrected              : in out Buf;
      Roots, Changed, Errors : out Natural;
      Status                 : out Error);
   procedure Correct
     (F                      : Fp;
      N                      : Natural;
      Alpha                  : U32;
      Lambda, Omega          : Buf;
      Erasures               : Position_Vector;
      Corrected              : in out Buf;
      Roots, Changed, Errors : out Natural;
      Status                 : out Error)
   is
      Derived : constant Buf := Derivative (F, Lambda);
      Inverse : constant Field.Element_Result := Field.Inv (F, Alpha);
      Root    : U32 := 1;
      Den     : U32;
      Mag     : Field.Element_Result;
   begin
      Roots := 0;
      Changed := 0;
      Errors := 0;
      Status := Inverse.Status;
      if Status.Kind /= Ok then
         return;
      end if;
      for I in 0 .. N - 1 loop
         if Eval (F, Lambda, Root) = 0 then
            Roots := Roots + 1;
            Den := Eval (F, Derived, Root);
            if Den = 0 then
               Status := Failure;
               return;
            end if;
            Mag := Field.Divide (F, Field.Neg (F, Eval (F, Omega, Root)), Den);
            if Mag.Status.Kind /= Ok then
               Status := Mag.Status;
               return;
            end if;
            Corrected (I) := Field.Sub (F, Corrected (I), Mag.Value);
            if Mag.Value /= 0 then
               Changed := Changed + 1;
               if (for all E of Erasures => E /= I) then
                  Errors := Errors + 1;
               end if;
            end if;
         end if;
         Root := Field.Mul (F, Root, Inverse.Value);
      end loop;
   end Correct;

   procedure Rs_Decode
     (F       : Fp;
      N, K    : Natural;
      Alpha   : U32;
      Word    : Poly.Vector;
      Output  : in out Poly.Vector;
      Changed : out Natural;
      Status  : out Error) is
   begin
      Rs_Decode_Erasures
        (F, N, K, Alpha, Word, No_Erasures, Output, Changed, Status);
   end Rs_Decode;

   procedure Check_Erasure_Input
     (F             : Fp;
      N, K          : Natural;
      Alpha         : U32;
      Word          : Poly.Vector;
      Erasures      : Position_Vector;
      Output_Length : Natural;
      Status        : out Error);

   procedure Check_Erasure_Input
     (F             : Fp;
      N, K          : Natural;
      Alpha         : U32;
      Word          : Poly.Vector;
      Erasures      : Position_Vector;
      Output_Length : Natural;
      Status        : out Error)
   is
   begin
      Status := Check_Code (F, N, K, Alpha);
      if Status.Kind /= Ok then
         return;
      end if;
      if Word'Length /= N then
         Status := Invalid ("word", "wrong number of symbols");
      elsif (for some X of Word => X >= F.P) then
         Status := Invalid ("word", "symbol not below p");
      elsif Output_Length < N then
         Status :=
           Buffer_Too_Small_Error
             ("out", Ricemath_Finite_Fields_Codes.Count (N));
      else
         Status := Check_Erasures (N, N - K, Erasures);
      end if;
   end Check_Erasure_Input;

   procedure Rs_Decode_Erasures
     (F        : Fp;
      N, K     : Natural;
      Alpha    : U32;
      Word     : Poly.Vector;
      Erasures : Position_Vector;
      Output   : in out Poly.Vector;
      Changed  : out Natural;
      Status   : out Error)
   is
      Count                              : Natural := 0;
      Values                             : Poly.Vector (0 .. Max_Degree - 1);
      Gamma, Lambda, S, Omega, Corrected : Buf;
      Length, Roots, Errors              : Natural;
      Dummy                              : Poly.Vector (0 .. Max_Degree - 1);
   begin
      Changed := 0;
      Count := N - K;
      Check_Erasure_Input
        (F, N, K, Alpha, Word, Erasures, Output'Length, Status);
      if Status.Kind /= Ok then
         return;
      end if;
      Erasure_Locator (F, Alpha, Erasures, Gamma, Status);
      if Status.Kind /= Ok then
         return;
      end if;
      Rs_Syndromes (F, N, K, Alpha, Word, Values, Status);
      if Status.Kind /= Ok then
         return;
      end if;
      S := Zero_Buf;
      S (Values'Range) := Values;
      Lambda := Gamma;
      Locator (F, S, Count, Lambda, Erasures'Length, Length, Status);
      if Status.Kind /= Ok then
         return;
      elsif 2 * Length > Count + Erasures'Length
        or else Poly.Degree (Lambda) /= Length
      then
         Status := Failure;
         return;
      end if;
      Mul_Buf (F, S, Lambda, Omega, Status);
      if Status.Kind /= Ok then
         return;
      end if;
      for I in Count .. Max_Degree loop
         Omega (I) := 0;
      end loop;
      Corrected := Zero_Buf;
      for I in 0 .. N - 1 loop
         Corrected (I) := Word (Word'First + I);
      end loop;
      Correct
        (F,
         N,
         Alpha,
         Lambda,
         Omega,
         Erasures,
         Corrected,
         Roots,
         Changed,
         Errors,
         Status);
      if Status.Kind /= Ok then
         Changed := 0;
         return;
      elsif Roots /= Length or else 2 * Errors + Erasures'Length > Count then
         Changed := 0;
         Status := Failure;
         return;
      end if;
      for I in Output'Range loop
         Output (I) := Coeff (Corrected, I - Output'First);
      end loop;
      Rs_Syndromes
        (F,
         N,
         K,
         Alpha,
         Output (Output'First .. Output'First + N - 1),
         Dummy,
         Status);
      if Status.Kind /= Ok or else (for some X of Dummy => X /= 0) then
         Changed := 0;
         Status := (if Status.Kind /= Ok then Status else Failure);
      end if;
   end Rs_Decode_Erasures;
end Ricemath_Finite_Fields_Codes.Rs_Decode;
