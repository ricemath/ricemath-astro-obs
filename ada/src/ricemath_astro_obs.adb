package body Ricemath_Astro_Obs
  with
    SPARK_Mode => Off
    --  Text values are access values.
is
   function Invalid (Name, Reason : Text) return Error is
   begin
      return (Kind => Invalid_Input, Name => Name, Reason => Reason);
   end Invalid;

   function No_Value_Error (Reason : Text) return Error is
   begin
      return (Kind => No_Value, No_Value_Reason => Reason);
   end No_Value_Error;

   function Message (E : Error) return String is
   begin
      case E.Kind is
         when None          =>
            return "";

         when Invalid_Input =>
            return "invalid input " & E.Name.all & ": " & E.Reason.all;

         when No_Value      =>
            return "no value: " & E.No_Value_Reason.all;
      end case;
   end Message;
end Ricemath_Astro_Obs;
