with Interfaces;
with Ricemath_Finite_Fields_Codes.Rs_Decode;

package Ricemath_Finite_Fields_Codes.Rs_Gf2m
  with SPARK_Mode => Off  --  Loops with out parameters are not proved here.
is
   --  Reed-Solomon codes over the fields with 2^m elements (m in 2 .. 16),
   --  for example bytes. A word has N symbols, the coefficients of c(x); the
   --  highest power is the last entry. A systematic word has the N-K parity
   --  symbols first, then the K message symbols. g(x) is the product of
   --  (x - alpha^(First_Root + i)) for i below the parity count, and
   --  S_i = c (alpha^(First_Root + i)). Symbols are unitless integers.

   subtype Symbol is Interfaces.Unsigned_16;
   subtype Byte is Interfaces.Unsigned_8;
   type Symbol_Vector is array (Natural range <>) of Symbol;
   type Byte_Vector is array (Natural range <>) of Byte;
   subtype Position_Vector is Rs_Decode.Position_Vector;

   --  The field with 2^m elements; x is a primitive element.
   type Gf2m is record
      M          : Natural range 2 .. 16 := 2;
      Polynomial : U32 := 7;
   end record;

   type Field_Result is record
      Value  : Gf2m;
      Status : Error;
   end record;

   type Symbol_Result is record
      Value  : Symbol := 0;
      Status : Error;
   end record;

   --  M is in 2 .. 16. Polynomial has bit M set, no higher bit and constant
   --  term 1 (16#11D# for M = 8). Invalid_Input for M or Polynomial.
   function New_Gf2m (M : Natural; Polynomial : U32) return Field_Result;

   function Order (F : Gf2m) return Natural;

   --  Invalid_Input for A or B not below 2^m.
   function Add (F : Gf2m; A, B : Symbol) return Symbol_Result;
   function Mul (F : Gf2m; A, B : Symbol) return Symbol_Result;

   --  A^E with 0^0 = 1. Invalid_Input for A not below 2^m.
   function Pow (F : Gf2m; A : Symbol; E : U64) return Symbol_Result;

   --  Invalid_Input for A not below 2^m, No_Inverse for A = 0.
   function Inv (F : Gf2m; A : Symbol) return Symbol_Result;

   --  Exp (i) = alpha^i for i in 0 .. 2^m-2, and Log (a) for nonzero a.
   --  Buffer_Too_Small for Exp (2^m-1 entries) or Log (2^m entries).
   procedure Fill_Tables
     (F : Gf2m; Exp, Log : in out Symbol_Vector; Status : out Error);

   --  Invalid_Input for A or B not below 2^m, or for a short table.
   function Mul_Tables
     (F : Gf2m; Exp, Log : Symbol_Vector; A, B : Symbol)
      return Symbol_Result;

   --  Writes the Parity+1 coefficients of g, lowest first, into Output (the
   --  rest is zero) and sets Length to Parity+1. Parity is in 1 .. 2^m-2.
   procedure Generator
     (F          : Gf2m;
      Parity     : Natural;
      First_Root : Natural;
      Output     : in out Symbol_Vector;
      Length     : out Natural;
      Status     : out Error);

   --  Output gets the N symbols of the systematic word (zeros after).
   --  Invalid_Input for N, K, First_Root or Message, then
   --  Buffer_Too_Small for Output.
   procedure Encode
     (F          : Gf2m;
      N, K       : Natural;
      First_Root : Natural;
      Message    : Symbol_Vector;
      Output     : in out Symbol_Vector;
      Status     : out Error);

   --  As Encode, with byte symbols; M must be 8.
   procedure Encode_Bytes
     (F          : Gf2m;
      N, K       : Natural;
      First_Root : Natural;
      Message    : Byte_Vector;
      Output     : in out Byte_Vector;
      Status     : out Error);

   --  Output gets the N-K syndromes.
   procedure Syndromes
     (F          : Gf2m;
      N, K       : Natural;
      First_Root : Natural;
      Word       : Symbol_Vector;
      Output     : in out Symbol_Vector;
      Status     : out Error);

   procedure Syndromes_Bytes
     (F          : Gf2m;
      N, K       : Natural;
      First_Root : Natural;
      Word       : Byte_Vector;
      Output     : in out Symbol_Vector;
      Status     : out Error);

   --  Corrects v errors and e erasures with 2v + e <= N-K. Output gets the
   --  word (zeros after N) only on success. Changed is the number of
   --  changed symbols. Decoding_Failure when no code word is in reach.
   procedure Decode
     (F          : Gf2m;
      N, K       : Natural;
      First_Root : Natural;
      Word       : Symbol_Vector;
      Erasures   : Position_Vector;
      Output     : in out Symbol_Vector;
      Changed    : out Natural;
      Status     : out Error);

   procedure Decode_Bytes
     (F          : Gf2m;
      N, K       : Natural;
      First_Root : Natural;
      Word       : Byte_Vector;
      Erasures   : Position_Vector;
      Output     : in out Byte_Vector;
      Changed    : out Natural;
      Status     : out Error);

private

   --  Helpers of the body, declared here so that each body has a spec.
   function Check_Symbols
     (F : Gf2m; Name : String; S : Symbol_Vector) return Error;

   function Generator_Of
     (F : Gf2m; Parity, First_Root : Natural) return Symbol_Vector;

   function Encode_Word
     (F          : Gf2m;
      N, K       : Natural;
      First_Root : Natural;
      Message    : Symbol_Vector) return Symbol_Vector;

   function Syndromes_Of
     (F          : Gf2m;
      N          : Natural;
      First_Root : Natural;
      Parity     : Natural;
      Word       : Symbol_Vector) return Symbol_Vector;

   procedure Syndromes_Core
     (F          : Gf2m;
      N, K       : Natural;
      First_Root : Natural;
      Word       : Symbol_Vector;
      Output     : in out Symbol_Vector;
      Status     : out Error);

   function Eval (F : Gf2m; P : Symbol_Vector; X : U32) return Symbol;

   function Check_Erasures
     (N, Parity : Natural; Erasures : Position_Vector) return Error;

   procedure Decode_Core
     (F          : Gf2m;
      N, K       : Natural;
      First_Root : Natural;
      Word       : Symbol_Vector;
      Erasures   : Position_Vector;
      Pos, Val   : out Symbol_Vector;
      Count      : out Natural;
      Status     : out Error);

   procedure Decode_Common
     (F          : Gf2m;
      N, K       : Natural;
      First_Root : Natural;
      Word       : Symbol_Vector;
      Erasures   : Position_Vector;
      Result     : out Symbol_Vector;
      Changed    : out Natural;
      Status     : out Error);
end Ricemath_Finite_Fields_Codes.Rs_Gf2m;
