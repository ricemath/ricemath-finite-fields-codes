with Fixture_Reader;

--  Test code. Row functions for the replay test, at library level so that
--  an access value can point to them.

package Replay_Fns
  with SPARK_Mode => Off  --  Test code.
is
   --  The expected text of the row.
   function Echo_Out (T : Fixture_Reader.Table; Row : Positive) return String;

   --  The expected text of the row, changed.
   function Wrong (T : Fixture_Reader.Table; Row : Positive) return String;
end Replay_Fns;
