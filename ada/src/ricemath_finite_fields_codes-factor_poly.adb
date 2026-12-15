with Interfaces;
with Ricemath_Finite_Fields_Codes.Field;

package body Ricemath_Finite_Fields_Codes.Factor_Poly
  with SPARK_Mode => Off  --  Large record values and loops with out parameters.
is
   use type U32;
   use type U64;
   use Sqfree;

   One : constant Poly_Val := (Len => 1, C => [0 => 1, others => 0]);

   --  The next value of the generator of the fixed pseudo-random sequence.
   procedure Next (State : in out U64; Value : out U64);
   procedure Next (State : in out U64; Value : out U64) is
      Z : U64;
   begin
      State := State + 16#9e37_79b9_7f4a_7c15#;
      Z := State;
      Z := (Z xor Interfaces.Shift_Right (Z, 30)) * 16#bf58_476d_1ce4_e5b9#;
      Z := (Z xor Interfaces.Shift_Right (Z, 27)) * 16#94d0_49bb_1331_11eb#;
      Value := Z xor Interfaces.Shift_Right (Z, 31);
   end Next;

   --  One trial split of the monic U with irreducible factors of degree D:
   --  gcd (b, u) with b the trace (p = 2) or a power of the norm (p odd) of
   --  a pseudo-random polynomial.
   function Trial
     (F : Fp; U : Poly_Val; D : Natural; State : in out U64) return Poly_Val;
   function Trial
     (F : Fp; U : Poly_Val; D : Natural; State : in out U64) return Poly_Val
   is
      Raw   : Poly.Vector (0 .. U.Len - 2);
      Value : U64;
      A, B  : Poly_Val;
   begin
      for I in Raw'Range loop
         Next (State, Value);
         Raw (I) := Field.Reduce (F, Value);
      end loop;
      A := Make (Raw);
      B := (if F.P = 2 then (others => <>) else One);
      for I in 0 .. D - 1 loop
         B := (if F.P = 2 then Add (F, B, A) else Mul_Mod (F, B, A, U));
         if I + 1 < D then
            A := Pow_Mod (F, A, U64 (F.P), U);
         end if;
      end loop;
      if F.P /= 2 then
         B := Sub (F, Pow_Mod (F, B, U64 ((F.P - 1) / 2), U), One);
      end if;
      return Gcd (F, B, U);
   end Trial;

   --  Split the monic H (a product of irreducible factors of degree D) into
   --  its factors, each with label Label, appended to R. A stack replaces
   --  recursion.
   procedure Split
     (F     : Fp;
      H     : Poly_Val;
      D     : Natural;
      State : in out U64;
      Label : U32;
      R     : in out Parts);
   procedure Split
     (F     : Fp;
      H     : Poly_Val;
      D     : Natural;
      State : in out U64;
      Label : U32;
      R     : in out Parts)
   is
      type Stack_Array is array (1 .. Max_Degree) of Poly_Val;
      Stack : Stack_Array;
      Top   : Natural := 1;
      Cur   : Poly_Val;
      G     : Poly_Val;
   begin
      Stack (1) := H;
      while Top > 0 loop
         Cur := Stack (Top);
         Top := Top - 1;
         if Cur.Len - 1 = D then
            R.Count := R.Count + 1;
            R.Item (R.Count) := Entry_Of (Cur, Label);
         else
            loop
               G := Trial (F, Cur, D, State);
               exit when G.Len > 1 and then G.Len < Cur.Len;
            end loop;
            Stack (Top + 1) := Quotient (F, Cur, G);
            Stack (Top + 2) := G;
            Top := Top + 2;
         end if;
      end loop;
   end Split;

   procedure Equal_Degree_Factorization
     (F      : Fp;
      Poly_F : Poly.Vector;
      D      : Natural;
      Output : in out Sqfree.Factor_Vector;
      Count  : out Natural;
      Status : out Error)
   is
      P      : Poly_Val;
      Groups : Parts;
      Result : Parts;
      State  : U64 := 0;
   begin
      Count := 0;
      Status := Check_F (F, Poly_F);
      if Status.Kind /= Ok then
         return;
      end if;
      P := Make (Poly_F);
      if P.Len = 1 then
         Status := Invalid ("f", "must be nonconstant");
      elsif D = 0 or else D >= P.Len or else (P.Len - 1) mod D /= 0 then
         Status := Invalid ("d", "must divide the degree of f");
      elsif Gcd (F, P, Derivative (F, P)).Len > 1 then
         Status := Invalid ("f", "must be square-free");
      end if;
      if Status.Kind /= Ok then
         return;
      end if;
      P := Monic (F, P);
      Groups := Distinct_Parts (F, P);
      if Groups.Count /= 1 or else Groups.Item (1).Multiplicity /= U32 (D) then
         Status := Invalid ("f", "all irreducible factors must have degree d");
         return;
      end if;
      Split (F, P, D, State, 1, Result);
      Write_Parts (Result, False, Output, Count, Status);
   end Equal_Degree_Factorization;

   procedure Factor
     (F      : Fp;
      Poly_F : Poly.Vector;
      Output : in out Sqfree.Factor_Vector;
      Count  : out Natural;
      Status : out Error)
   is
      Groups  : Parts;
      Degrees : Parts;
      Result  : Parts;
      State   : U64 := 0;
   begin
      Count := 0;
      Status := Check_F (F, Poly_F);
      if Status.Kind /= Ok then
         return;
      end if;
      Groups := Squarefree_Parts (F, Monic (F, Make (Poly_F)));
      for I in 1 .. Groups.Count loop
         Degrees := Distinct_Parts (F, Poly_Of (Groups.Item (I)));
         for J in 1 .. Degrees.Count loop
            Split
              (F,
               Poly_Of (Degrees.Item (J)),
               Natural (Degrees.Item (J).Multiplicity),
               State,
               Groups.Item (I).Multiplicity,
               Result);
         end loop;
      end loop;
      Write_Parts (Result, False, Output, Count, Status);
   end Factor;
end Ricemath_Finite_Fields_Codes.Factor_Poly;
