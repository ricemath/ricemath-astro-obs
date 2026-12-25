with Ricemath_Astro_Obs.Chapman;
with Ricemath_Astro_Obs.Horizon;
with Ricemath_Astro_Obs.Snr;

package Uncertain_First_Half is
   package Chapman is new Ricemath_Astro_Obs.Chapman (Long_Float);
   package Horizon is new Ricemath_Astro_Obs.Horizon (Long_Float);
   package Snr is new Ricemath_Astro_Obs.Snr (Long_Float);
end Uncertain_First_Half;
