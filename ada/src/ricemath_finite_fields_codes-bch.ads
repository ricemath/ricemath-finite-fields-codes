with Ricemath_Finite_Fields_Codes.Poly;

package Ricemath_Finite_Fields_Codes.Bch
  with SPARK_Mode => On
is
   use type U32;
   type Word_Result is record
      Value  : U64 := 0;
      Status : Error;
   end record;
   type Pair_Result is record
      First, Second : U64 := 0;
      Status        : Error;
   end record;
   --  Unitless binary masks: bit i is the coefficient or coordinate i.
   --  Common errors: Invalid_Input checks m in 2..6, primitive prim of
   --  degree m, then positive t with generator degree < n = 2**m - 1.
   --  Product of distinct minimal polynomials of alpha**1 through alpha**(2t).
   function Bch_Generator (M, Prim, T : U32) return Word_Result;
   --  Message bits k = n - degree(g). Common errors above.
   function Bch_Dimension (M, Prim, T : U32) return Word_Result;
   --  (Message * X**degree(g)) xor its remainder mod g; low bits are parity.
   --  Common errors above, then Invalid_Input message if >= 2**k.
   function Bch_Encode (M, Prim, T : U32; Message : U64) return Word_Result;
   --  Word(alpha**j), j = 1..2t, as m-bit field elements; clear output tail.
   --  Common errors, then Invalid_Input word, then Buffer_Too_Small out.
   procedure Bch_Syndromes
     (M, Prim, T : U32;
      Word       : U64;
      Output     : in out Poly.Vector;
      Status     : out Error);
   --  Sorted binary QR generators, each degree (n-1)/2, from gcds with
   --  quadratic residue masks. Invalid_Input n; No_Value if not two factors.
   function Qr_Generators (N : U32) return Pair_Result;
   --  (Message * X**degree(g)) xor its remainder mod g, in coordinate bits.
   --  Invalid_Input n in 2..63, then g dividing X**n+1, then message < 2**k.
   function Cyclic_Encode (N : U32; G, Message : U64) return Word_Result;
   --  Internal polynomial-basis product modulo Prim, for decoder arithmetic.
   function Gf_Mul (A, B, Prim, M : U32) return U32
   with
     Pre  =>
       M in 2 .. 6
       and then Prim / 2**Natural (M) = 1
       and then A < 2**Natural (M)
       and then B < 2**Natural (M),
     Post => Gf_Mul'Result < 2**Natural (M);
end Ricemath_Finite_Fields_Codes.Bch;
