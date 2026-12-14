with AUnit.Test_Cases;

package Test_Errors is

   type Error_Test is new AUnit.Test_Cases.Test_Case with null record;
   overriding
   procedure Register_Tests (T : in out Error_Test);
   overriding
   function Name (T : Error_Test) return AUnit.Message_String;

   type Constants_Test is new AUnit.Test_Cases.Test_Case with null record;
   overriding
   procedure Register_Tests (T : in out Constants_Test);
   overriding
   function Name (T : Constants_Test) return AUnit.Message_String;

end Test_Errors;
