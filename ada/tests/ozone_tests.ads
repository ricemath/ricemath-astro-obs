with AUnit.Test_Suites;

package Ozone_Tests is
   function Suite return AUnit.Test_Suites.Access_Test_Suite;
   --  Replay of tests/data/ozone.tsv and ozone_f32.tsv at the Rust
   --  tolerance, and one invalid input for each function.
end Ozone_Tests;
