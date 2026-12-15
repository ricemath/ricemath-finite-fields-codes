with Ricemath_Finite_Fields_Codes.Poly;

package Ricemath_Finite_Fields_Codes.Reed_Solomon
  with SPARK_Mode => Off  --  Loops with out parameters are not proved here.
is
   --  A polynomial of up to Max_Degree + 1 symbols, lowest degree first.
   subtype Buf is Poly.Vector (0 .. Max_Degree);

   --  Reed-Solomon code over GF (p): length N in 2..64, dimension K in 1..N-1,
   --  Alpha of multiplicative order exactly N. Symbols are unitless integers
   --  below p. g (x) = prod (x - alpha**i) for i = 1..N-K, narrow sense.
   --  Check_Code: Invalid_Input n, k, then alpha (zero mod p, or wrong order).
   function Check_Code (F : Fp; N, K : Natural; Alpha : U32) return Error;

   --  Writes the N-K+1 coefficients of g, lowest first, zeros after them,
   --  and Len = N-K+1. Errors: Check_Code, then Buffer_Too_Small out.
   procedure Rs_Generator
     (F      : Fp;
      N, K   : Natural;
      Alpha  : U32;
      Output : in out Poly.Vector;
      Len    : out Natural;
      Status : out Error);

   --  Systematic: c = m x**(N-K) - (m x**(N-K) mod g); parity first.
   --  Errors: Check_Code, then Invalid_Input message (not K symbols below p),
   --  then Buffer_Too_Small out (fewer than N entries). Zeros after N.
   procedure Rs_Encode
     (F       : Fp;
      N, K    : Natural;
      Alpha   : U32;
      Message : Poly.Vector;
      Output  : in out Poly.Vector;
      Status  : out Error);

   --  S_j = w (alpha**j) for j = 1..N-K, in Output (j - 1), zeros after.
   --  Errors: Check_Code, then Invalid_Input word (not N symbols below p),
   --  then Buffer_Too_Small out (fewer than N-K entries).
   procedure Rs_Syndromes
     (F      : Fp;
      N, K   : Natural;
      Alpha  : U32;
      Word   : Poly.Vector;
      Output : in out Poly.Vector;
      Status : out Error);
end Ricemath_Finite_Fields_Codes.Reed_Solomon;
