with Ricemath_Finite_Fields_Codes.Poly;

--  The number-theoretic transform in GF (p): exact integer arithmetic only,
--  with 64-bit intermediate products of two 32-bit values, so no value is
--  rounded and no float type is used.
package Ricemath_Finite_Fields_Codes.Ntt
  with SPARK_Mode => Off  --  Loops over caller buffers; checked by tests.
is
   --  Replace Data by A (k) = sum of Data (j) * Root**(j k) mod p. Data holds
   --  n values below p (unitless), with n a power of two that divides p - 1.
   --  Root is a primitive n-th root of unity. Errors: Invalid_Input data (bad
   --  length or a value not below p); Invalid_Input root (not of order n).
   procedure Ntt
     (F      : Fp;
      Data   : in out Poly.Vector;
      Root   : U32;
      Status : out Error);

   --  Undo Ntt in place. Give the same Root. Inputs and errors as for Ntt.
   procedure Intt
     (F      : Fp;
      Data   : in out Poly.Vector;
      Root   : U32;
      Status : out Error);

   --  Output (0 .. Length - 1) is the product of the polynomials A and B, with
   --  Length = A'Length + B'Length - 1. Output and Scratch need room for n
   --  entries, n the power of two at or above Length, and n must divide p - 1.
   --  Errors: Invalid_Input a, b (empty or a value not below p), n;
   --  Buffer_Too_Small output, scratch.
   procedure Convolve_Mod
     (F       : Fp;
      A, B    : Poly.Vector;
      Output  : in out Poly.Vector;
      Scratch : in out Poly.Vector;
      Length  : out Natural;
      Status  : out Error);
end Ricemath_Finite_Fields_Codes.Ntt;
