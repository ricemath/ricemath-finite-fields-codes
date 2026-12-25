with AUnit.Test_Cases;

--  Fixture replay of the native transforms (ntt, intt, convolve_mod) and the
--  exact-integer checks for values near 2**32.

package Ntt_Tests is
   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class);
end Ntt_Tests;
