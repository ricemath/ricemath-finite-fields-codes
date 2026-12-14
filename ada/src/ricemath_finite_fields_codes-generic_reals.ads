--  Float-typed items of the library. Later parts add the functions here.

generic
   type Real is digits <>;
package Ricemath_Finite_Fields_Codes.Generic_Reals with
    SPARK_Mode => Off  --  Float arithmetic: SPARK does not prove it.
is

   --  Max_Degree as a Real. Built from a Long_Float constant, as the Rust
   --  code builds a constant from an f64.
   C64_Max_Degree  : constant Long_Float := Long_Float (Max_Degree);
   Max_Degree_Real : constant Real := Real (C64_Max_Degree);

end Ricemath_Finite_Fields_Codes.Generic_Reals;
