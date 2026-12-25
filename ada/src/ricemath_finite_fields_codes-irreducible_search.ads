with Ricemath_Finite_Fields_Codes.Poly;

--  The first monic irreducible or primitive polynomial of a degree over
--  GF (p). Search order: by the height H = the largest coefficient below the
--  leading one (0, 1, ...), then by the integer N = sum of c_i * p**i, as in
--  the Rust crate: digit vectors in base H + 1, with c_(m-1) first.

package Ricemath_Finite_Fields_Codes.Irreducible_Search
  with SPARK_Mode => Off  --  Search loops; checked by tests.
is
   --  Write the M + 1 coefficients (low degree first, unitless) of the first
   --  monic irreducible polynomial of degree M to Output (first M + 1
   --  entries; the rest of Output are set to 0). Len is M + 1.
   --  Errors: Invalid_Input m (not in 1 .. Max_Degree); Buffer_Too_Small out.
   procedure First_Irreducible
     (F      : Fp;
      M      : Natural;
      Output : in out Poly.Vector;
      Len    : out Natural;
      Status : out Error);

   --  As First_Irreducible, for the first monic primitive polynomial. Also
   --  Overflow when p**M - 1 is above 2**64 - 1 (before the search).
   procedure First_Primitive
     (F      : Fp;
      M      : Natural;
      Output : in out Poly.Vector;
      Len    : out Natural;
      Status : out Error);
end Ricemath_Finite_Fields_Codes.Irreducible_Search;
