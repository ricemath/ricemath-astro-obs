with Ada.Text_IO;
with Doc_Example;

procedure Example is
   procedure Run is new Doc_Example.Run (Ada.Text_IO.Put_Line);
begin
   Run;
end Example;
