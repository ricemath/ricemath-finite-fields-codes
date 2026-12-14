with AUnit.Test_Cases;
with Test_Errors;

package body Ricemath_Suite is

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test
        (AUnit.Test_Cases.Test_Case_Access'(new Test_Errors.Error_Test));
      Result.Add_Test
        (AUnit.Test_Cases.Test_Case_Access'(new Test_Errors.Constants_Test));
      return Result;
   end Suite;

end Ricemath_Suite;
