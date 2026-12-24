--  Numbers with a standard deviation: the Measured type, the result with
--  its gradient, and the shared propagation of the same-name overloads.

generic
   type Real is digits <>;
package Ricemath_Astro_Obs.Uncertainty with SPARK_Mode => Off is
   Bad_Std_Dev : exception;
   --  A deviation is negative, infinite or NaN.

   Bad_Correlation : exception;
   --  The correlation matrix is not a correlation matrix.

   Unavailable_Value : exception;
   --  An output has no single finite slope.

   Plain_Error : exception;
   --  The plain call fails; the message is the text of the plain error.

   type Measured is record
      Value   : Real := 0.0;
      Std_Dev : Real := 0.0;
   end record;

   function Exact (Value : Real) return Measured
   is (Value => Value, Std_Dev => 0.0);

   function Make (Value, Std_Dev : Real) return Measured;
   --  Raises Bad_Std_Dev when Std_Dev is negative, infinite or NaN.

   type Real_Array is array (Positive range <>) of Real;
   type Matrix is array (Positive range <>, Positive range <>) of Real;

   type Note_Kind is (No_Note, Near_Limit);

   type Propagated (Count : Positive) is record
      Value    : Real := 0.0;
      Std_Dev  : Real := 0.0;
      Gradient : Real_Array (1 .. Count) := [others => 0.0];
      Note     : Note_Kind := No_Note;
      Input    : Text := null;
      --  The input that the note names, or null.
   end record;

   function Image (P : Propagated) return String;
   --  "near_limit: <input>", or an empty string without a note.

   function Note (P : Propagated) return String renames Image;

   type Limit is record
      Name : Text;
      Low  : Real;
      High : Real;
   end record;
   type Limit_Array is array (Positive range <>) of Limit;

   function Identity (N : Positive) return Matrix;

   function Propagate
     (Limits      : Limit_Array;
      Plain_Value : Real;
      Gradient    : Real_Array;
      Inputs      : Real_Array;
      Std_Dev     : Real_Array;
      Correlation : Matrix) return Propagated
   with
     Pre =>
       Limits'Length = Gradient'Length
       and then Inputs'Length = Gradient'Length
       and then Std_Dev'Length = Gradient'Length
       and then Correlation'Length (1) = Gradient'Length
       and then Correlation'Length (2) = Gradient'Length
       and then Limits'First = 1
       and then Gradient'First = 1
       and then Inputs'First = 1
       and then Std_Dev'First = 1
       and then Correlation'First (1) = 1
       and then Correlation'First (2) = 1;
   --  The variance is the sum of g(i) g(j) u(i) u(j) r(i, j) over all pairs.
   --  Raises Bad_Std_Dev, Bad_Correlation or Unavailable_Value.
end Ricemath_Astro_Obs.Uncertainty;
