with AUnit.Test_Suites;

package Airmass_Tests is
   function Suite return AUnit.Test_Suites.Access_Test_Suite;
   --  Replay of the airmass fixture rows in Float and Long_Float, and the
   --  ports of the Rust tests of src/airmass.rs.
end Airmass_Tests;
