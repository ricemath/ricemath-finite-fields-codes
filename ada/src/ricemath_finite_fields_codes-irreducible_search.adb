with Interfaces;
with Ricemath_Finite_Fields_Codes.Irreducible;

package body Ricemath_Finite_Fields_Codes.Irreducible_Search
  with SPARK_Mode => Off
is
   use type U32;
   use type U64;
   use type Interfaces.Unsigned_128;

   Overflow_Text : constant String := "p^m - 1 exceeds u64";

   --  p**M - 1 in a U64, or False when it does not fit.
   procedure Group_Size
     (F : Fp; M : Natural; Size : out U64; Fits : out Boolean);
   procedure Group_Size
     (F : Fp; M : Natural; Size : out U64; Fits : out Boolean)
   is
      Power : Interfaces.Unsigned_128 := 1;
   begin
      Size := 0;
      Fits := True;
      for I in 1 .. M loop
         if Power
           > Interfaces.Unsigned_128'Last / Interfaces.Unsigned_128 (F.P)
         then
            Fits := False;
            return;
         end if;
         Power := Power * Interfaces.Unsigned_128 (F.P);
      end loop;
      if Power - 1 > Interfaces.Unsigned_128 (U64'Last) then
         Fits := False;
         return;
      end if;
      Size := U64 (Power - 1);
   end Group_Size;

   --  The distinct prime factors of N, by trial division.
   type Factor_List is array (1 .. 16) of U64;

   procedure Factor (N : U64; List : out Factor_List; Count : out Natural);
   procedure Factor (N : U64; List : out Factor_List; Count : out Natural) is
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
   end Factor;

   --  True when x has order exactly Size modulo the monic polynomial M.
   function Has_Order
     (F : Fp; Modulus : Poly.Vector; Size : U64) return Boolean;
   function Has_Order
     (F : Fp; Modulus : Poly.Vector; Size : U64) return Boolean
   is
      List   : Factor_List;
      Count  : Natural;
      E      : U64 := Size;
      Result : Poly.Vector (0 .. Max_Degree);
      Len    : Natural;
      Status : Error;
   begin
      Factor (Size, List, Count);
      for I in 1 .. Count loop
         while E mod List (I) = 0 loop
            Poly.Pow_Mod
              (F, [0, 1], E / List (I), Modulus, Result, Len, Status);
            exit when
              Status.Kind /= Ok or else Len /= 1 or else Result (0) /= 1;
            E := E / List (I);
         end loop;
      end loop;
      return E = Size;
   end Has_Order;

   procedure Search
     (F         : Fp;
      M         : Natural;
      Primitive : Boolean;
      Output    : in out Poly.Vector;
      Len       : out Natural;
      Status    : out Error);
   procedure Search
     (F         : Fp;
      M         : Natural;
      Primitive : Boolean;
      Output    : in out Poly.Vector;
      Len       : out Natural;
      Status    : out Error)
   is
      Size : U64 := 0;
      Fits : Boolean;
   begin
      Len := 0;
      Status := (Kind => Ok);
      if M not in 1 .. Max_Degree then
         Status := Invalid ("m", "must be in 1..=MAX_DEGREE");
         return;
      elsif Output'Length < M + 1 then
         Status := Buffer_Too_Small_Error ("out", Count (M + 1));
         return;
      end if;
      if Primitive then
         Group_Size (F, M, Size, Fits);
         if not Fits then
            Status := Overflow_Error (Overflow_Text);
            return;
         end if;
      end if;
      for Height in U32 range 0 .. F.P - 1 loop
         declare
            C : Poly.Vector (0 .. M) := [others => 0];
            I : Natural;
         begin
            C (M) := 1;
            loop
               if (for some J in 0 .. M - 1 => C (J) = Height)
                 and then (not Primitive or else C (0) /= 0)
               then
                  declare
                     R : constant Irreducible.Boolean_Result :=
                       Irreducible.Is_Irreducible (F, C);
                  begin
                     if R.Status.Kind /= Ok then
                        Status := R.Status;
                        return;
                     end if;
                     if R.Value
                       and then (not Primitive or else Has_Order (F, C, Size))
                     then
                        for J in Output'Range loop
                           Output (J) :=
                             (if J - Output'First <= M
                              then C (J - Output'First)
                              else 0);
                        end loop;
                        Len := M + 1;
                        return;
                     end if;
                  end;
               end if;
               I := 0;
               while I < M and then C (I) = Height loop
                  C (I) := 0;
                  I := I + 1;
               end loop;
               exit when I = M;
               C (I) := C (I) + 1;
            end loop;
         end;
      end loop;
      Status := No_Value_Error ("no polynomial passed the search");
   end Search;

   procedure First_Irreducible
     (F      : Fp;
      M      : Natural;
      Output : in out Poly.Vector;
      Len    : out Natural;
      Status : out Error) is
   begin
      Search (F, M, False, Output, Len, Status);
   end First_Irreducible;

   procedure First_Primitive
     (F      : Fp;
      M      : Natural;
      Output : in out Poly.Vector;
      Len    : out Natural;
      Status : out Error) is
   begin
      Search (F, M, True, Output, Len, Status);
   end First_Primitive;
end Ricemath_Finite_Fields_Codes.Irreducible_Search;
