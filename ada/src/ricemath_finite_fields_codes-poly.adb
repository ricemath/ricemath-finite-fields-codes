package body Ricemath_Finite_Fields_Codes.Poly
  with SPARK_Mode => On
is
   use type U32;
   use type U64;
   package FF renames Field;
   Empty : constant Vector (1 .. 0) := [];
   subtype Scratch is Vector (0 .. 2 * Max_Len - 1);
   function Degree (A : Vector) return Integer is
   begin
      for I in reverse A'Range loop
         if A (I) /= 0 then
            return I - A'First;
         end if;
      end loop;
      return -1;
   end Degree;
   function Check
     (F : Fp; A : Vector; Name : String; Nonzero : Boolean := False)
      return Error
   with
     Post =>
       (if Check'Result.Kind = Ok
        then
          Degree (A) <= Max_Degree
          and then (not Nonzero or else Degree (A) >= 0));
   function Check
     (F : Fp; A : Vector; Name : String; Nonzero : Boolean := False)
      return Error
   is (if (for some C of A => C >= F.P)
       then Invalid (Name, "each coefficient must be below p")
       elsif Degree (A) > Max_Degree
       then Invalid (Name, "degree above MAX_DEGREE")
       elsif Nonzero and then Degree (A) < 0
       then Invalid (Name, "is the zero polynomial")
       else (Kind => Ok));
   function Copy (A : Vector) return Scratch
   with
     Pre  => Degree (A) <= Max_Degree,
     Post => Degree (Copy'Result) <= Max_Degree;
   function Copy (A : Vector) return Scratch
   is ([for I in Scratch'Range =>
          (if I < A'Length then A (A'First + I) else 0)]);
   procedure Write
     (A      : Scratch;
      Name   : String;
      Output : in out Vector;
      Len    : out Natural;
      Status : out Error);
   procedure Write
     (A      : Scratch;
      Name   : String;
      Output : in out Vector;
      Len    : out Natural;
      Status : out Error) is
   begin
      Len := Natural (Degree (A) + 1);
      Status := (Kind => Ok);
      if Output'Length < Len then
         Status := Buffer_Too_Small_Error (Name, Count (Len));
         return;
      end if;
      for I in Output'Range loop
         Output (I) :=
           (if I - Output'First < Len then A (I - Output'First) else 0);
      end loop;
   end Write;
   procedure Divide (F : Fp; A, B : Scratch; Q, R : out Scratch)
   with
     Pre  => F.P >= 2 and then Degree (B) >= 0,
     Post => Degree (R) < Degree (B);
   procedure Divide (F : Fp; A, B : Scratch; Q, R : out Scratch) is
      DB      : constant Integer := Degree (B);
      Inverse : constant U32 := FF.Inv (F, B (DB)).Value;
      Shift   : Natural;
      C       : U32;
   begin
      Q := [others => 0];
      R := A;
      while Degree (R) >= DB loop
         pragma Loop_Variant (Decreases => Degree (R));
         Shift := Degree (R) - DB;
         C := FF.Mul (F, R (Degree (R)), Inverse);
         Q (Shift) := C;
         for J in 0 .. DB loop
            R (Shift + J) := FF.Sub (F, R (Shift + J), FF.Mul (F, C, B (J)));
         end loop;
      end loop;
   end Divide;
   function Product (F : Fp; A, B : Scratch) return Scratch
   with Pre => F.P >= 2 and then Degree (A) + Degree (B) < Scratch'Length;
   function Product (F : Fp; A, B : Scratch) return Scratch is
      R : Scratch := [others => 0];
   begin
      for I in 0 .. Degree (A) loop
         for J in 0 .. Degree (B) loop
            R (I + J) := FF.Add (F, R (I + J), FF.Mul (F, A (I), B (J)));
         end loop;
      end loop;
      return R;
   end Product;
   function Residue (F : Fp; A, M : Scratch) return Scratch
   with
     Pre  => F.P >= 2 and then Degree (M) >= 0,
     Post => Degree (Residue'Result) < Degree (M);
   function Residue (F : Fp; A, M : Scratch) return Scratch is
      Q, R : Scratch;
   begin
      Divide (F, A, M, Q, R);
      return R;
   end Residue;
   function Calculate
     (F : Fp; Mode : Operation; A, B, M : Scratch; C : U64) return Scratch
   with
     Pre =>
       F.P >= 2
       and then Degree (A) <= Max_Degree
       and then Degree (B) <= Max_Degree
       and then Degree (M) <= Max_Degree
       and then (Mode /= Monic or else Degree (A) >= 0)
       and then (Mode /= Remainder or else Degree (B) >= 0)
       and then (Mode not in Mul_Mod | Pow_Mod or else Degree (M) >= 0);
   function Calculate
     (F : Fp; Mode : Operation; A, B, M : Scratch; C : U64) return Scratch
   is
      R : Scratch := [others => 0];
      X : Scratch := A;
      Y : Scratch := B;
      K : U32;
   begin
      case Mode is
         when Add | Sub     =>
            for I in Scratch'Range loop
               R (I) :=
                 (if Mode = Add
                  then FF.Add (F, A (I), B (I))
                  else FF.Sub (F, A (I), B (I)));
            end loop;

         when Scale | Monic =>
            K :=
              (if Mode = Scale
               then FF.Reduce (F, C)
               else FF.Inv (F, A (Degree (A))).Value);
            for I in Scratch'Range loop
               R (I) := FF.Mul (F, A (I), K);
            end loop;

         when Mul           =>
            R := Product (F, A, B);

         when Remainder     =>
            R := Residue (F, A, B);

         when Gcd           =>
            while Degree (Y) >= 0 loop
               pragma Loop_Variant (Decreases => Degree (Y));
               R := Residue (F, X, Y);
               X := Y;
               Y := R;
            end loop;
            if Degree (X) >= 0 then
               K := FF.Inv (F, X (Degree (X))).Value;
               for I in Scratch'Range loop
                  R (I) := FF.Mul (F, X (I), K);
               end loop;
            end if;

         when Derivative    =>
            for I in 1 .. Degree (A) loop
               R (I - 1) := FF.Mul (F, FF.Reduce (F, U64 (I)), A (I));
            end loop;

         when Mul_Mod       =>
            R := Residue (F, Product (F, A, B), M);

         when Pow_Mod       =>
            X := Residue (F, A, M);
            R (0) := 1;
            R := Residue (F, R, M);
            for Bit in reverse 0 .. 63 loop
               R := Residue (F, Product (F, R, R), M);
               if C / 2**Bit mod 2 = 1 then
                  R := Residue (F, Product (F, R, X), M);
               end if;
            end loop;
      end case;
      return R;
   end Calculate;
   procedure Compute
     (F       : Fp;
      Mode    : Operation;
      A, B, M : Vector;
      C       : U64;
      Output  : in out Vector;
      Len     : out Natural;
      Status  : out Error) is
   begin
      Len := 0;
      Status := Check (F, A, "a", Mode = Monic);
      if Status.Kind = Ok
        and then Mode in Add | Sub | Mul | Remainder | Gcd | Mul_Mod
      then
         Status := Check (F, B, "b", Mode = Remainder);
      end if;
      if Status.Kind = Ok and then Mode in Mul_Mod | Pow_Mod then
         Status := Check (F, M, "m", True);
      end if;
      if Status.Kind = Ok then
         Write
           (Calculate (F, Mode, Copy (A), Copy (B), Copy (M), C),
            "out",
            Output,
            Len,
            Status);
      end if;
   end Compute;
   procedure Div_Rem
     (F      : Fp;
      A, B   : Vector;
      Q, R   : in out Vector;
      NQ, NR : out Natural;
      Status : out Error)
   is
      QB, RB : Scratch;
   begin
      NQ := 0;
      NR := 0;
      Status := Check (F, A, "a");
      if Status.Kind = Ok then
         Status := Check (F, B, "b", True);
      end if;
      if Status.Kind = Ok then
         Divide (F, Copy (A), Copy (B), QB, RB);
         Write (QB, "q", Q, NQ, Status);
         if Status.Kind = Ok then
            Write (RB, "r", R, NR, Status);
         end if;
      end if;
   end Div_Rem;
   function Eval (F : Fp; A : Vector; X : U32) return Element_Result is
      R : Element_Result := (Value => 0, Status => Check (F, A, "a"));
   begin
      if R.Status.Kind = Ok then
         for C of reverse A loop
            R.Value := FF.Add (F, FF.Mul (F, R.Value, X), C);
         end loop;
      end if;
      return R;
   end Eval;
   procedure Add
     (F      : Fp;
      A, B   : Vector;
      Output : in out Vector;
      Len    : out Natural;
      Status : out Error) is
   begin
      Compute (F, Add, A, B, Empty, 0, Output, Len, Status);
   end Add;
   procedure Sub
     (F      : Fp;
      A, B   : Vector;
      Output : in out Vector;
      Len    : out Natural;
      Status : out Error) is
   begin
      Compute (F, Sub, A, B, Empty, 0, Output, Len, Status);
   end Sub;
   procedure Scale
     (F      : Fp;
      A      : Vector;
      C      : U32;
      Output : in out Vector;
      Len    : out Natural;
      Status : out Error) is
   begin
      Compute (F, Scale, A, Empty, Empty, U64 (C), Output, Len, Status);
   end Scale;
   procedure Mul
     (F      : Fp;
      A, B   : Vector;
      Output : in out Vector;
      Len    : out Natural;
      Status : out Error) is
   begin
      Compute (F, Mul, A, B, Empty, 0, Output, Len, Status);
   end Mul;
   procedure Remainder
     (F      : Fp;
      A, B   : Vector;
      Output : in out Vector;
      Len    : out Natural;
      Status : out Error) is
   begin
      Compute (F, Remainder, A, B, Empty, 0, Output, Len, Status);
   end Remainder;
   procedure Monic
     (F      : Fp;
      A      : Vector;
      Output : in out Vector;
      Len    : out Natural;
      Status : out Error) is
   begin
      Compute (F, Monic, A, Empty, Empty, 0, Output, Len, Status);
   end Monic;
   procedure Gcd
     (F      : Fp;
      A, B   : Vector;
      Output : in out Vector;
      Len    : out Natural;
      Status : out Error) is
   begin
      Compute (F, Gcd, A, B, Empty, 0, Output, Len, Status);
   end Gcd;
   procedure Derivative
     (F      : Fp;
      A      : Vector;
      Output : in out Vector;
      Len    : out Natural;
      Status : out Error) is
   begin
      Compute (F, Derivative, A, Empty, Empty, 0, Output, Len, Status);
   end Derivative;
   procedure Mul_Mod
     (F       : Fp;
      A, B, M : Vector;
      Output  : in out Vector;
      Len     : out Natural;
      Status  : out Error) is
   begin
      Compute (F, Mul_Mod, A, B, M, 0, Output, Len, Status);
   end Mul_Mod;
   procedure Pow_Mod
     (F      : Fp;
      A      : Vector;
      E      : U64;
      M      : Vector;
      Output : in out Vector;
      Len    : out Natural;
      Status : out Error) is
   begin
      Compute (F, Pow_Mod, A, Empty, M, E, Output, Len, Status);
   end Pow_Mod;
end Ricemath_Finite_Fields_Codes.Poly;
