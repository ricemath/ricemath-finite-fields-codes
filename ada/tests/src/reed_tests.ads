with AUnit.Test_Cases;

--  Fixture replay of Reed-Muller, Reed-Solomon and RS decoding, and ports of
--  the Rust tests of these modules.

package Reed_Tests is
   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class);
end Reed_Tests;
