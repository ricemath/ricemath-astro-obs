// Calls each scalar function by its C name.

using RiceMath.AstroObs;

internal static class Dispatch
{
    internal static double[] Scalar(string name, bool single, double[] a)
    {
        switch (name)
        {
            case "airmass_plane_parallel":
                return single ? [AstroObsLib.AirmassPlaneParallel((float)a[0])] : [AstroObsLib.AirmassPlaneParallel(a[0])];
            case "airmass_spherical":
                return single ? [AstroObsLib.AirmassSpherical((float)a[0], (float)a[1])] : [AstroObsLib.AirmassSpherical(a[0], a[1])];
            case "airmass_exponential":
                return single ? [AstroObsLib.AirmassExponential((float)a[0], (float)a[1])] : [AstroObsLib.AirmassExponential(a[0], a[1])];
            case "refraction_from_apparent":
                return single ? [AstroObsLib.RefractionFromApparent((float)a[0], (float)a[1])] : [AstroObsLib.RefractionFromApparent(a[0], a[1])];
            case "refraction_from_true":
                return single ? [AstroObsLib.RefractionFromTrue((float)a[0], (float)a[1])] : [AstroObsLib.RefractionFromTrue(a[0], a[1])];
            case "differential_refraction":
                return single ? [AstroObsLib.DifferentialRefraction((float)a[0], (float)a[1], (float)a[2])] : [AstroObsLib.DifferentialRefraction(a[0], a[1], a[2])];
            case "refraction_tan_series":
                return single ? [AstroObsLib.RefractionTanSeries((float)a[0], (float)a[1], (float)a[2])] : [AstroObsLib.RefractionTanSeries(a[0], a[1], a[2])];
            case "zenith_distance":
                return single ? [AstroObsLib.ZenithDistance((float)a[0], (float)a[1], (float)a[2])] : [AstroObsLib.ZenithDistance(a[0], a[1], a[2])];
            case "parallactic_angle":
                return single ? [AstroObsLib.ParallacticAngle((float)a[0], (float)a[1], (float)a[2])] : [AstroObsLib.ParallacticAngle(a[0], a[1], a[2])];
            case "hour_angle_at_zenith_distance":
                return single ? [AstroObsLib.HourAngleAtZenithDistance((float)a[0], (float)a[1], (float)a[2])] : [AstroObsLib.HourAngleAtZenithDistance(a[0], a[1], a[2])];
            case "observed_magnitude":
                return single ? [AstroObsLib.ObservedMagnitude((float)a[0], (float)a[1], (float)a[2])] : [AstroObsLib.ObservedMagnitude(a[0], a[1], a[2])];
            case "extra_atmospheric_magnitude":
                return single ? [AstroObsLib.ExtraAtmosphericMagnitude((float)a[0], (float)a[1], (float)a[2])] : [AstroObsLib.ExtraAtmosphericMagnitude(a[0], a[1], a[2])];
            case "transmission":
                return single ? [AstroObsLib.Transmission((float)a[0], (float)a[1])] : [AstroObsLib.Transmission(a[0], a[1])];
            case "extinction_from_optical_depth":
                return single ? [AstroObsLib.ExtinctionFromOpticalDepth((float)a[0])] : [AstroObsLib.ExtinctionFromOpticalDepth(a[0])];
            case "optical_depth_from_extinction":
                return single ? [AstroObsLib.OpticalDepthFromExtinction((float)a[0])] : [AstroObsLib.OpticalDepthFromExtinction(a[0])];
            case "magnitude_from_flux_ratio":
                return single ? [AstroObsLib.MagnitudeFromFluxRatio((float)a[0])] : [AstroObsLib.MagnitudeFromFluxRatio(a[0])];
            case "flux_ratio_from_magnitude":
                return single ? [AstroObsLib.FluxRatioFromMagnitude((float)a[0])] : [AstroObsLib.FluxRatioFromMagnitude(a[0])];
            case "magnitude_sum":
                return single ? [AstroObsLib.MagnitudeSum((float)a[0], (float)a[1])] : [AstroObsLib.MagnitudeSum(a[0], a[1])];
            case "distance_modulus":
                return single ? [AstroObsLib.DistanceModulus((float)a[0])] : [AstroObsLib.DistanceModulus(a[0])];
            case "distance_from_modulus":
                return single ? [AstroObsLib.DistanceFromModulus((float)a[0])] : [AstroObsLib.DistanceFromModulus(a[0])];
            case "absolute_magnitude":
                return single ? [AstroObsLib.AbsoluteMagnitude((float)a[0], (float)a[1])] : [AstroObsLib.AbsoluteMagnitude(a[0], a[1])];
            case "magnitude_per_pixel":
                return single ? [AstroObsLib.MagnitudePerPixel((float)a[0], (float)a[1])] : [AstroObsLib.MagnitudePerPixel(a[0], a[1])];
            case "count_rate":
                return single ? [AstroObsLib.CountRate((float)a[0], (float)a[1])] : [AstroObsLib.CountRate(a[0], a[1])];
            case "ab_magnitude":
                return single ? [AstroObsLib.AbMagnitude((float)a[0])] : [AstroObsLib.AbMagnitude(a[0])];
            case "flux_density_from_ab":
                return single ? [AstroObsLib.FluxDensityFromAb((float)a[0])] : [AstroObsLib.FluxDensityFromAb(a[0])];
            case "st_magnitude":
                return single ? [AstroObsLib.StMagnitude((float)a[0])] : [AstroObsLib.StMagnitude(a[0])];
            case "flux_density_from_st":
                return single ? [AstroObsLib.FluxDensityFromSt((float)a[0])] : [AstroObsLib.FluxDensityFromSt(a[0])];
            case "flux_nu_from_lambda":
                return single ? [AstroObsLib.FluxNuFromLambda((float)a[0], (float)a[1])] : [AstroObsLib.FluxNuFromLambda(a[0], a[1])];
            case "flux_lambda_from_nu":
                return single ? [AstroObsLib.FluxLambdaFromNu((float)a[0], (float)a[1])] : [AstroObsLib.FluxLambdaFromNu(a[0], a[1])];
            case "plate_scale":
                return single ? [AstroObsLib.PlateScale((float)a[0])] : [AstroObsLib.PlateScale(a[0])];
            case "angular_size":
                return single ? [AstroObsLib.AngularSize((float)a[0], (float)a[1])] : [AstroObsLib.AngularSize(a[0], a[1])];
            case "size_from_angle":
                return single ? [AstroObsLib.SizeFromAngle((float)a[0], (float)a[1])] : [AstroObsLib.SizeFromAngle(a[0], a[1])];
            case "focal_plane_angle":
                return single ? [AstroObsLib.FocalPlaneAngle((float)a[0], (float)a[1])] : [AstroObsLib.FocalPlaneAngle(a[0], a[1])];
            case "focal_plane_offset":
                return single ? [AstroObsLib.FocalPlaneOffset((float)a[0], (float)a[1])] : [AstroObsLib.FocalPlaneOffset(a[0], a[1])];
            case "diffraction_limit":
                return single ? [AstroObsLib.DiffractionLimit((float)a[0], (float)a[1])] : [AstroObsLib.DiffractionLimit(a[0], a[1])];
            case "dawes_limit":
                return single ? [AstroObsLib.DawesLimit((float)a[0])] : [AstroObsLib.DawesLimit(a[0])];
            case "seeing_fwhm_fried":
                return single ? [AstroObsLib.SeeingFwhmFried((float)a[0], (float)a[1])] : [AstroObsLib.SeeingFwhmFried(a[0], a[1])];
            case "seeing_fwhm_power":
                return single ? [AstroObsLib.SeeingFwhmPower((float)a[0], (float)a[1], (float)a[2])] : [AstroObsLib.SeeingFwhmPower(a[0], a[1], a[2])];
            case "signal_to_noise":
                return single ? [AstroObsLib.SignalToNoise((float)a[0], (float)a[1], (float)a[2], (float)a[3], (float)a[4], (float)a[5])] : [AstroObsLib.SignalToNoise(a[0], a[1], a[2], a[3], a[4], a[5])];
            case "exposure_time":
                return single ? [AstroObsLib.ExposureTime((float)a[0], (float)a[1], (float)a[2], (float)a[3], (float)a[4], (float)a[5])] : [AstroObsLib.ExposureTime(a[0], a[1], a[2], a[3], a[4], a[5])];
            case "limiting_source_rate":
                return single ? [AstroObsLib.LimitingSourceRate((float)a[0], (float)a[1], (float)a[2], (float)a[3], (float)a[4], (float)a[5])] : [AstroObsLib.LimitingSourceRate(a[0], a[1], a[2], a[3], a[4], a[5])];
            case "optical_depth_power_law":
                return single ? [AstroObsLib.OpticalDepthPowerLaw((float)a[0], (float)a[1], (float)a[2], (float)a[3])] : [AstroObsLib.OpticalDepthPowerLaw(a[0], a[1], a[2], a[3])];
            case "angstrom_exponent":
                return single ? [AstroObsLib.AngstromExponent((float)a[0], (float)a[1], (float)a[2], (float)a[3])] : [AstroObsLib.AngstromExponent(a[0], a[1], a[2], a[3])];
            case "rayleigh_optical_depth":
                return single ? [AstroObsLib.RayleighOpticalDepth((float)a[0], (float)a[1], (float)a[2], (float)a[3], (float)a[4])] : [AstroObsLib.RayleighOpticalDepth(a[0], a[1], a[2], a[3], a[4])];
            case "zenith_distance_rate":
                return single ? [AstroObsLib.ZenithDistanceRate((float)a[0], (float)a[1], (float)a[2])] : [AstroObsLib.ZenithDistanceRate(a[0], a[1], a[2])];
            case "parallactic_angle_rate":
                return single ? [AstroObsLib.ParallacticAngleRate((float)a[0], (float)a[1], (float)a[2])] : [AstroObsLib.ParallacticAngleRate(a[0], a[1], a[2])];
            case "surface_brightness":
                return single ? [AstroObsLib.SurfaceBrightness((float)a[0], (float)a[1])] : [AstroObsLib.SurfaceBrightness(a[0], a[1])];
            case "apparent_magnitude":
                return single ? [AstroObsLib.ApparentMagnitude((float)a[0], (float)a[1])] : [AstroObsLib.ApparentMagnitude(a[0], a[1])];
            case "magnitude_error_from_snr":
                return single ? [AstroObsLib.MagnitudeErrorFromSnr((float)a[0])] : [AstroObsLib.MagnitudeErrorFromSnr(a[0])];
            case "refraction_shell_from_apparent":
                return single ? [AstroObsLib.RefractionShellFromApparent((float)a[0], (float)a[1], (float)a[2])] : [AstroObsLib.RefractionShellFromApparent(a[0], a[1], a[2])];
            case "refraction_shell_from_true":
                return single ? [AstroObsLib.RefractionShellFromTrue((float)a[0], (float)a[1], (float)a[2])] : [AstroObsLib.RefractionShellFromTrue(a[0], a[1], a[2])];
            case "signal_to_noise_ccd":
                return single ? [AstroObsLib.SignalToNoiseCcd((float)a[0], (float)a[1], (float)a[2], (float)a[3], (float)a[4], (float)a[5], (float)a[6], (float)a[7])] : [AstroObsLib.SignalToNoiseCcd(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7])];
            case "exposure_time_ccd":
                return single ? [AstroObsLib.ExposureTimeCcd((float)a[0], (float)a[1], (float)a[2], (float)a[3], (float)a[4], (float)a[5], (float)a[6], (float)a[7])] : [AstroObsLib.ExposureTimeCcd(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7])];
            case "limiting_source_rate_ccd":
                return single ? [AstroObsLib.LimitingSourceRateCcd((float)a[0], (float)a[1], (float)a[2], (float)a[3], (float)a[4], (float)a[5], (float)a[6], (float)a[7])] : [AstroObsLib.LimitingSourceRateCcd(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7])];
            case "ozone_column_from_dobson":
                return single ? [AstroObsLib.OzoneColumnFromDobson((float)a[0])] : [AstroObsLib.OzoneColumnFromDobson(a[0])];
            case "ozone_optical_depth":
                return single ? [AstroObsLib.OzoneOpticalDepth((float)a[0], (float)a[1])] : [AstroObsLib.OzoneOpticalDepth(a[0], a[1])];
            case "ozone_extinction_magnitude":
                return single ? [AstroObsLib.OzoneExtinctionMagnitude((float)a[0], (float)a[1])] : [AstroObsLib.OzoneExtinctionMagnitude(a[0], a[1])];
            case "airmass_young_irvine":
                return single ? [AstroObsLib.AirmassYoungIrvine((float)a[0])] : [AstroObsLib.AirmassYoungIrvine(a[0])];
            case "airmass_hardie":
                return single ? [AstroObsLib.AirmassHardie((float)a[0])] : [AstroObsLib.AirmassHardie(a[0])];
            case "airmass_rozenberg":
                return single ? [AstroObsLib.AirmassRozenberg((float)a[0])] : [AstroObsLib.AirmassRozenberg(a[0])];
            case "airmass_kasten_young":
                return single ? [AstroObsLib.AirmassKastenYoung((float)a[0])] : [AstroObsLib.AirmassKastenYoung(a[0])];
            case "airmass_young":
                return single ? [AstroObsLib.AirmassYoung((float)a[0])] : [AstroObsLib.AirmassYoung(a[0])];
            case "airmass_pickering":
                return single ? [AstroObsLib.AirmassPickering((float)a[0])] : [AstroObsLib.AirmassPickering(a[0])];
            default:
                throw new ArgumentException("no scalar function " + name);
        }
    }
}
