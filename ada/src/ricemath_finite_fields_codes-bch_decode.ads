package Ricemath_Finite_Fields_Codes.Bch_Decode
  with SPARK_Mode => On
is
   type Decode_Result is record
      Value  : Binary_Decoded;
      Status : Error;
   end record;
   --  Berlekamp-Massey and Chien search: find a codeword within t bit flips.
   --  Bit i is coordinate i; message = codeword / 2**degree(generator).
   --  Invalid_Input checks m, prim, t, then word, as Bch_Syndromes does.
   --  Decoding_Failure means no codeword is within t flips. No float units.
   function Bch_Decode (M, Prim, T : U32; Word : U64) return Decode_Result;
end Ricemath_Finite_Fields_Codes.Bch_Decode;
