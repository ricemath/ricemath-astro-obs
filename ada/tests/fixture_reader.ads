with Ada.Strings.Unbounded;
with Ada.Containers.Vectors;
--  Numeric parsing uses float arithmetic.
package Fixture_Reader with SPARK_Mode => Off is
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
         when True => Data : Table;
         when False =>
            Line    : Positive := 1;
            Message : Unbounded_String;
      end case;
   end record;
   function Read (Path : String) return Read_Result;
   function Column (T : Table; Name : String) return Natural;
   type Parsed is record
      Ok    : Boolean;
      Value : Long_Float;
   end record;
   function Number (Field : String) return Parsed;
   function Same_Bits (A, B : Long_Float) return Boolean;
   function Within (Y, O, Scale, Eps, K : Long_Float) return Boolean;
end Fixture_Reader;
