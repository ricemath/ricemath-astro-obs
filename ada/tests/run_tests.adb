with AUnit.Reporter.Text;
with AUnit.Run;
with Version_Tests;

procedure Run_Tests is
   procedure Run is new AUnit.Run.Test_Runner (Version_Tests.Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   Run (Reporter);
end Run_Tests;
