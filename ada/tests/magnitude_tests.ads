with AUnit.Test_Suites;

package Magnitude_Tests is
   function Suite return AUnit.Test_Suites.Access_Test_Suite;
   --  Given the magnitude fixtures, replay all rows in Float and Long_Float.
end Magnitude_Tests;
