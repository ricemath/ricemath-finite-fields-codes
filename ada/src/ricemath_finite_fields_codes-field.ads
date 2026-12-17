package Ricemath_Finite_Fields_Codes.Field
  with SPARK_Mode => On
is
   use type U32;
   use type U64;

   type Field_Result is record
      Value  : Fp;
      Status : Error;
   end record;

   type Element_Result is record
      Value  : U32 := 0;
      Status : Error;
   end record;

   type Order_Result is record
      Value  : U64 := 0;
      Status : Error;
   end record;

   --  All inputs and outputs are unitless integers. Elements are reduced.
   --  Build F with New_Fp before use. Its modulus must remain unchanged.

   --  True exactly for prime N in the full U32 range. No errors.
   function Is_Prime (N : U32) return Boolean;

   --  Construct GF (P). Invalid_Input names p if P is not prime.
   function New_Fp (P : U32) return Field_Result;

   --  Return the prime P of GF (P). No errors.
   function Modulus (F : Fp) return U32
   is (F.P);

   --  A mod P in [0, P). No errors for a constructed field.
   function Reduce (F : Fp; A : U64) return U32
   is (U32 (A mod U64 (F.P)))
   with Pre => F.P >= 2;

   --  (A + B) mod P. No errors for a constructed field.
   function Add (F : Fp; A, B : U32) return U32
   is (Reduce (F, U64 (A) + U64 (B)))
   with Pre => F.P >= 2;

   --  (A - B) mod P. No errors for a constructed field.
   function Sub (F : Fp; A, B : U32) return U32
   with Pre => F.P >= 2;

   --  -A mod P. No errors for a constructed field.
   function Neg (F : Fp; A : U32) return U32
   is (Sub (F, 0, A))
   with Pre => F.P >= 2;

   --  A * B mod P, with the product formed in U64. No errors.
   function Mul (F : Fp; A, B : U32) return U32
   is (Reduce (F, U64 (A) * U64 (B)))
   with Pre => F.P >= 2;

   --  A**E mod P by binary powers, with 0**0 = 1. No errors.
   function Pow (F : Fp; A : U32; E : U64) return U32
   with Pre => F.P >= 2;

   --  A**(P - 2) mod P. No_Inverse when A mod P = 0.
   function Inv (F : Fp; A : U32) return Element_Result
   with Pre => F.P >= 2;

   --  A * Inv (B) mod P. No_Inverse when B mod P = 0.
   function Divide (F : Fp; A, B : U32) return Element_Result
   with Pre => F.P >= 2;

   --  Least E >= 1 with A**E = 1 mod P. Measured in powers.
   --  Invalid_Input names a when A mod P = 0.
   function Order (F : Fp; A : U32) return Order_Result
   with Pre => F.P >= 2;

   --  Least G with Order (G) = P - 1; 1 for P = 2. No errors.
   function Primitive_Root (F : Fp) return U32
   with Pre => F.P >= 2;
end Ricemath_Finite_Fields_Codes.Field;
