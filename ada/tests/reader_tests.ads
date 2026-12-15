with AUnit.Test_Suites;
--  Tests compare floating-point results.
package Reader_Tests with SPARK_Mode => Off is
   function Suite return AUnit.Test_Suites.Access_Test_Suite;
end Reader_Tests;
