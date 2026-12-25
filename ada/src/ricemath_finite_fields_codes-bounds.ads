with Interfaces;

--  Bounds on the size of a code, the volume of a Hamming ball and the
--  Griesmer length. Exact integers only: a value that does not fit its type
--  gives Overflow, and no value is rounded.

package Ricemath_Finite_Fields_Codes.Bounds
  with SPARK_Mode => Off  --  Loops with checked 128-bit arithmetic.
is
   subtype U128 is Interfaces.Unsigned_128;

   --  A count of words or codewords (dimensionless) or an error.
   type Count_Result is record
      Value  : U128 := 0;
      Status : Error;
   end record;

   --  A length in coordinates (dimensionless) or an error.
   type Length_Result is record
      Value  : U64 := 0;
      Status : Error;
   end record;

   --  V = sum of C (N, I) * (Q - 1)**I for I in 0 .. R: the number of words
   --  within Hamming distance R of one word. N = 0 is valid.
   --  Errors: Invalid_Input q (below 2), r (above n); Overflow when a term
   --  or the sum is above 2**128 - 1.
   function Sphere_Volume (Q, N, R : U32) return Count_Result;

   --  Upper bound Q**(N - D + 1) on the number of codewords.
   --  Errors, in this order: Invalid_Input q, n (below 1), d (not in 1 .. n);
   --  Overflow.
   function Singleton_Bound (Q, N, D : U32) return Count_Result;

   --  Upper bound floor (Q**N / V (N, (D - 1) / 2)). Errors as for
   --  Singleton_Bound; Overflow when Q**N is above 2**128 - 1.
   function Hamming_Bound (Q, N, D : U32) return Count_Result;

   --  Lower bound ceil (Q**N / V (N, D - 1)): a code of this size exists.
   --  Errors as for Hamming_Bound.
   function Gilbert_Varshamov_Bound (Q, N, D : U32) return Count_Result;

   --  Binary Plotkin upper bound. Invalid_Input n, d; No_Value when
   --  N > 2 D (D even) or N > 2 D + 1 (D odd).
   function Plotkin_Bound (N, D : U32) return Count_Result;

   --  Least length of a linear [n, k, d] code over GF (Q): the sum of
   --  ceil (D / Q**i) for I in 0 .. K - 1. Invalid_Input q, k, d (below 1);
   --  Overflow when the length is above 2**64 - 1.
   function Griesmer_Length (Q, K : U32; D : U64) return Length_Result;
end Ricemath_Finite_Fields_Codes.Bounds;
