with Ricemath_Finite_Fields_Codes.Poly;

package Ricemath_Finite_Fields_Codes.Sqfree
  with SPARK_Mode => Off  --  Large record values and loops with out parameters.
is
   type Factor_Vector is array (Natural range <>) of Factor;

   --  A polynomial held in place: Len coefficients (degree + 1), lowest
   --  degree first, zeros after them. Len = 0 is the zero polynomial.
   --  These helpers are shared with the Factor package.
   subtype Coeffs is Poly.Vector (0 .. Max_Degree);

   type Poly_Val is record
      Len : Natural range 0 .. Max_Len := 0;
      C   : Coeffs := [others => 0];
   end record;

   --  Parts of a factorization. At most Max_Degree parts exist.
   type Part_Array is array (1 .. Max_Degree) of Factor;

   type Parts is record
      Count : Natural range 0 .. Max_Degree := 0;
      Item  : Part_Array;
   end record;

   --  Trim trailing zeros of V (at most Max_Len entries) into a value.
   function Make (V : Poly.Vector) return Poly_Val
   with Pre => Poly.Degree (V) <= Max_Degree;

   --  The coefficients of P as a vector of Len entries.
   function Slice (P : Poly_Val) return Poly.Vector
   is (P.C (0 .. P.Len - 1));

   --  Check that V is a nonzero polynomial over F: each coefficient below p,
   --  degree at most Max_Degree. Invalid_Input names f.
   function Check_F (F : Fp; V : Poly.Vector) return Error;

   --  Entry of a factorization: a polynomial and its label.
   function Entry_Of (P : Poly_Val; Label : U32) return Factor;
   function Poly_Of (G : Factor) return Poly_Val;

   --  Operations of Poly on values. Inputs are already checked, so no error
   --  can occur; a failed call would give the zero polynomial.
   function Gcd (F : Fp; A, B : Poly_Val) return Poly_Val;
   function Sub (F : Fp; A, B : Poly_Val) return Poly_Val;
   function Add (F : Fp; A, B : Poly_Val) return Poly_Val;
   function Mul (F : Fp; A, B : Poly_Val) return Poly_Val;
   function Quotient (F : Fp; A, B : Poly_Val) return Poly_Val;
   function Remainder (F : Fp; A, B : Poly_Val) return Poly_Val;
   function Monic (F : Fp; A : Poly_Val) return Poly_Val;
   function Derivative (F : Fp; A : Poly_Val) return Poly_Val;
   function Mul_Mod (F : Fp; A, B, M : Poly_Val) return Poly_Val;
   function Pow_Mod (F : Fp; A : Poly_Val; E : U64; M : Poly_Val)
      return Poly_Val;

   --  Write Source (sorted by label or by coefficients) into Output, which is
   --  cleared first. Buffer_Too_Small out names the count when Output is
   --  shorter than the count.
   procedure Write_Parts
     (Source   : Parts;
      By_Label : Boolean;
      Output   : in out Factor_Vector;
      Count    : out Natural;
      Status   : out Error);

   --  Square-free parts of the monic polynomial P: f = lead * prod g_i**i,
   --  the label i is an exponent. Ascending in i. Unitless.
   function Squarefree_Parts (F : Fp; P : Poly_Val) return Parts;

   --  Distinct-degree parts of the monic square-free polynomial P: the label
   --  d is the degree of each irreducible factor of the part. Ascending in d.
   function Distinct_Parts (F : Fp; P : Poly_Val) return Parts;

   --  f = lead (f) * prod g_i**i with unitless exponents i, g_i square-free,
   --  pairwise coprime, ascending in i. Constant f gives count 0.
   --  Errors: Invalid_Input f (a coefficient not below p, degree above
   --  Max_Degree, zero polynomial), then Buffer_Too_Small out (count).
   --  Output beyond Count is cleared.
   procedure Squarefree_Factorization
     (F      : Fp;
      Poly_F : Poly.Vector;
      Output : in out Factor_Vector;
      Count  : out Natural;
      Status : out Error);

   --  prod h_d for the irreducible factors of degree d, label d, ascending
   --  in d. Unitless degrees. Errors: Invalid_Input f (as above, or a
   --  nonconstant f that is not square-free), then Buffer_Too_Small out.
   procedure Distinct_Degree_Factorization
     (F      : Fp;
      Poly_F : Poly.Vector;
      Output : in out Factor_Vector;
      Count  : out Natural;
      Status : out Error);
end Ricemath_Finite_Fields_Codes.Sqfree;
