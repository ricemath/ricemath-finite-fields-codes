with Replay;

package body Replay_Fns
  with SPARK_Mode => Off  --  Test code.
is

   function Echo_Out (T : Fixture_Reader.Table; Row : Positive) return String
   is (Replay.Expected (T, Row));

   function Wrong (T : Fixture_Reader.Table; Row : Positive) return String
   is (Replay.Expected (T, Row) & "x");

end Replay_Fns;
