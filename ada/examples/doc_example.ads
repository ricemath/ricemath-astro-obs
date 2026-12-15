--  The example of docs/ada.md. Run writes each output line to Write.

package Doc_Example is
   type Writer is access procedure (Line : String);

   procedure Run (Write : Writer);
end Doc_Example;
