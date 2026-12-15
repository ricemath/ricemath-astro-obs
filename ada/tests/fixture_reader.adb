with Ada.Containers;
with Ada.Text_IO;
with Ada.Unchecked_Conversion;
with Interfaces;

package body Fixture_Reader is
   use type Interfaces.Unsigned_64;
   use type Ada.Containers.Count_Type;

   function To_Bits is new Ada.Unchecked_Conversion
     (Long_Float, Interfaces.Unsigned_64);
   function From_Bits is new Ada.Unchecked_Conversion
     (Interfaces.Unsigned_64, Long_Float);

   Nan : constant Long_Float := From_Bits (16#7FF8_0000_0000_0000#);
   Inf : constant Long_Float := From_Bits (16#7FF0_0000_0000_0000#);

   procedure Split (Line : String; Into : in out Field_Vectors.Vector) is
      Start : Positive := Line'First;
   begin
      for I in Line'Range loop
         if Line (I) = ASCII.HT then
            Into.Append (To_Unbounded_String (Line (Start .. I - 1)));
            Start := I + 1;
         end if;
      end loop;
      Into.Append (To_Unbounded_String (Line (Start .. Line'Last)));
   end Split;

   function Read (Path : String) return Read_Result is
      File    : Ada.Text_IO.File_Type;
      Result  : Read_Result := (Ok => True, Data => <>);
      Number  : Natural := 0;
      Header  : Boolean := True;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Number := Number + 1;
         declare
            Line   : constant String := Ada.Text_IO.Get_Line (File);
            Fields : Field_Vectors.Vector;
         begin
            if Line'Length > 0 and then Line (Line'First) = '#' then
               null;
            elsif Header then
               Split (Line, Result.Data.Columns);
               Header := False;
            else
               Split (Line, Fields);
               if Fields.Length /= Result.Data.Columns.Length then
                  Ada.Text_IO.Close (File);
                  return (Ok => False, Line => Number,
                          Message => To_Unbounded_String
                            ("fixture line" & Number'Image & ": wrong field count"));
               end if;
               Result.Data.Rows.Append (Fields);
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      if Header then
         return (Ok => False, Line => 1,
                 Message => To_Unbounded_String ("no column line"));
      end if;
      return Result;
   exception
      when Ada.Text_IO.Name_Error | Ada.Text_IO.Use_Error =>
         return (Ok => False, Line => 1,
                 Message => To_Unbounded_String ("cannot open " & Path));
   end Read;

   function Column (T : Table; Name : String) return Natural is
   begin
      for I in 1 .. Natural (T.Columns.Length) loop
         if To_String (T.Columns (I)) = Name then
            return I;
         end if;
      end loop;
      return 0;
   end Column;

   function Number (Field : String) return Parsed is
   begin
      if Field = "" or else Field = "-" then
         return (False, 0.0);
      elsif Field = "NaN" or else Field = "nan" then
         return (True, Nan);
      elsif Field = "inf" or else Field = "+inf" then
         return (True, Inf);
      elsif Field = "-inf" then
         return (True, -Inf);
      end if;
      return (True, Long_Float'Value (Field));
   exception
      when Constraint_Error =>
         return (False, 0.0);
   end Number;

   function Same_Bits (A, B : Long_Float) return Boolean
   is ((A /= A and then B /= B) or else To_Bits (A) = To_Bits (B));

   function Within (Y, O, Scale, Eps, K : Long_Float) return Boolean
   is (abs (Y - O) <= K * (Eps * Scale));
end Fixture_Reader;
