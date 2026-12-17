--  Ricemath_Astro_Obs: formulas for astronomical observation.
--  An error is a value, not an exception.

package Ricemath_Astro_Obs
  with
    SPARK_Mode => Off
    --  The error texts use access values to static strings.
is
   Version : constant String := "0.1.1";

   type Text is access constant String;

   type Error_Kind is (None, Invalid_Input, No_Value);
   --  None: no error. The other kinds are the variants of the Rust Error.

   type Error (Kind : Error_Kind := None) is record
      case Kind is
         when None =>
            null;

         when Invalid_Input =>
            Name   : Text;
            Reason : Text;

         when No_Value =>
            No_Value_Reason : Text;
      end case;
   end record;

   function Invalid (Name, Reason : Text) return Error;
   --  The error of the input Name.

   function No_Value_Error (Reason : Text) return Error;
   --  The error of valid inputs without a value.

   function Message (E : Error) return String;
   --  The Rust Display text of E. It is empty for None.

   generic
      type Real is digits <>;
   package Line_Fits is
      type Line_Fit is record
         Slope     : Real;
         Intercept : Real;
      end record;
   end Line_Fits;
end Ricemath_Astro_Obs;
