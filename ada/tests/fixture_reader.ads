with Ada.Strings.Unbounded;
with Ada.Containers.Vectors;

--  Test code: the reader of the .tsv files of tests/fixtures/.
package Fixture_Reader
  with SPARK_Mode => Off
  --  Numeric parsing and replay comparisons use float arithmetic.
is
   use Ada.Strings.Unbounded;

   package Field_Vectors is new Ada.Containers.Vectors
     (Positive, Unbounded_String);
   package Row_Vectors is new Ada.Containers.Vectors
     (Positive, Field_Vectors.Vector, Field_Vectors."=");

   type Table is record
      Columns : Field_Vectors.Vector;
      Rows    : Row_Vectors.Vector;
   end record;

   type Read_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Data : Table;

         when False =>
            Line    : Positive := 1;
            Message : Unbounded_String;
      end case;
   end record;
   --  An error is a value: Line is the line of the bad row.

   function Read (Path : String) return Read_Result;
   --  Lines that start with '#' are comments. The first other line holds the
   --  column names. Each row has as many fields as there are columns.

   function Column (T : Table; Name : String) return Natural;
   --  The index of a column, or 0.

   type Parsed is record
      Ok    : Boolean;
      Value : Long_Float;
   end record;

   function Number (Field : String) return Parsed;
   --  Reads a number, also NaN, inf and -inf. Ok is False for an empty field
   --  or a field that is not a number.

   function Same_Bits (A, B : Long_Float) return Boolean;
   --  The replay rule: equal bits, or both NaN.

   function Within (Y, O, Scale, Eps, K : Long_Float) return Boolean;
   --  The replay tolerance: |Y - O| <= K * Eps * Scale.
end Fixture_Reader;
