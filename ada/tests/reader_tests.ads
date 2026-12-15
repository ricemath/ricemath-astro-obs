with AUnit.Test_Suites;

package Reader_Tests
  with SPARK_Mode => Off
  --  The tests compare floating-point results.
is
   function Suite return AUnit.Test_Suites.Access_Test_Suite;
end Reader_Tests;
