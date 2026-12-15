package body Ricemath_Finite_Fields_Codes.Sqfree
  with SPARK_Mode => Off  --  Large values, out loops.
is
   use type U32;
   use type U64;

   X_Poly : constant Poly_Val := (Len => 2, C => [1 => 1, others => 0]);

   function Make (V : Poly.Vector) return Poly_Val is
      Len : constant Natural := Natural (Poly.Degree (V) + 1);
      R   : Poly_Val;
   begin
      R.Len := Len;
      for I in 0 .. Len - 1 loop
         R.C (I) := V (V'First + I);
      end loop;
      return R;
   end Make;

   function Check_F (F : Fp; V : Poly.Vector) return Error is
   begin
      if (for some C of V => C >= F.P) then
         return Invalid ("f", "each coefficient must be below p");
      elsif Poly.Degree (V) > Max_Degree then
         return Invalid ("f", "degree above MAX_DEGREE");
      elsif Poly.Degree (V) < 0 then
         return Invalid ("f", "is the zero polynomial");
      end if;
      return (Kind => Ok);
   end Check_F;

   function Entry_Of (P : Poly_Val; Label : U32) return Factor is
      G : Factor;
   begin
      G.Multiplicity := Label;
      G.Len := P.Len;
      G.Coeffs := Coeff_Array (P.C);
      return G;
   end Entry_Of;

   function Poly_Of (G : Factor) return Poly_Val
   is (Len => G.Len, C => Coeffs (G.Coeffs));

   --  The shape of every Poly call: the result is read back from the buffer.
   function Result (Output : Coeffs; Len : Natural; S : Error)
      return Poly_Val
   is (if S.Kind = Ok then (Len => Len, C => Output) else (others => <>));

   function Gcd (F : Fp; A, B : Poly_Val) return Poly_Val is
      O : Coeffs := [others => 0];
      L : Natural;
      S : Error;
   begin
      Poly.Gcd (F, Slice (A), Slice (B), O, L, S);
      return Result (O, L, S);
   end Gcd;

   function Sub (F : Fp; A, B : Poly_Val) return Poly_Val is
      O : Coeffs := [others => 0];
      L : Natural;
      S : Error;
   begin
      Poly.Sub (F, Slice (A), Slice (B), O, L, S);
      return Result (O, L, S);
   end Sub;

   function Add (F : Fp; A, B : Poly_Val) return Poly_Val is
      O : Coeffs := [others => 0];
      L : Natural;
      S : Error;
   begin
      Poly.Add (F, Slice (A), Slice (B), O, L, S);
      return Result (O, L, S);
   end Add;

   function Mul (F : Fp; A, B : Poly_Val) return Poly_Val is
      O : Coeffs := [others => 0];
      L : Natural;
      S : Error;
   begin
      Poly.Mul (F, Slice (A), Slice (B), O, L, S);
      return Result (O, L, S);
   end Mul;

   function Remainder (F : Fp; A, B : Poly_Val) return Poly_Val is
      O : Coeffs := [others => 0];
      L : Natural;
      S : Error;
   begin
      Poly.Remainder (F, Slice (A), Slice (B), O, L, S);
      return Result (O, L, S);
   end Remainder;

   function Quotient (F : Fp; A, B : Poly_Val) return Poly_Val is
      Q, R   : Coeffs := [others => 0];
      NQ, NR : Natural;
      S      : Error;
   begin
      Poly.Div_Rem (F, Slice (A), Slice (B), Q, R, NQ, NR, S);
      return Result (Q, NQ, S);
   end Quotient;

   function Monic (F : Fp; A : Poly_Val) return Poly_Val is
      O : Coeffs := [others => 0];
      L : Natural;
      S : Error;
   begin
      Poly.Monic (F, Slice (A), O, L, S);
      return Result (O, L, S);
   end Monic;

   function Derivative (F : Fp; A : Poly_Val) return Poly_Val is
      O : Coeffs := [others => 0];
      L : Natural;
      S : Error;
   begin
      Poly.Derivative (F, Slice (A), O, L, S);
      return Result (O, L, S);
   end Derivative;

   function Mul_Mod (F : Fp; A, B, M : Poly_Val) return Poly_Val is
      O : Coeffs := [others => 0];
      L : Natural;
      S : Error;
   begin
      Poly.Mul_Mod (F, Slice (A), Slice (B), Slice (M), O, L, S);
      return Result (O, L, S);
   end Mul_Mod;

   function Pow_Mod (F : Fp; A : Poly_Val; E : U64; M : Poly_Val)
      return Poly_Val
   is
      O : Coeffs := [others => 0];
      L : Natural;
      S : Error;
   begin
      Poly.Pow_Mod (F, Slice (A), E, Slice (M), O, L, S);
      return Result (O, L, S);
   end Pow_Mod;

   --  The canonical order: by label, or by coefficients from the top degree.
   function Less (A, B : Factor; By_Label : Boolean) return Boolean;
   function Less (A, B : Factor; By_Label : Boolean) return Boolean is
   begin
      if By_Label then
         return A.Multiplicity < B.Multiplicity;
      end if;
      for I in reverse Coeff_Index loop
         if A.Coeffs (I) /= B.Coeffs (I) then
            return A.Coeffs (I) < B.Coeffs (I);
         end if;
      end loop;
      return False;
   end Less;

   procedure Write_Parts
     (Source   : Parts;
      By_Label : Boolean;
      Output   : in out Factor_Vector;
      Count    : out Natural;
      Status   : out Error)
   is
      Sorted : Parts := Source;
      Spare  : Factor;
      J      : Integer;
   begin
      Count := 0;
      Status := (Kind => Ok);
      if Output'Length < Source.Count then
         Status := Buffer_Too_Small_Error ("out", Needed => Ricemath_Finite_Fields_Codes.Count (Source.Count));
         return;
      end if;
      for I in 2 .. Sorted.Count loop
         Spare := Sorted.Item (I);
         J := I - 1;
         while J >= 1 and then Less (Spare, Sorted.Item (J), By_Label) loop
            Sorted.Item (J + 1) := Sorted.Item (J);
            J := J - 1;
         end loop;
         Sorted.Item (J + 1) := Spare;
      end loop;
      Output := [others => (others => <>)];
      for I in 1 .. Sorted.Count loop
         Output (Output'First + I - 1) := Sorted.Item (I);
      end loop;
      Count := Sorted.Count;
   end Write_Parts;

   --  Add a part, or multiply it into the part with the same label.
   procedure Add_Part (R : in out Parts; F : Fp; P : Poly_Val; Label : U32);
   procedure Add_Part (R : in out Parts; F : Fp; P : Poly_Val; Label : U32) is
   begin
      for I in 1 .. R.Count loop
         if R.Item (I).Multiplicity = Label then
            R.Item (I) := Entry_Of (Mul (F, Poly_Of (R.Item (I)), P), Label);
            return;
         end if;
      end loop;
      R.Count := R.Count + 1;
      R.Item (R.Count) := Entry_Of (P, Label);
   end Add_Part;

   --  Coefficients at the indices 0, p, 2p, ... : the p-th root in GF (p).
   function Root (F : Fp; C : Poly_Val) return Poly_Val;
   function Root (F : Fp; C : Poly_Val) return Poly_Val is
      Step : constant Natural :=
        (if F.P > Max_Degree then Max_Len else Natural (F.P));
      R    : Poly_Val;
   begin
      R.Len := 1 + (C.Len - 1) / Step;
      for I in 0 .. R.Len - 1 loop
         R.C (I) := C.C (I * Step);
      end loop;
      return R;
   end Root;

   function Squarefree_Parts (F : Fp; P : Poly_Val) return Parts is
      Result : Parts;
      Cur    : Poly_Val := P;
      Scale  : U32 := 1;
      C, W   : Poly_Val;
      Y, Z   : Poly_Val;
      Index  : U32;
   begin
      while Cur.Len > 1 loop
         C := Gcd (F, Cur, Derivative (F, Cur));
         W := Quotient (F, Cur, C);
         Index := 1;
         while W.Len > 1 loop
            Y := Gcd (F, W, C);
            Z := Quotient (F, W, Y);
            if Z.Len > 1 then
               Add_Part (Result, F, Z, Index * Scale);
            end if;
            W := Y;
            C := Quotient (F, C, Y);
            Index := Index + 1;
         end loop;
         exit when C.Len <= 1;
         Cur := Root (F, C);
         Scale := Scale * F.P;
      end loop;
      return Result;
   end Squarefree_Parts;

   function Distinct_Parts (F : Fp; P : Poly_Val) return Parts is
      Result : Parts;
      Cur    : Poly_Val := P;
      H, G   : Poly_Val;
      D      : Natural := 0;
   begin
      H := Remainder (F, X_Poly, Cur);
      while Cur.Len - 1 >= 2 * (D + 1) loop
         D := D + 1;
         H := Pow_Mod (F, H, U64 (F.P), Cur);
         G := Gcd (F, Sub (F, H, X_Poly), Cur);
         if G.Len > 1 then
            Add_Part (Result, F, G, U32 (D));
            Cur := Quotient (F, Cur, G);
            H := Remainder (F, H, Cur);
         end if;
      end loop;
      if Cur.Len > 1 then
         Add_Part (Result, F, Cur, U32 (Cur.Len - 1));
      end if;
      return Result;
   end Distinct_Parts;

   procedure Squarefree_Factorization
     (F      : Fp;
      Poly_F : Poly.Vector;
      Output : in out Factor_Vector;
      Count  : out Natural;
      Status : out Error) is
   begin
      Count := 0;
      Status := Check_F (F, Poly_F);
      if Status.Kind /= Ok then
         return;
      end if;
      Write_Parts
        (Squarefree_Parts (F, Monic (F, Make (Poly_F))),
         True,
         Output,
         Count,
         Status);
   end Squarefree_Factorization;

   procedure Distinct_Degree_Factorization
     (F      : Fp;
      Poly_F : Poly.Vector;
      Output : in out Factor_Vector;
      Count  : out Natural;
      Status : out Error)
   is
      P : Poly_Val;
   begin
      Count := 0;
      Status := Check_F (F, Poly_F);
      if Status.Kind /= Ok then
         return;
      end if;
      P := Make (Poly_F);
      if Gcd (F, P, Derivative (F, P)).Len > 1 then
         Status := Invalid ("f", "must be square-free");
         return;
      end if;
      Write_Parts
        (Distinct_Parts (F, Monic (F, P)), True, Output, Count, Status);
   end Distinct_Degree_Factorization;
end Ricemath_Finite_Fields_Codes.Sqfree;
