package body Ricemath_Finite_Fields_Codes.Irreducible
  with SPARK_Mode => On
is
   use Poly;
   use type U64;
   use type Interfaces.Unsigned_128;
   subtype Wide is Interfaces.Unsigned_128;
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
   function Group_Size (F : Fp; M : Natural) return Order_Result;
   function Group_Size (F : Fp; M : Natural) return Order_Result is
      Power : Wide := 1;
      Limit : constant Wide := Wide (U64'Last) + 1;
   begin
      for I in 1 .. M loop
         if Power > Limit / Wide (F.P) then
            return (0, Overflow_Error ("p^m - 1 exceeds u64"));
         end if;
         Power := Power * Wide (F.P);
      end loop;
      return (U64 (Power - 1), (Kind => Ok));
   end Group_Size;

   type Factor_List is array (1 .. 16) of U64;
   procedure Factors (N : U64; List : out Factor_List; Count : out Natural);
   procedure Factors (N : U64; List : out Factor_List; Count : out Natural) is
      Rest : U64 := N;
      D    : U64 := 2;
   begin
      List := [others => 0];
      Count := 0;
      while D <= Rest / D loop
         if Rest mod D = 0 then
            Count := Count + 1;
            List (Count) := D;
            while Rest mod D = 0 loop
               Rest := Rest / D;
            end loop;
         end if;
         D := (if D = 2 then 3 else D + 2);
      end loop;
      if Rest > 1 then
         Count := Count + 1;
         List (Count) := Rest;
      end if;
   end Factors;

   --  A checked monic irreducible with nonzero constant has group order
   --  p**degree - 1. Remove prime factors while the corresponding power is 1.
   function Order_Valid (F : Fp; M : Vector) return Order_Result;
   function Order_Valid (F : Fp; M : Vector) return Order_Result is
      Size       : Order_Result := Group_Size (F, M'Length - 1);
      List       : Factor_List;
      Count, Len : Natural;
      Output     : Scratch;
      Status     : Error;
   begin
      if Size.Status.Kind /= Ok then
         return Size;
      end if;
      Factors (Size.Value, List, Count);
      for I in 1 .. Count loop
         while Size.Value mod List (I) = 0 loop
            Pow_Mod (F, [0, 1], Size.Value / List (I), M, Output, Len, Status);
            if Status.Kind /= Ok then
               return (0, Status);
            end if;
            exit when Len /= 1 or else Output (0) /= 1;
            Size.Value := Size.Value / List (I);
         end loop;
      end loop;
      return Size;
   end Order_Valid;

   function Order_Of_X (F : Fp; A : Vector) return Order_Result is
      M      : Scratch;
      Len    : Natural;
      Status : Error;
      R      : Boolean_Result;
   begin
      Checked_F (F, A, M, Len, Status);
      if Status.Kind /= Ok then
         return (0, Status);
      end if;
      R := Rabin (F, M (0 .. Len - 1));
      if R.Status.Kind /= Ok then
         return (0, R.Status);
      elsif M (0) = 0 or else not R.Value then
         return
           (0,
            Invalid
              ("f", "must be irreducible with nonzero constant coefficient"));
      end if;
      return Order_Valid (F, M (0 .. Len - 1));
   end Order_Of_X;

   function Is_Primitive (F : Fp; A : Vector) return Boolean_Result is
      M       : Scratch;
      Len     : Natural;
      Status  : Error;
      R       : Boolean_Result;
      O, Size : Order_Result;
   begin
      Checked_F (F, A, M, Len, Status);
      if Status.Kind /= Ok then
         return (False, Status);
      elsif M (0) = 0 then
         return (False, (Kind => Ok));
      end if;
      R := Rabin (F, M (0 .. Len - 1));
      if R.Status.Kind /= Ok or else not R.Value then
         return R;
      end if;
      O := Order_Valid (F, M (0 .. Len - 1));
      Size := Group_Size (F, Len - 1);
      return (O.Value = Size.Value, O.Status);
   end Is_Primitive;

   function Mobius (N : Positive) return Integer;
   function Mobius (N : Positive) return Integer is
      Rest : Positive := N;
      Sign : Integer := 1;
   begin
      for D in 2 .. N loop
         if Rest mod D = 0 then
            Rest := Rest / D;
            Sign := -Sign;
            if Rest mod D = 0 then
               return 0;
            end if;
         end if;
      end loop;
      return Sign;
   end Mobius;

   function Count_Irreducible (F : Fp; M : Natural) return Count_Result is
      Positive_Sum, Negative_Sum : Wide := 0;
      Term                       : Wide;
      Sign                       : Integer;
      Failure                    : constant Count_Result :=
        (0, Overflow_Error ("polynomial count arithmetic exceeds u128"));
   begin
      if M not in 1 .. Max_Degree then
         return (0, Invalid ("m", "must be in 1..=MAX_DEGREE"));
      end if;
      for D in 1 .. M loop
         if M mod D = 0 then
            Sign := Mobius (D);
            if Sign /= 0 then
               Term := 1;
               for I in 1 .. M / D loop
                  if Term > Wide'Last / Wide (F.P) then
                     return Failure;
                  end if;
                  Term := Term * Wide (F.P);
               end loop;
               if Sign > 0 then
                  if Positive_Sum > Wide'Last - Term then
                     return Failure;
                  end if;
                  Positive_Sum := Positive_Sum + Term;
               else
                  if Negative_Sum > Wide'Last - Term then
                     return Failure;
                  end if;
                  Negative_Sum := Negative_Sum + Term;
               end if;
            end if;
         end if;
      end loop;
      return ((Positive_Sum - Negative_Sum) / Wide (M), (Kind => Ok));
   end Count_Irreducible;

   function Count_Primitive (F : Fp; M : Natural) return Count_Result is
      Size  : Order_Result;
      List  : Factor_List;
      Count : Natural;
      Phi   : U64;
   begin
      if M not in 1 .. Max_Degree then
         return (0, Invalid ("m", "must be in 1..=MAX_DEGREE"));
      end if;
      Size := Group_Size (F, M);
      if Size.Status.Kind /= Ok then
         return (0, Size.Status);
      end if;
      Phi := Size.Value;
      Factors (Phi, List, Count);
      for I in 1 .. Count loop
         Phi := (Phi / List (I)) * (List (I) - 1);
      end loop;
      return (Wide (Phi / U64 (M)), (Kind => Ok));
   end Count_Primitive;
end Ricemath_Finite_Fields_Codes.Irreducible;
