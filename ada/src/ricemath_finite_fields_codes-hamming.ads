--  Binary Hamming syndrome and extended Hamming codes [2**R, 2**R - 1 - R, 4]
--  for R in 2 .. 6, with a word in a U64. Bit I - 1 of a word is the
--  coordinate at position I. Bits and counts are unitless.

package Ricemath_Finite_Fields_Codes.Hamming
  with SPARK_Mode => Off  --  Bit loops; checked by tests.
is
   type Word_Result is record
      Value  : U64 := 0;
      Status : Error;
   end record;

   type Syndrome_Result is record
      Value  : U32 := 0;
      Status : Error;
   end record;

   type Decoded_Result is record
      Codeword : U64 := 0;
      Message  : U64 := 0;
      Errors   : U32 := 0;
      Status   : Error;
   end record;

   --  XOR of the positions of the set bits of Word (a Hamming word has
   --  2**R - 1 bits). Invalid_Input r (not in 2 .. 6), word (out of range).
   function Hamming_Syndrome (R : U32; Word : U64) return Syndrome_Result;

   --  The extended codeword of Message: the Hamming word plus an overall
   --  parity bit at bit 2**R - 1, so the weight is even.
   --  Invalid_Input r (not in 2 .. 6), message (not below 2**K).
   function Extended_Hamming_Encode
     (R : U32; Message : U64) return Word_Result;

   --  Correct one error and detect two. Word has 2**R bits. Errors is the
   --  number of flipped bits. Decoding_Failure when two errors are found.
   --  Invalid_Input r (not in 2 .. 6), word (out of range).
   function Extended_Hamming_Decode
     (R : U32; Word : U64) return Decoded_Result;
end Ricemath_Finite_Fields_Codes.Hamming;
