with AUnit.Test_Suites;

package Chapman_Extinction_Tests is
   function Suite return AUnit.Test_Suites.Access_Test_Suite;
   --  Replay of the fixture rows of src/chapman.rs and src/extinction.rs in
   --  Float and Long_Float, and ports of the Rust tests of these modules.
end Chapman_Extinction_Tests;
