with Ricemath_Finite_Fields_Codes.Field;

package Ricemath_Finite_Fields_Codes.Poly
  with SPARK_Mode => On
is
   type Vector is array (Natural range <>) of U32;
   subtype Element_Result is Field.Element_Result;
   --  Unitless coefficients, low degree first. Degree -1 means zero.
   --  Degree has no input checks or errors and ignores trailing zeros.
   function Degree (A : Vector) return Integer
   with Post => Degree'Result >= -1 and then Degree'Result < A'Length;
   --  All operations check coefficients and degree <= 64 in argument order.
   --  Invalid_Input names the first bad input. Zero divisors are invalid.
   --  Buffer_Too_Small names the output; success clears its unused tail.
   --  A = Q*B + R, degree R < degree B. Checks A, B, Q, then R.
   --  Q is written before checking R's capacity, as in Rust.
   procedure Div_Rem
     (F      : Fp;
      A, B   : Vector;
      Q, R   : in out Vector;
      NQ, NR : out Natural;
      Status : out Error);
   --  Horner sum A_i X**i in GF(p). Invalid_Input names a.
   function Eval (F : Fp; A : Vector; X : U32) return Element_Result;
   --  A + B. Unitless; errors follow the common checks above.
   procedure Add
     (F      : Fp;
      A, B   : Vector;
      Output : in out Vector;
      Len    : out Natural;
      Status : out Error);
   --  A - B. Unitless; errors follow the common checks above.
   procedure Sub
     (F      : Fp;
      A, B   : Vector;
      Output : in out Vector;
      Len    : out Natural;
      Status : out Error);
   --  C*A with C reduced. Unitless; errors follow the common checks above.
   procedure Scale
     (F      : Fp;
      A      : Vector;
      C      : U32;
      Output : in out Vector;
      Len    : out Natural;
      Status : out Error);
   --  sum A_i B_j X**(i+j). Unitless; errors follow the common checks above.
   procedure Mul
     (F      : Fp;
      A, B   : Vector;
      Output : in out Vector;
      Len    : out Natural;
      Status : out Error);
   --  A mod B. Unitless; errors follow the common checks above.
   procedure Remainder
     (F      : Fp;
      A, B   : Vector;
      Output : in out Vector;
      Len    : out Natural;
      Status : out Error);
   --  A/lead(A), requiring nonzero A. Unitless; errors follow the
   --  common checks above.
   procedure Monic
     (F      : Fp;
      A      : Vector;
      Output : in out Vector;
      Len    : out Natural;
      Status : out Error);
   --  monic gcd(A,B), gcd(0,0)=0. Unitless; errors follow the common
   --  checks above.
   procedure Gcd
     (F      : Fp;
      A, B   : Vector;
      Output : in out Vector;
      Len    : out Natural;
      Status : out Error);
   --  sum i*A_i X**(i-1). Unitless; errors follow the common checks above.
   procedure Derivative
     (F      : Fp;
      A      : Vector;
      Output : in out Vector;
      Len    : out Natural;
      Status : out Error);
   --  A*B mod M. Unitless; errors follow the common checks above.
   procedure Mul_Mod
     (F       : Fp;
      A, B, M : Vector;
      Output  : in out Vector;
      Len     : out Natural;
      Status  : out Error);
   --  A**E mod M, including 1 mod M for E=0. Unitless; errors follow
   --  the common checks above.
   procedure Pow_Mod
     (F      : Fp;
      A      : Vector;
      E      : U64;
      M      : Vector;
      Output : in out Vector;
      Len    : out Natural;
      Status : out Error);
private
   type Operation is
     (Add,
      Sub,
      Scale,
      Mul,
      Remainder,
      Monic,
      Gcd,
      Derivative,
      Mul_Mod,
      Pow_Mod);
   --  Compute selects the formula named by Mode; C is a scalar or exponent.
   procedure Compute
     (F       : Fp;
      Mode    : Operation;
      A, B, M : Vector;
      C       : U64;
      Output  : in out Vector;
      Len     : out Natural;
      Status  : out Error);
end Ricemath_Finite_Fields_Codes.Poly;
