with Interfaces;
with Ricemath_Finite_Fields_Codes.Poly;
with Ricemath_Finite_Fields_Codes.Field;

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
   subtype Order_Result is Field.Order_Result;
   type Count_Result is record
      Value  : Interfaces.Unsigned_128 := 0;
      Status : Error;
   end record;
   --  Least exponent with x**exponent = 1 modulo A. A must be irreducible
   --  with nonzero constant coefficient. Invalid_Input names f otherwise.
   --  Overflow when p**degree(A) - 1 exceeds U64'Last.
   function Order_Of_X (F : Fp; A : Poly.Vector) return Order_Result;
   --  False for reducible A or zero constant; common polynomial checks and
   --  the same group-size overflow as Order_Of_X apply.
   function Is_Primitive (F : Fp; A : Poly.Vector) return Boolean_Result;
   --  Gauss's count of monic irreducibles, including x in degree one.
   --  M must be in 1 .. Max_Degree. Overflow on 128-bit powers or sums.
   function Count_Irreducible (F : Fp; M : Natural) return Count_Result;
   --  phi(p**M - 1) / M. M must be in 1 .. Max_Degree; Overflow when
   --  the group size exceeds U64'Last. Value fits U64 on success.
   function Count_Primitive (F : Fp; M : Natural) return Count_Result;
end Ricemath_Finite_Fields_Codes.Irreducible;
