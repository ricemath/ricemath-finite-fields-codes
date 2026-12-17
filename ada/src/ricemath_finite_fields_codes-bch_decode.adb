with Ricemath_Finite_Fields_Codes.Bch;
with Ricemath_Finite_Fields_Codes.Poly;

package body Ricemath_Finite_Fields_Codes.Bch_Decode
  with SPARK_Mode => On
is
   use type U32;
   use type U64;
   use Bch;
   function Inverse (A, N, Prim, M : U32) return U32;
   function Inverse (A, N, Prim, M : U32) return U32 is
      Power : U32 := 1;
   begin
      for I in U32 range 1 .. N - 1 loop
         Power := Gf_Mul (Power, A, Prim, M);
      end loop;
      return Power;
   end Inverse;
   procedure Locator
     (S          : Poly.Vector;
      N, Prim, M : U32;
      Lambda     : out Poly.Vector;
      Length     : out Natural);
   procedure Locator
     (S          : Poly.Vector;
      N, Prim, M : U32;
      Lambda     : out Poly.Vector;
      Length     : out Natural)
   is
      Previous, Old      : Poly.Vector (0 .. 64) := [0 => 1, others => 0];
      Shift              : Natural := 1;
      Last               : U32 := 1;
      Discrepancy, Scale : U32;
   begin
      Lambda := [0 => 1, others => 0];
      Length := 0;
      for I in S'Range loop
         Discrepancy := S (I);
         for J in 1 .. Length loop
            Discrepancy :=
              Discrepancy xor Gf_Mul (Lambda (J), S (I - J), Prim, M);
         end loop;
         if Discrepancy = 0 then
            Shift := Shift + 1;
         else
            Old := Lambda;
            Scale := Gf_Mul (Discrepancy, Inverse (Last, N, Prim, M), Prim, M);
            for J in Shift .. 64 loop
               Lambda (J) :=
                 Lambda (J) xor Gf_Mul (Scale, Previous (J - Shift), Prim, M);
            end loop;
            if 2 * Length <= I then
               Length := I + 1 - Length;
               Previous := Old;
               Last := Discrepancy;
               Shift := 1;
            else
               Shift := Shift + 1;
            end if;
         end if;
      end loop;
   end Locator;
   function Bch_Decode (M, Prim, T : U32; Word : U64) return Decode_Result is
      S                 : Poly.Vector (0 .. 63);
      Lambda            : Poly.Vector (0 .. 64);
      E                 : Error;
      N, Length, Parity : Natural;
      Point             : U32 := 1;
      Step, Value       : U32;
      Codeword          : U64 := Word;
      Errors            : U32 := 0;
      Failure           : constant Decode_Result :=
        (Value => <>, Status => (Kind => Decoding_Failure));
   begin
      Bch_Syndromes (M, Prim, T, Word, S, E);
      if E.Kind /= Ok then
         return (Value => <>, Status => E);
      end if;
      N := 2**Natural (M) - 1;
      if (for some X of S => X /= 0) then
         Locator
           (S (0 .. Natural (2 * T) - 1), U32 (N), Prim, M, Lambda, Length);
         if Length > Natural (T) or else Poly.Degree (Lambda) /= Length then
            return Failure;
         end if;
         Step := Inverse (2, U32 (N), Prim, M);
         for I in 0 .. N - 1 loop
            Value := 0;
            for J in reverse 0 .. Length loop
               Value := Gf_Mul (Value, Point, Prim, M) xor Lambda (J);
            end loop;
            if Value = 0 then
               Codeword := Codeword xor 2**I;
               Errors := Errors + 1;
            end if;
            Point := Gf_Mul (Point, Step, Prim, M);
         end loop;
         if Natural (Errors) /= Length then
            return Failure;
         end if;
         Bch_Syndromes (M, Prim, T, Codeword, S, E);
         if E.Kind /= Ok or else (for some X of S => X /= 0) then
            return Failure;
         end if;
      end if;
      Parity := N - Natural (Bch_Dimension (M, Prim, T).Value);
      return ((Codeword, Codeword / 2**Parity, Errors), (Kind => Ok));
   end Bch_Decode;
end Ricemath_Finite_Fields_Codes.Bch_Decode;
