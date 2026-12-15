with Ricemath_Finite_Fields_Codes.Field;

package body Ricemath_Finite_Fields_Codes.Irreducible
  with SPARK_Mode => On
is
   use type U32;
   use Poly;
   subtype Scratch is Vector (0 .. Max_Degree);
   --  Normalize only after all input checks, as in checked_f in Rust.
   procedure Checked_F
     (F      : Fp;
      A      : Vector;
      M      : out Scratch;
      N      : out Natural;
      Status : out Error);
   procedure Checked_F
     (F : Fp; A : Vector; M : out Scratch; N : out Natural; Status : out Error)
   is
      D : constant Integer := Degree (A);
   begin
      M := [others => 0];
      N := 0;
      if (for some C of A => C >= F.P) then
         Status := Invalid ("f", "each coefficient must be below p");
      elsif D > Max_Degree then
         Status := Invalid ("f", "degree above MAX_DEGREE");
      elsif D < 0 then
         Status := Invalid ("f", "is the zero polynomial");
      elsif D = 0 then
         Status := Invalid ("f", "degree must be at least 1");
      else
         Monic (F, A, M, N, Status);
      end if;
   end Checked_F;
   --  Rabin uses successive Frobenius powers; p**n is never formed.
   function Rabin (F : Fp; M : Vector) return Boolean_Result;
   function Rabin (F : Fp; M : Vector) return Boolean_Result is
      N                           : constant Positive := M'Length - 1;
      X, H, Next_H, Difference, G : Scratch := [others => 0];
      Len                         : Natural;
      E                           : Error;
   begin
      Pow_Mod (F, [0, 1], 1, M, X, Len, E);
      if E.Kind /= Ok then
         return (False, E);
      end if;
      H := X;
      for K in 1 .. N loop
         Pow_Mod (F, H, U64 (F.P), M, Next_H, Len, E);
         if E.Kind /= Ok then
            return (False, E);
         end if;
         H := Next_H;
         if N mod K = 0 and then Field.Is_Prime (U32 (N / K)) then
            Sub (F, H, X, Difference, Len, E);
            if E.Kind /= Ok then
               return (False, E);
            end if;
            Gcd (F, Difference, M, G, Len, E);
            if E.Kind /= Ok or else Len /= 1 or else G (0) /= 1 then
               return (False, E);
            end if;
         end if;
      end loop;
      return (H = X, (Kind => Ok));
   end Rabin;
   function Is_Irreducible (F : Fp; A : Vector) return Boolean_Result is
      M   : Scratch;
      Len : Natural;
      E   : Error;
   begin
      Checked_F (F, A, M, Len, E);
      if E.Kind /= Ok then
         return (False, E);
      end if;
      return Rabin (F, M (0 .. Len - 1));
   end Is_Irreducible;
end Ricemath_Finite_Fields_Codes.Irreducible;
