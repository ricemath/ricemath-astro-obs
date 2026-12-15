with AUnit.Test_Suites;

package Flux_Horizon_Tests is
   function Suite return AUnit.Test_Suites.Access_Test_Suite;
   --  Replay of the fixture rows of src/fluxdensity.rs and src/horizon.rs in
   --  Float and Long_Float, and ports of the Rust tests of these modules.
end Flux_Horizon_Tests;
