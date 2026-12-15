package body Ricemath_Finite_Fields_Codes.Field
  with SPARK_Mode => On
is
   use type U64;

   --  N is at most U32'Last. Reduced products fit in U64 exactly.
   function Pow_Mod (A, E, N : U64) return U64
   with Pre => N >= 2 and then N <= U64 (U32'Last), Post => Pow_Mod'Result < N;
   function Strong_Prime (N, D : U64; S : Natural; Base : U64) return Boolean
   with Pre => N >= 2 and then N <= U64 (U32'Last);

   function Pow_Mod (A, E, N : U64) return U64 is
      Base     : U64 := A mod N;
      Exponent : U64 := E;
      Acc      : U64 := 1;
   begin
      while Exponent > 0 loop
         pragma Loop_Invariant (Base < N and then Acc < N);
         pragma Loop_Variant (Decreases => Exponent);
         if Exponent mod 2 = 1 then
            Acc := Acc * Base mod N;
         end if;
         Base := Base * Base mod N;
         Exponent := Exponent / 2;
      end loop;
      return Acc;
   end Pow_Mod;

   function Strong_Prime (N, D : U64; S : Natural; Base : U64) return Boolean
   is
      B : constant U64 := Base mod N;
      X : U64;
   begin
      if B = 0 then
         return True;
      end if;
      X := Pow_Mod (B, D, N);
      if X = 1 or else X = N - 1 then
         return True;
      end if;
      for I in 1 .. S - 1 loop
         X := X * X mod N;
         if X = N - 1 then
            return True;
         end if;
      end loop;
      return False;
   end Strong_Prime;

   function Is_Prime (N : U32) return Boolean is
      Small : constant array (Positive range <>) of U64 :=
        [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53, 59, 61];
      Bases : constant array (Positive range <>) of U64 :=
        [2, 325, 9_375, 28_178, 450_775, 9_780_504, 1_795_265_022];
      Wide  : constant U64 := U64 (N);
      D     : U64;
      S     : Natural := 0;
   begin
      if N < 2 then
         return False;
      end if;
      for Q of Small loop
         if Wide mod Q = 0 then
            return Wide = Q;
         end if;
      end loop;
      if N < 64 * 64 then
         return True;
      end if;
      D := Wide - 1;
      for I in 1 .. 31 loop
         exit when D mod 2 /= 0;
         D := D / 2;
         S := I;
      end loop;
      for B of Bases loop
         if not Strong_Prime (Wide, D, S, B) then
            return False;
         end if;
      end loop;
      return True;
   end Is_Prime;

   function New_Fp (P : U32) return Field_Result is
   begin
      if not Is_Prime (P) then
         return
           (Value => (P => 2), Status => Invalid ("p", "must be a prime"));
      end if;
      return (Value => (P => P), Status => (Kind => Ok));
   end New_Fp;

   function Modulus (F : Fp) return U32
   is (F.P);

   function Reduce (F : Fp; A : U64) return U32
   is (U32 (A mod U64 (F.P)));

   function Add (F : Fp; A, B : U32) return U32
   is (Reduce (F, U64 (A) + U64 (B)));

   function Sub (F : Fp; A, B : U32) return U32 is
      P : constant U64 := U64 (F.P);
   begin
      return Reduce (F, U64 (A) mod P + P - U64 (B) mod P);
   end Sub;

   function Neg (F : Fp; A : U32) return U32
   is (Sub (F, 0, A));

   function Mul (F : Fp; A, B : U32) return U32
   is (Reduce (F, U64 (A) * U64 (B)));

   function Pow (F : Fp; A : U32; E : U64) return U32
   is (U32 (Pow_Mod (U64 (A), E, U64 (F.P))));

   function Inv (F : Fp; A : U32) return Element_Result is
      Reduced : constant U32 := Reduce (F, U64 (A));
   begin
      if Reduced = 0 then
         return (Value => 0, Status => (Kind => No_Inverse));
      end if;
      return
        (Value => Pow (F, Reduced, U64 (F.P) - 2), Status => (Kind => Ok));
   end Inv;

   function Divide (F : Fp; A, B : U32) return Element_Result is
      Inverse : constant Element_Result := Inv (F, B);
   begin
      if Inverse.Status.Kind /= Ok then
         return Inverse;
      end if;
      return (Value => Mul (F, A, Inverse.Value), Status => (Kind => Ok));
   end Divide;

   function Order (F : Fp; A : U32) return Order_Result is
      Reduced : constant U32 := Reduce (F, U64 (A));
      E       : U64 := U64 (F.P) - 1;
      Rest    : U64 := E;
      Q       : U64 := 2;
   begin
      if Reduced = 0 then
         return
           (Value  => 0,
            Status => Invalid ("a", "zero has no multiplicative order"));
      end if;
      --  Factor P - 1 in ascending order and remove each prime power from E
      --  while the field power remains 1. P - 1 fits in U32.
      while Rest > 1 loop
         pragma
           Loop_Invariant
             (Rest >= 1
                and then Rest < U64 (F.P)
                and then Q >= 2
                and then Q <= U64 (U32'Last) + 2
                and then E >= 1);
         pragma Loop_Variant (Decreases => Rest, Increases => Q);
         if Q > Rest / Q then
            Q := Rest;
         end if;
         if Rest mod Q = 0 then
            while Rest mod Q = 0 loop
               pragma Loop_Invariant (Rest >= 1);
               pragma Loop_Variant (Decreases => Rest);
               Rest := Rest / Q;
            end loop;
            while E mod Q = 0 and then Pow (F, Reduced, E / Q) = 1 loop
               pragma Loop_Invariant (E >= 1);
               pragma Loop_Variant (Decreases => E);
               E := E / Q;
            end loop;
         end if;
         if Q = 2 then
            Q := 3;
         else
            Q := Q + 2;
         end if;
      end loop;
      return (Value => E, Status => (Kind => Ok));
   end Order;

   function Primitive_Root (F : Fp) return U32 is
      G : U32 := 1;
   begin
      while G < F.P loop
         pragma Loop_Invariant (G >= 1 and then G <= F.P);
         pragma Loop_Variant (Increases => G);
         if Order (F, G).Value = U64 (F.P) - 1 then
            return G;
         end if;
         G := G + 1;
      end loop;
      return 1;
   end Primitive_Root;
end Ricemath_Finite_Fields_Codes.Field;
