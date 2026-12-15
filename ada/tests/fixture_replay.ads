with Ada.Strings.Unbounded;
with Fixture_Reader;
with Ricemath_Astro_Obs;
generic
   type Real is digits <>;
--  Replay checks use float arithmetic.
package Fixture_Replay with SPARK_Mode => Off is
   type Arguments is array (Positive range <>) of Real;
   type Outcome is record
      Value : Real := 0.0;
      Fault : Ricemath_Astro_Obs.Error;
   end record;
   type Evaluator is access function
     (Option, Field : String; Args : Arguments) return Outcome;
   type Report is record
      Rows, Error_Rows, X_Rows, Failures : Natural := 0;
      Worst : Long_Float := 0.0;
      Message : Ada.Strings.Unbounded.Unbounded_String;
   end record;
   procedure Check
     (Row : Fixture_Reader.Field_Vectors.Vector;
      Table : Fixture_Reader.Table; Got : Outcome; Into : in out Report);
   function Replay
     (Table : Fixture_Reader.Table; Name : String; Evaluate : Evaluator)
      return Report;
end Fixture_Replay;
