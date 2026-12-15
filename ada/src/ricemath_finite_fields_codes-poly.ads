with Ricemath_Finite_Fields_Codes.Field;

package Ricemath_Finite_Fields_Codes.Poly
  with SPARK_Mode => On
is
   type Vector is array (Integer range <>) of U32;
   subtype Element_Result is Field.Element_Result;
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
   --  Unitless coefficients, low degree first. Degree -1 means zero.
   --  Degree has no input checks or errors and ignores trailing zeros.
   function Degree (A : Vector) return Integer;
   --  All operations check coefficients and degree <= 64 in argument order.
   --  Invalid_Input names the first bad input. Zero divisors are invalid.
   --  Buffer_Too_Small names the output; success clears its unused tail.
   --  Compute selects the formula named by Mode; C is a scalar or exponent.
   procedure Compute
     (F       : Fp;
      Mode    : Operation;
      A, B, M : Vector;
      C       : U64;
      Output  : in out Vector;
      Len     : out Natural;
      Status  : out Error);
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
   --  Generic wrappers preserve the input order and common errors above.
   generic
      Mode : Operation;
   procedure Binary
     (F      : Fp;
      A, B   : Vector;
      Output : in out Vector;
      Len    : out Natural;
      Status : out Error);
   generic
      Mode : Operation;
   procedure Unary
     (F      : Fp;
      A      : Vector;
      Output : in out Vector;
      Len    : out Natural;
      Status : out Error);
   --  A+B, A-B, A*B, A mod B, and monic gcd(A,B), respectively.
   --  Unitless coefficients; Invalid_Input a/b, Buffer_Too_Small out.
   procedure Add is new Binary (Add);
   procedure Sub is new Binary (Sub);
   procedure Mul is new Binary (Mul);
   procedure Remainder is new Binary (Remainder);
   procedure Gcd is new Binary (Gcd);
   --  A/lead(A), requiring nonzero A; sum i*A_i X**(i-1), respectively.
   --  Unitless coefficients; Invalid_Input a, Buffer_Too_Small out.
   procedure Monic is new Unary (Monic);
   procedure Derivative is new Unary (Derivative);
   --  C*A with C reduced. Unitless; errors follow the common checks above.
   procedure Scale
     (F      : Fp;
      A      : Vector;
      C      : U32;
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
   --   A**E mod M, including 1 mod M for E=0. Unitless; errors follow
   --  the common checks above.
   procedure Pow_Mod
     (F      : Fp;
      A      : Vector;
      E      : U64;
      M      : Vector;
      Output : in out Vector;
      Len    : out Natural;
      Status : out Error);
end Ricemath_Finite_Fields_Codes.Poly;
