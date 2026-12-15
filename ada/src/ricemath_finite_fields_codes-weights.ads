with Ricemath_Finite_Fields_Codes.Poly;

package Ricemath_Finite_Fields_Codes.Weights
  with SPARK_Mode => Off  --  128-bit checked arithmetic and loops with out parameters.
is
   --  Signed 128-bit integer, as i128 in Rust.
   subtype Int128 is Long_Long_Long_Integer;

   type Count_Vector is array (Natural range <>) of U64;

   type Int128_Result is record
      Value  : Int128 := 0;
      Status : Error;
   end record;

   --  out (w), w = 0..N, is the number of the p**K messages u whose codeword
   --  u G has Hamming weight w (symbols). Generator is the K x N matrix,
   --  row-major, entries below p. Units: message counts. Output beyond N is
   --  cleared. Errors: Invalid_Input n (not in 1..64), k (not in 1..n, or
   --  p**k above 2**24), then generator (wrong length or an entry not below
   --  p); then Buffer_Too_Small out (fewer than N + 1 entries).
   procedure Weight_Distribution
     (F         : Fp;
      N, K      : Natural;
      Generator : Poly.Vector;
      Output    : in out Count_Vector;
      Status    : out Error);

   --  K_j (x) = sum_s (-1)**s (q-1)**(j-s) C (x, s) C (n-x, j-s), s ascending
   --  from max (0, j-(n-x)) to min (j, x). Unitless integer.
   --  Errors: Invalid_Input q (below 2), n (above 64), j (above n), x (above
   --  n), in that order; Overflow when a term or a partial sum leaves the
   --  signed 128-bit range.
   function Krawtchouk (Q, N, J, X : U32) return Int128_Result;

   --  out (j) = q**(-k) sum_i a (i) K_j (i), j = 0..N. Units: word counts.
   --  A holds N + 1 counts with the sum q**k. Output beyond N is cleared.
   --  Errors: Invalid_Input q, n, a (wrong length, sum not q**k, or a result
   --  that is negative or not an integer); Buffer_Too_Small out (fewer than
   --  N + 1 entries); Overflow (128-bit arithmetic, or a count above 2**64-1).
   procedure Macwilliams
     (Q      : U32;
      N      : Natural;
      K      : U32;
      A      : Count_Vector;
      Output : in out Count_Vector;
      Status : out Error);
end Ricemath_Finite_Fields_Codes.Weights;
