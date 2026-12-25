with AUnit.Test_Cases;

--  Replay of tests/data/rs_gf2m.tsv (exact, no tolerance) and one invalid
--  input for each kind of check.

package Rs_Gf2m_Tests is
   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class);
end Rs_Gf2m_Tests;
