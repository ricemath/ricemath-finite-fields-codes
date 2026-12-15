with Ricemath_Finite_Fields_Codes.Poly;
with Ricemath_Finite_Fields_Codes.Sqfree;

package Ricemath_Finite_Fields_Codes.Factor_Poly
  with SPARK_Mode => Off  --  Large record values and loops with out parameters.
is
   --  The Rust module is factor. The Ada name differs because Factor is the
   --  record type of the parent package.

   --  Equal-degree factorization of f over GF (p): the monic irreducible
   --  factors, all of degree D, label 1, in canonical order (compared from
   --  the top coefficient). f = lead * prod. Units: D in degrees.
   --  Errors: Invalid_Input f (as in Squarefree_Factorization), then d
   --  (f constant gives f; D = 0, D >= len f or D not dividing the degree
   --  gives d), then f (not square-free, or a factor of degree not D), then
   --  Buffer_Too_Small out (degree / D). Output beyond Count is cleared.
   procedure Equal_Degree_Factorization
     (F      : Fp;
      Poly_F : Poly.Vector;
      D      : Natural;
      Output : in out Sqfree.Factor_Vector;
      Count  : out Natural;
      Status : out Error);

   --  Full factorization f = lead (f) * prod g**m of the nonzero f: monic
   --  irreducible g with the multiplicity m (unitless) in canonical order.
   --  Errors: Invalid_Input f, then Buffer_Too_Small out (count).
   --  Output beyond Count is cleared.
   procedure Factor
     (F      : Fp;
      Poly_F : Poly.Vector;
      Output : in out Sqfree.Factor_Vector;
      Count  : out Natural;
      Status : out Error);
end Ricemath_Finite_Fields_Codes.Factor_Poly;
