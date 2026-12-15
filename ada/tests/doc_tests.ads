with AUnit.Test_Suites;

--  The tests of docs/ada.md: the example code, the example output and the
--  function sections. The tests run in the folder ada/.
package Doc_Tests is
   function Suite return AUnit.Test_Suites.Access_Test_Suite;
end Doc_Tests;
