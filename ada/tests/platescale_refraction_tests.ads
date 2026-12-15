with AUnit.Test_Suites;

package Platescale_Refraction_Tests is
   function Suite return AUnit.Test_Suites.Access_Test_Suite;
   --  Replay of the fixture rows of src/platescale.rs and src/refraction.rs
   --  in Float and Long_Float, and direct tests of the shell functions.
end Platescale_Refraction_Tests;
