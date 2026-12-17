with Interfaces;

package Ricemath_Finite_Fields_Codes.Reed_Muller
  with SPARK_Mode => Off  --  Bit loops and out parameters are not proved here.
is
   type U64_Vector is array (Natural range <>) of U64;
   type Soft_Vector is array (Natural range <>) of Interfaces.Integer_32;

   type Dimension_Result is record
      Value  : U32 := 0;
      Status : Error;
   end record;
   type Word_Result is record
      Value  : U64 := 0;
      Status : Error;
   end record;
   type Decode_Result is record
      Value  : Binary_Decoded;
      Status : Error;
   end record;

   --  Binary RM (r, m), 0 <= r <= m <= 6. Words are bits: bit j is the point
   --  with coordinates v_i = bit i of j. All values are unitless integers.
   --  Common errors: Invalid_Input m (not in 1..6), then r (above m).

   --  k = sum of C (m, i) for i <= r, in message bits. Common errors only.
   function Rm_Dimension (R, M : U32) return Dimension_Result;

   --  Writes the k monomial rows (degree, then lexicographic) to Rows, zeros
   --  after them, and Count = k. Common errors, then Buffer_Too_Small rows.
   procedure Rm_Generator
     (R, M   : U32;
      Rows   : in out U64_Vector;
      Count  : out Natural;
      Status : out Error);

   --  XOR of the rows whose message bit is set. Common errors, then
   --  Invalid_Input message when message >= 2**k (no check for k = 64).
   function Rm_Encode (R, M : U32; Message : U64) return Word_Result;

   --  Reed majority decoder. Corrects up to 2**(m-r-1) - 1 bit errors.
   --  Common errors, then Invalid_Input word (>= 2**(2**m); none for m = 6).
   --  Decoding_Failure on a tied vote. Errors = weight of codeword xor word.
   function Rm_Decode (R, M : U32; Word : U64) return Decode_Result;

   --  First-order maximum likelihood by fast Hadamard transform. Ties go to
   --  the smaller codeword. Errors as Rm_Decode with r = 1.
   function Rm1_Decode_Ml (M : U32; Word : U64) return Decode_Result;

   --  Soft version: bit j is 1 when Soft (j) < 0, score = Soft (j). Common
   --  errors for r = 1, then Invalid_Input soft (length 2**m, |x| <= 2**20).
   function Rm1_Decode_Soft (M : U32; Soft : Soft_Vector) return Decode_Result;
end Ricemath_Finite_Fields_Codes.Reed_Muller;
