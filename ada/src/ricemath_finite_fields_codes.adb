with Ada.Strings.Fixed;

package body Ricemath_Finite_Fields_Codes
  with SPARK_Mode => On
is

   function To_Text (S : String) return Text is
      Result : Text;
   begin
      Result.Length := S'Length;
      Result.Data (1 .. S'Length) := S;
      return Result;
   end To_Text;

   function Invalid (Name, Reason : String) return Error
   is (Kind   => Invalid_Input,
       Name   => To_Text (Name),
       Reason => To_Text (Reason));

   function Buffer_Too_Small_Error (Name : String; Needed : Count) return Error
   is (Kind        => Buffer_Too_Small,
       Buffer_Name => To_Text (Name),
       Needed      => Needed);

   function No_Value_Error (Reason : String) return Error
   is (Kind => No_Value, Why => To_Text (Reason));

   function Overflow_Error (Reason : String) return Error
   is (Kind => Overflow, Why => To_Text (Reason));

   function Message (E : Error) return String is
   begin
      case E.Kind is
         when Ok               =>
            return "";

         when Invalid_Input    =>
            return "invalid input " & Image (E.Name) & ": " & Image (E.Reason);

         when Buffer_Too_Small =>
            return
              "output "
              & Image (E.Buffer_Name)
              & " is too short: "
              & Ada.Strings.Fixed.Trim (E.Needed'Image, Ada.Strings.Left)
              & " entries needed";

         when No_Inverse       =>
            return "no inverse";

         when No_Value         =>
            return "no value: " & Image (E.Why);

         when Overflow         =>
            return "overflow: " & Image (E.Why);

         when Decoding_Failure =>
            return "no codeword within the correction radius";
      end case;
   end Message;

end Ricemath_Finite_Fields_Codes;
