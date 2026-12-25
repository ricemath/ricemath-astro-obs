with Ricemath_Astro_Obs.Extinction;
with Ricemath_Astro_Obs.Flux_Density;
with Ricemath_Astro_Obs.Horizon;
with Ricemath_Astro_Obs.Magnitude;
with Ricemath_Astro_Obs.Ozone;
with Ricemath_Astro_Obs.Platescale;
with Ricemath_Astro_Obs.Refraction;
with Ricemath_Astro_Obs.Snr;

package Uncertain_Remaining is
   package Extinction is new Ricemath_Astro_Obs.Extinction (Long_Float);
   package Flux_Density is new Ricemath_Astro_Obs.Flux_Density (Long_Float);
   package Horizon is new Ricemath_Astro_Obs.Horizon (Long_Float);
   package Magnitude is new Ricemath_Astro_Obs.Magnitude (Long_Float);
   package Ozone is new Ricemath_Astro_Obs.Ozone (Long_Float);
   package Platescale is new Ricemath_Astro_Obs.Platescale (Long_Float);
   package Refraction is new Ricemath_Astro_Obs.Refraction (Long_Float);
   package Snr is new Ricemath_Astro_Obs.Snr (Long_Float);
end Uncertain_Remaining;
