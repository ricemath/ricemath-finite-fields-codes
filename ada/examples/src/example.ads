package Example is

   --  Run the example. Each output line goes to Put_Line.
   procedure Run (Put_Line : not null access procedure (Line : String));

end Example;
