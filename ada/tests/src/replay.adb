with Ada.Text_IO;
package body Replay
  with SPARK_Mode => Off
is
   use Fixture_Reader;

   function Expected (T : Table; Row : Positive) return String is
      Error : constant String := Field (T, Row, "error");
   begin
      if Error /= "-" then
         return Error;
      end if;
      return Field (T, Row, "out");
   end Expected;

   function Same_Value (Expected, Actual : String) return Boolean
   is (Expected = Actual);

   procedure Run
     (T             : Table;
      Function_Name : String;
      Item          : Row_Function;
      Rows          : out Natural;
      Failed        : out Natural) is
   begin
      Rows := 0;
      Failed := 0;
      for R in 1 .. Natural (T.Rows.Length) loop
         if Field (T, R, "function") = Function_Name then
            Rows := Rows + 1;
            if not Same_Value (Expected (T, R), Item (T, R)) then
               Failed := Failed + 1;
               Ada.Text_IO.Put_Line
                 ("DBG " & Field (T, R, "case") & " exp="
                  & Expected (T, R) & " got=" & Item (T, R));
            end if;
         end if;
      end loop;
   end Run;
end Replay;
