--  The example of docs/ada.md. Run calls Write for each output line.

package Doc_Example is
   generic
      with procedure Write (Line : String);

   procedure Run;
end Doc_Example;
