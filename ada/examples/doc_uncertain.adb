--  The uncertainty example of docs/ada.md: a plain call and a Measured call.
with Ada.Long_Float_Text_IO;
with Ada.Text_IO;
with Doc_Uncertain_Pkg;

procedure Doc_Uncertain is
   package Air renames Doc_Uncertain_Pkg.Air;
   package Unc renames Air.Unc;

   function Image (Value : Long_Float) return String is
      Buffer : String (1 .. 24);
   begin
      Ada.Long_Float_Text_IO.Put (Buffer, Value, Aft => 6, Exp => 0);
      for I in Buffer'Range loop
         if Buffer (I) /= ' ' then
            return Buffer (I .. Buffer'Last);
         end if;
      end loop;
      return Buffer;
   end Image;

   Plain : constant Air.Result := Air.Airmass_Plane_Parallel (1.0);
   P     : constant Unc.Propagated :=
     Air.Airmass_Plane_Parallel (Unc.Make (1.0, 0.01));
begin
   Ada.Text_IO.Put_Line ("plain airmass: " & Image (Plain.Value));
   Ada.Text_IO.Put_Line ("value: " & Image (P.Value));
   Ada.Text_IO.Put_Line ("std dev: " & Image (P.Std_Dev));
   Ada.Text_IO.Put_Line ("gradient: " & Image (P.Gradient (1)));
   Ada.Text_IO.Put_Line ("note: [" & Unc.Note (P) & "]");
end Doc_Uncertain;
