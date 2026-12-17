with Ricemath_Finite_Fields_Codes.Poly;

package Ricemath_Finite_Fields_Codes.Irreducible
  with SPARK_Mode => On
is
   use type U32;
   type Boolean_Result is record
      Value  : Boolean := False;
      Status : Error;
   end record;
   --  Rabin: h_k = x**(p**k) mod f; h_n = x and
   --  gcd(h_(n/q) - x, f) = 1 for every prime q dividing n.
   --  Unitless coefficients, low degree first. Scaling and zero tails are OK.
   --  Invalid_Input names f: coefficients >= p, degree > 64, zero,
   --  then degree < 1, in that order. Construct F with Field.New_Fp.
   function Is_Irreducible (F : Fp; A : Poly.Vector) return Boolean_Result
   with Pre => F.P >= 2;
end Ricemath_Finite_Fields_Codes.Irreducible;
