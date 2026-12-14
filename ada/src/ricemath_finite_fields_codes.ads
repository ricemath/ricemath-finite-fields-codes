with Interfaces;

package Ricemath_Finite_Fields_Codes
  with SPARK_Mode => On
is
   --  Crate version. It equals the version of Cargo.toml.
   Version : constant String := "0.1.1";

   --  The largest degree of an input polynomial over GF (p).
   Max_Degree : constant := 64;

   --  The largest length of an input polynomial.
   Max_Len : constant := Max_Degree + 1;

   --  The largest degree of an extension field.
   Max_Ext_Degree : constant := 32;

   subtype U32 is Interfaces.Unsigned_32;
   subtype U64 is Interfaces.Unsigned_64;

   --  Text of an error. A bounded string: no allocation.
   Max_Text : constant := 80;
   subtype Text_Length is Natural range 0 .. Max_Text;

   type Text is record
      Length : Text_Length := 0;
      Data   : String (1 .. Max_Text) := [others => ' '];
   end record;

   function To_Text (S : String) return Text
   with Pre => S'Length <= Max_Text;

   function Image (T : Text) return String
   is (T.Data (1 .. T.Length));

   --  One kind for each variant of the Rust Error, and Ok for no error.
   type Status_Kind is
     (Ok,
      Invalid_Input,
      Buffer_Too_Small,
      No_Inverse,
      No_Value,
      Overflow,
      Decoding_Failure);

   subtype Count is Long_Long_Integer range 0 .. Long_Long_Integer'Last;

   --  An error is a value, not an exception.
   type Error (Kind : Status_Kind := Ok) is record
      case Kind is
         when Ok | No_Inverse | Decoding_Failure =>
            null;

         when Invalid_Input =>
            Name   : Text;
            Reason : Text;

         when Buffer_Too_Small =>
            Buffer_Name : Text;
            Needed      : Count := 0;

         when No_Value | Overflow =>
            Why : Text;
      end case;
   end record;

   --  The Rust Display text of an error. For Ok the text is empty.
   function Message (E : Error) return String
   with Post => (Message'Result'Length > 0) = (E.Kind /= Ok);

   function Invalid (Name, Reason : String) return Error
   with Pre => Name'Length <= Max_Text and then Reason'Length <= Max_Text;

   function Buffer_Too_Small_Error (Name : String; Needed : Count)
     return Error
   with Pre => Name'Length <= Max_Text;

   function No_Value_Error (Reason : String) return Error
   with Pre => Reason'Length <= Max_Text;

   function Overflow_Error (Reason : String) return Error
   with Pre => Reason'Length <= Max_Text;

   --  The prime field GF (p).
   type Fp is record
      P : U32 := 2;
   end record;

   subtype Coeff_Index is Natural range 0 .. Max_Len - 1;
   type Coeff_Array is array (Coeff_Index) of U32;

   --  One entry of a factor list.
   type Factor is record
      Multiplicity : U32 := 0;
      Len          : Natural range 0 .. Max_Len := 0;
      Coeffs       : Coeff_Array := [others => 0];
   end record;

   --  The result of a decoder of a binary code.
   type Binary_Decoded is record
      Codeword : U64 := 0;
      Message  : U64 := 0;
      Errors   : U32 := 0;
   end record;

   type Modulus_Array is array (0 .. Max_Ext_Degree) of U32;

   --  The quotient algebra GF (p)[x] / (modulus).
   type Ext_Field is record
      Field   : Fp;
      M       : Natural range 0 .. Max_Ext_Degree := 0;
      Modulus : Modulus_Array := [others => 0];
   end record;

end Ricemath_Finite_Fields_Codes;
