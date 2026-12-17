with Ricemath_Finite_Fields_Codes.Poly;

package Ricemath_Finite_Fields_Codes.Rs_Decode
  with SPARK_Mode => Off  --  Loops with out parameters are not proved here.
is
   type Position_Vector is array (Natural range <>) of Natural;

   No_Erasures : constant Position_Vector (1 .. 0) := [];

   --  Bounded-distance decoder of the Reed-Solomon code of
   --  Ricemath_Finite_Fields_Codes.Reed_Solomon: Berlekamp-Massey, Chien
   --  search, Forney. Symbols and positions are unitless integers.
   --  Output gets the codeword (N symbols, zeros after) and Changed is the
   --  number of symbols that differ from Word. It is exact for at most
   --  t = (N-K)/2 symbol errors.
   --  Errors: Check_Code, then Invalid_Input word (not N symbols below p),
   --  then Buffer_Too_Small out (fewer than N), then Decoding_Failure.
   procedure Rs_Decode
     (F       : Fp;
      N, K    : Natural;
      Alpha   : U32;
      Word    : Poly.Vector;
      Output  : in out Poly.Vector;
      Changed : out Natural;
      Status  : out Error);

   --  As Rs_Decode, with known erased positions (distinct, each below N,
   --  at most N-K of them). Works when 2e + f <= N-K. Invalid_Input
   --  erasures is checked after out. Changed counts every changed symbol.
   procedure Rs_Decode_Erasures
     (F        : Fp;
      N, K     : Natural;
      Alpha    : U32;
      Word     : Poly.Vector;
      Erasures : Position_Vector;
      Output   : in out Poly.Vector;
      Changed  : out Natural;
      Status   : out Error);
end Ricemath_Finite_Fields_Codes.Rs_Decode;
