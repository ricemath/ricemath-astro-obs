with Ada.Strings.Unbounded;
with Fixture_Reader;
with Ricemath_Astro_Obs;

generic
   type Real is digits <>;
package Fixture_Replay
  with SPARK_Mode => Off
  --  Replay checks use float arithmetic and test callbacks.
is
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
   --  Check a result against the error, O and X fields of one fixture row.
   --  Bounds and the worst error use the Rust order of operations.

   function Replay
     (Table : Fixture_Reader.Table; Name : String; Evaluate : Evaluator)
      return Report;
   --  Replay the named function. Missing rows and malformed fields fail.
end Fixture_Replay;
