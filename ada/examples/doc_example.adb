with Ada.Long_Float_Text_IO;
with Ricemath_Astro_Obs;
with Ricemath_Astro_Obs.Airmass;
with Ricemath_Astro_Obs.Extinction;
with Ricemath_Astro_Obs.Snr;

package body Doc_Example is
   package Air is new Ricemath_Astro_Obs.Airmass (Long_Float);
   package Ext is new Ricemath_Astro_Obs.Extinction (Long_Float);
   package Noise is new Ricemath_Astro_Obs.Snr (Long_Float);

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

   procedure Run (Write : Writer) is
      Pi_Half : constant Long_Float := 1.5707963267948966;
      Zenith  : constant Long_Float := 1.0;
      Air_Res : constant Air.Result := Air.Airmass_Plane_Parallel (Zenith);
      Obs_Res : constant Ext.Result :=
        Ext.Observed_Magnitude (12.0, 0.2, Air_Res.Value);
      Snr_Res : constant Noise.Result :=
        Noise.Signal_To_Noise (1000.0, 50.0, 1.0, 5.0, 10.0, 60.0);
      Bad_Res : constant Air.Result := Air.Airmass_Plane_Parallel (Pi_Half);
   begin
      if Air_Res.Ok then
         Write ("airmass at zenith 1.0 rad: " & Image (Air_Res.Value));
      end if;
      if Obs_Res.Ok then
         Write ("observed magnitude: " & Image (Obs_Res.Value));
      end if;
      if Snr_Res.Ok then
         Write ("signal to noise: " & Image (Snr_Res.Value));
      end if;
      if not Bad_Res.Ok then
         Write ("error: " & Ricemath_Astro_Obs.Message (Bad_Res.Failure));
      end if;
   end Run;
end Doc_Example;
