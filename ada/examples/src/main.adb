with Ada.Text_IO;
with Example;

procedure Main is
   procedure Show (Line : String);
   procedure Show (Line : String) is
   begin
      Ada.Text_IO.Put_Line (Line);
   end Show;
begin
   Example.Run (Show'Access);
end Main;
