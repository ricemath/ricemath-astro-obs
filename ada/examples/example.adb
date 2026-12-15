with Ada.Text_IO;
with Doc_Example;

procedure Example is
   procedure Put (Line : String) is
   begin
      Ada.Text_IO.Put_Line (Line);
   end Put;
begin
   Doc_Example.Run (Put'Access);
end Example;
