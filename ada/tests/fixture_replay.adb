with Ada.Strings.Fixed;

package body Fixture_Replay is
   use Ada.Strings.Unbounded;
   use Fixture_Reader;
   use Ricemath_Astro_Obs;

   Eps : constant Long_Float := Long_Float (Real'Model_Epsilon);

   procedure Fail (Into : in out Report; Message : String) is
   begin
      Into.Failures := Into.Failures + 1;
      Into.Message := To_Unbounded_String (Message);
   end Fail;

   function Cell
     (Row : Field_Vectors.Vector; Table : Fixture_Reader.Table;
      Name : String) return String
   is
      Index : constant Natural := Column (Table, Name);
   begin
      return To_String (Row.Element (Index));
   end Cell;

   function Numeric
     (Row : Field_Vectors.Vector; Table : Fixture_Reader.Table;
      Name : String) return Long_Float
   is
      P : constant Parsed := Number (Cell (Row, Table, Name));
   begin
      if not P.Ok then
         raise Constraint_Error with "bad numeric field " & Name;
      end if;
      return P.Value;
   end Numeric;

   procedure Check
     (Row : Field_Vectors.Vector; Table : Fixture_Reader.Table;
      Got : Outcome; Into : in out Report)
   is
      Expected : constant String := Cell (Row, Table, "error");
   begin
      Into.Rows := Into.Rows + 1;
      if Expected /= "-" then
         Into.Error_Rows := Into.Error_Rows + 1;
         if Expected'Length > 13
           and then Expected (1 .. 13) = "InvalidInput:"
         then
            if Got.Fault.Kind /= Invalid_Input
              or else Got.Fault.Name = null
              or else Got.Fault.Name.all /= Expected (14 .. Expected'Last)
            then
               Fail (Into, "expected " & Expected);
            end if;
         elsif Expected /= "NoValue" or else Got.Fault.Kind /= No_Value then
            Fail (Into, "expected " & Expected);
         end if;
         return;
      elsif Got.Fault.Kind /= None then
         Fail (Into, "unexpected error");
         return;
      end if;
      declare
         O : constant Long_Float := Numeric (Row, Table, "o");
         Unit : constant Long_Float := Eps * Numeric (Row, Table, "scale");
         Bound : constant Long_Float := Numeric (Row, Table, "k") * Unit;
         Y : constant Long_Float := Long_Float (Got.Value);
         Err : constant Long_Float := abs (Y - O);
         X_Text : constant String := Cell (Row, Table, "x");
      begin
         if Unit > 0.0 then
            Into.Worst := Long_Float'Max (Into.Worst, Err / Unit);
         end if;
         if Err /= Err or else Err > Bound then
            Fail (Into, "route O");
         end if;
         if X_Text /= "-" then
            Into.X_Rows := Into.X_Rows + 1;
            declare
               X : constant Long_Float := Numeric (Row, Table, "x");
               Dx : constant Long_Float := abs (Y - X);
            begin
               if Dx /= Dx or else Dx > Bound + abs (X - O) then
                  Fail (Into, "route X");
               end if;
            end;
         end if;
      end;
   exception
      when Constraint_Error =>
         Fail (Into, "missing column or bad numeric field");
   end Check;

   function Invoke
     (Row : Field_Vectors.Vector; Table : Fixture_Reader.Table;
      Evaluate : Evaluator) return Outcome
   is
      Args : Arguments (1 .. 8);
      Count : Natural := 0;
      Variant : constant String := Cell (Row, Table, "variant");
      Slash : constant Natural := Ada.Strings.Fixed.Index
        (Variant, "/", Going => Ada.Strings.Backward);
   begin
      for I in 1 .. 8 loop
         declare
            Name : constant String := "a" & Character'Val
              (Character'Pos ('0') + I);
            Text : constant String := Cell (Row, Table, Name);
         begin
            if Text /= "-" then
               Count := Count + 1;
               Args (Count) := Real (Numeric (Row, Table, Name));
            end if;
         end;
      end loop;
      if Slash = 0 then
         return Evaluate ("", Variant, Args (1 .. Count));
      end if;
      return Evaluate
        (Variant (Variant'First .. Slash - 1),
         Variant (Slash + 1 .. Variant'Last), Args (1 .. Count));
   end Invoke;

   function Replay
     (Table : Fixture_Reader.Table; Name : String; Evaluate : Evaluator)
      return Report
   is
      Result : Report;
   begin
      for Row of Table.Rows loop
         if Cell (Row, Table, "function") = Name then
            Check (Row, Table, Invoke (Row, Table, Evaluate), Result);
         end if;
      end loop;
      if Result.Rows = 0 then
         Fail (Result, "no rows of " & Name);
      end if;
      return Result;
   exception
      when Constraint_Error =>
         Fail (Result, "missing column or bad argument");
         return Result;
   end Replay;
end Fixture_Replay;
