with Fixture_Reader;

--  Test code. The replay helper, with the rules of tests/common/: run one
--  function over its rows and compare by equality (floats by bits, no
--  tolerance). A row with an error expects column "error", else "out".
package Replay
  with SPARK_Mode => Off  --  Test code: access to subprogram.
is
   type Row_Function is access function
     (T : Fixture_Reader.Table; Row : Positive) return String;

   --  Run Run over each row of Function_Name. Returns the number of rows run
   --  and the number of rows that differ.
   procedure Run
     (T             : Fixture_Reader.Table;
      Function_Name : String;
      Item          : Row_Function;
      Rows          : out Natural;
      Failed        : out Natural);

   --  The text a row expects.
   function Expected (T : Fixture_Reader.Table; Row : Positive) return String;

   --  Equal text, or two numbers with the same bits.
   function Same_Value (Expected, Actual : String) return Boolean;
end Replay;
