// DO NOT EDIT: written by tools/gen_swift.py from the C headers.

@testable import RiceMathAstroObs

func callDouble(_ name: String, _ v: [Double], wire: Bool) throws -> [Double]? {
    switch name {
    case "airmass_plane_parallel":
        return [Double(try airmassPlaneParallel(zenith: v[0]))]
    case "airmass_spherical":
        return [Double(try airmassSpherical(zenith: v[0], radiusRatio: v[1]))]
    case "airmass_exponential":
        return [Double(try airmassExponential(zenith: v[0], radiusRatio: v[1]))]
    case "airmass_young_irvine":
        return [Double(try airmassYoungIrvine(zenith: v[0]))]
    case "airmass_hardie":
        return [Double(try airmassHardie(zenith: v[0]))]
    case "airmass_rozenberg":
        return [Double(try airmassRozenberg(zenith: v[0]))]
    case "airmass_kasten_young":
        return [Double(try airmassKastenYoung(zenith: v[0]))]
    case "airmass_young":
        return [Double(try airmassYoung(zenith: v[0]))]
    case "airmass_pickering":
        return [Double(try airmassPickering(zenith: v[0]))]
    case "refraction_from_apparent":
        return [Double(try refractionFromApparent(apparentZenith: v[0], index: v[1]))]
    case "refraction_from_true":
        return [Double(try refractionFromTrue(trueZenith: v[0], index: v[1]))]
    case "differential_refraction":
        return [Double(try differentialRefraction(trueZenith: v[0], index1: v[1], index2: v[2]))]
    case "refraction_tan_series":
        return [Double(try refractionTanSeries(apparentZenith: v[0], a: v[1], b: v[2]))]
    case "zenith_distance":
        return [Double(try zenithDistance(hourAngle: v[0], declination: v[1], latitude: v[2]))]
    case "parallactic_angle":
        return [Double(try parallacticAngle(hourAngle: v[0], declination: v[1], latitude: v[2]))]
    case "hour_angle_at_zenith_distance":
        return [Double(try hourAngleAtZenithDistance(zenith: v[0], declination: v[1], latitude: v[2]))]
    case "observed_magnitude":
        return [Double(try observedMagnitude(magnitude: v[0], coefficient: v[1], airmass: v[2]))]
    case "extra_atmospheric_magnitude":
        return [Double(try extraAtmosphericMagnitude(magnitude: v[0], coefficient: v[1], airmass: v[2]))]
    case "transmission":
        return [Double(try transmission(opticalDepth: v[0], airmass: v[1]))]
    case "extinction_from_optical_depth":
        return [Double(try extinctionFromOpticalDepth(opticalDepth: v[0]))]
    case "optical_depth_from_extinction":
        return [Double(try opticalDepthFromExtinction(coefficient: v[0]))]
    case "magnitude_from_flux_ratio":
        return [Double(try magnitudeFromFluxRatio(ratio: v[0]))]
    case "flux_ratio_from_magnitude":
        return [Double(try fluxRatioFromMagnitude(magnitudeDifference: v[0]))]
    case "magnitude_sum":
        return [Double(try magnitudeSum(magnitude1: v[0], magnitude2: v[1]))]
    case "distance_modulus":
        return [Double(try distanceModulus(distancePc: v[0]))]
    case "distance_from_modulus":
        return [Double(try distanceFromModulus(modulus: v[0]))]
    case "absolute_magnitude":
        return [Double(try absoluteMagnitude(magnitude: v[0], distancePc: v[1]))]
    case "magnitude_per_pixel":
        return [Double(try magnitudePerPixel(surfaceBrightness: v[0], pixelArea: v[1]))]
    case "count_rate":
        return [Double(try countRate(magnitude: v[0], zeroPoint: v[1]))]
    case "ab_magnitude":
        return [Double(try abMagnitude(fluxDensity: v[0]))]
    case "flux_density_from_ab":
        return [Double(try fluxDensityFromAb(magnitude: v[0]))]
    case "st_magnitude":
        return [Double(try stMagnitude(fluxDensity: v[0]))]
    case "flux_density_from_st":
        return [Double(try fluxDensityFromSt(magnitude: v[0]))]
    case "flux_nu_from_lambda":
        return [Double(try fluxNuFromLambda(fluxDensity: v[0], wavelength: v[1]))]
    case "flux_lambda_from_nu":
        return [Double(try fluxLambdaFromNu(fluxDensity: v[0], wavelength: v[1]))]
    case "plate_scale":
        return [Double(try plateScale(focalLength: v[0]))]
    case "angular_size":
        return [Double(try angularSize(size: v[0], focalLength: v[1]))]
    case "size_from_angle":
        return [Double(try sizeFromAngle(angle: v[0], focalLength: v[1]))]
    case "focal_plane_angle":
        return [Double(try focalPlaneAngle(offset: v[0], focalLength: v[1]))]
    case "focal_plane_offset":
        return [Double(try focalPlaneOffset(angle: v[0], focalLength: v[1]))]
    case "diffraction_limit":
        return [Double(try diffractionLimit(wavelength: v[0], aperture: v[1]))]
    case "dawes_limit":
        return [Double(try dawesLimit(aperture: v[0]))]
    case "seeing_fwhm_fried":
        return [Double(try seeingFwhmFried(wavelength: v[0], r0: v[1]))]
    case "seeing_fwhm_power":
        return [Double(try seeingFwhmPower(fwhmRef: v[0], wavelength: v[1], referenceWavelength: v[2]))]
    case "signal_to_noise":
        return [Double(try signalToNoise(sourceRate: v[0], skyRate: v[1], darkRate: v[2], readNoise: v[3], pixels: v[4], exposure: v[5]))]
    case "exposure_time":
        return [Double(try exposureTime(snr: v[0], sourceRate: v[1], skyRate: v[2], darkRate: v[3], readNoise: v[4], pixels: v[5]))]
    case "limiting_source_rate":
        return [Double(try limitingSourceRate(snr: v[0], exposure: v[1], skyRate: v[2], darkRate: v[3], readNoise: v[4], pixels: v[5]))]
    case "langley_fit":
        let (xs, ys, rest) = splitArrays(v, wire: wire, scalars: 0)
        let fit = try langleyFit(airmass: xs.map { Double($0) }, magnitude: ys.map { Double($0) })
        return [Double(fit.slope), Double(fit.intercept)]
    case "optical_depth_power_law":
        return [Double(try opticalDepthPowerLaw(tauRef: v[0], wavelength: v[1], wavelengthRef: v[2], exponent: v[3]))]
    case "angstrom_exponent":
        return [Double(try angstromExponent(tau1: v[0], wavelength1: v[1], tau2: v[2], wavelength2: v[3]))]
    case "rayleigh_optical_depth":
        return [Double(try rayleighOpticalDepth(tauRef: v[0], wavelength: v[1], wavelengthRef: v[2], pressure: v[3], pressureRef: v[4]))]
    case "zenith_distance_rate":
        return [Double(try zenithDistanceRate(hourAngle: v[0], declination: v[1], latitude: v[2]))]
    case "parallactic_angle_rate":
        return [Double(try parallacticAngleRate(hourAngle: v[0], declination: v[1], latitude: v[2]))]
    case "surface_brightness":
        return [Double(try surfaceBrightness(magnitude: v[0], pixelArea: v[1]))]
    case "apparent_magnitude":
        return [Double(try apparentMagnitude(absolute: v[0], distancePc: v[1]))]
    case "magnitude_error_from_snr":
        return [Double(try magnitudeErrorFromSnr(snr: v[0]))]
    case "refraction_shell_from_apparent":
        return [Double(try refractionShellFromApparent(apparentZenith: v[0], index: v[1], radiusRatio: v[2]))]
    case "refraction_shell_from_true":
        return [Double(try refractionShellFromTrue(trueZenith: v[0], index: v[1], radiusRatio: v[2]))]
    case "signal_to_noise_ccd":
        return [Double(try signalToNoiseCcd(sourceRate: v[0], skyRate: v[1], darkRate: v[2], readNoise: v[3], digitizationNoise: v[4], pixels: v[5], skyPixels: v[6], exposure: v[7]))]
    case "exposure_time_ccd":
        return [Double(try exposureTimeCcd(snr: v[0], sourceRate: v[1], skyRate: v[2], darkRate: v[3], readNoise: v[4], digitizationNoise: v[5], pixels: v[6], skyPixels: v[7]))]
    case "limiting_source_rate_ccd":
        return [Double(try limitingSourceRateCcd(snr: v[0], exposure: v[1], skyRate: v[2], darkRate: v[3], readNoise: v[4], digitizationNoise: v[5], pixels: v[6], skyPixels: v[7]))]
    case "ozone_optical_depth_from_table":
        let (xs, ys, rest) = splitArrays(v, wire: wire, scalars: 2)
        return [Double(try ozoneOpticalDepthFromTable(wavelengths: xs.map { Double($0) }, crossSections: ys.map { Double($0) }, wavelength: Double(rest[0]), dobson: Double(rest[1])))]
    case "ozone_cross_section_interpolated":
        let (xs, ys, rest) = splitArrays(v, wire: wire, scalars: 1)
        return [Double(try ozoneCrossSectionInterpolated(wavelengths: xs.map { Double($0) }, crossSections: ys.map { Double($0) }, wavelength: Double(rest[0])))]
    case "ozone_column_from_dobson":
        return [Double(try ozoneColumnFromDobson(dobson: v[0]))]
    case "ozone_optical_depth":
        return [Double(try ozoneOpticalDepth(crossSection: v[0], dobson: v[1]))]
    case "ozone_extinction_magnitude":
        return [Double(try ozoneExtinctionMagnitude(opticalDepth: v[0], airmass: v[1]))]
    case "magnitude_total":
        return [Double(try magnitudeTotal(magnitudes: v.map { Double($0) }))]
    case "dust_extinction_ratio":
        return [Double(try dustExtinctionRatio(curve: Int32(v[0]), wavelengthUm: v[1], rV: v[2]))]
    case "dust_extinction_coefficient":
        return [Double(try dustExtinctionCoefficient(curve: Int32(v[0]), wavelengthUm: v[1], rV: v[2]))]
    case "dust_extinction_magnitude":
        return [Double(try dustExtinctionMagnitude(curve: Int32(v[0]), wavelengthUm: v[1], rV: v[2], colourExcess: v[3]))]
    case "flux_corrected_for_extinction":
        return [Double(try fluxCorrectedForExtinction(flux: v[0], extinctionMagnitude: v[1]))]
    case "colour_excess_from_line_ratio":
        return [Double(try colourExcessFromLineRatio(observedRatio: v[0], intrinsicRatio: v[1], kNumerator: v[2], kDenominator: v[3]))]
    case "stellar_colour_excess":
        return [Double(try stellarColourExcess(nebularColourExcess: v[0], stellarToNebular: v[1]))]
    case "air_refractivity":
        return [Double(try airRefractivity(`set`: Int32(v[0]), vacuumWavelength: v[1]))]
    case "air_wavelength_from_vacuum":
        return [Double(try airWavelengthFromVacuum(`set`: Int32(v[0]), vacuumWavelength: v[1]))]
    case "vacuum_wavelength_from_air":
        return [Double(try vacuumWavelengthFromAir(`set`: Int32(v[0]), airWavelength: v[1]))]
    case "velocity_from_redshift":
        return [Double(try velocityFromRedshift(convention: Int32(v[0]), redshift: v[1]))]
    case "redshift_from_velocity":
        return [Double(try redshiftFromVelocity(convention: Int32(v[0]), velocityKmS: v[1]))]
    case "velocity_from_wavelength":
        return [Double(try velocityFromWavelength(convention: Int32(v[0]), wavelength: v[1], restWavelength: v[2]))]
    case "line_width_km_s":
        return [Double(try lineWidthKmS(width: v[0], wavelength: v[1]))]
    case "line_width_intrinsic":
        return [Double(try lineWidthIntrinsic(observedWidth: v[0], instrumentalWidth: v[1]))]
    case "k_correction_power_law":
        return [Double(try kCorrectionPowerLaw(redshift: v[0], spectralIndex: v[1]))]
    case "log10_nu_l_nu":
        return [Double(try log10NuLNu(fluxDensityJy: v[0], wavelength: v[1], luminosityDistancePc: v[2]))]
    default:
        return nil
    }
}

func callSingle(_ name: String, _ v: [Double], wire: Bool) throws -> [Double]? {
    switch name {
    case "airmass_plane_parallel":
        return [Double(try airmassPlaneParallel(zenith: Float(v[0])))]
    case "airmass_spherical":
        return [Double(try airmassSpherical(zenith: Float(v[0]), radiusRatio: Float(v[1])))]
    case "airmass_exponential":
        return [Double(try airmassExponential(zenith: Float(v[0]), radiusRatio: Float(v[1])))]
    case "airmass_young_irvine":
        return [Double(try airmassYoungIrvine(zenith: Float(v[0])))]
    case "airmass_hardie":
        return [Double(try airmassHardie(zenith: Float(v[0])))]
    case "airmass_rozenberg":
        return [Double(try airmassRozenberg(zenith: Float(v[0])))]
    case "airmass_kasten_young":
        return [Double(try airmassKastenYoung(zenith: Float(v[0])))]
    case "airmass_young":
        return [Double(try airmassYoung(zenith: Float(v[0])))]
    case "airmass_pickering":
        return [Double(try airmassPickering(zenith: Float(v[0])))]
    case "refraction_from_apparent":
        return [Double(try refractionFromApparent(apparentZenith: Float(v[0]), index: Float(v[1])))]
    case "refraction_from_true":
        return [Double(try refractionFromTrue(trueZenith: Float(v[0]), index: Float(v[1])))]
    case "differential_refraction":
        return [Double(try differentialRefraction(trueZenith: Float(v[0]), index1: Float(v[1]), index2: Float(v[2])))]
    case "refraction_tan_series":
        return [Double(try refractionTanSeries(apparentZenith: Float(v[0]), a: Float(v[1]), b: Float(v[2])))]
    case "zenith_distance":
        return [Double(try zenithDistance(hourAngle: Float(v[0]), declination: Float(v[1]), latitude: Float(v[2])))]
    case "parallactic_angle":
        return [Double(try parallacticAngle(hourAngle: Float(v[0]), declination: Float(v[1]), latitude: Float(v[2])))]
    case "hour_angle_at_zenith_distance":
        return [Double(try hourAngleAtZenithDistance(zenith: Float(v[0]), declination: Float(v[1]), latitude: Float(v[2])))]
    case "observed_magnitude":
        return [Double(try observedMagnitude(magnitude: Float(v[0]), coefficient: Float(v[1]), airmass: Float(v[2])))]
    case "extra_atmospheric_magnitude":
        return [Double(try extraAtmosphericMagnitude(magnitude: Float(v[0]), coefficient: Float(v[1]), airmass: Float(v[2])))]
    case "transmission":
        return [Double(try transmission(opticalDepth: Float(v[0]), airmass: Float(v[1])))]
    case "extinction_from_optical_depth":
        return [Double(try extinctionFromOpticalDepth(opticalDepth: Float(v[0])))]
    case "optical_depth_from_extinction":
        return [Double(try opticalDepthFromExtinction(coefficient: Float(v[0])))]
    case "magnitude_from_flux_ratio":
        return [Double(try magnitudeFromFluxRatio(ratio: Float(v[0])))]
    case "flux_ratio_from_magnitude":
        return [Double(try fluxRatioFromMagnitude(magnitudeDifference: Float(v[0])))]
    case "magnitude_sum":
        return [Double(try magnitudeSum(magnitude1: Float(v[0]), magnitude2: Float(v[1])))]
    case "distance_modulus":
        return [Double(try distanceModulus(distancePc: Float(v[0])))]
    case "distance_from_modulus":
        return [Double(try distanceFromModulus(modulus: Float(v[0])))]
    case "absolute_magnitude":
        return [Double(try absoluteMagnitude(magnitude: Float(v[0]), distancePc: Float(v[1])))]
    case "magnitude_per_pixel":
        return [Double(try magnitudePerPixel(surfaceBrightness: Float(v[0]), pixelArea: Float(v[1])))]
    case "count_rate":
        return [Double(try countRate(magnitude: Float(v[0]), zeroPoint: Float(v[1])))]
    case "ab_magnitude":
        return [Double(try abMagnitude(fluxDensity: Float(v[0])))]
    case "flux_density_from_ab":
        return [Double(try fluxDensityFromAb(magnitude: Float(v[0])))]
    case "st_magnitude":
        return [Double(try stMagnitude(fluxDensity: Float(v[0])))]
    case "flux_density_from_st":
        return [Double(try fluxDensityFromSt(magnitude: Float(v[0])))]
    case "flux_nu_from_lambda":
        return [Double(try fluxNuFromLambda(fluxDensity: Float(v[0]), wavelength: Float(v[1])))]
    case "flux_lambda_from_nu":
        return [Double(try fluxLambdaFromNu(fluxDensity: Float(v[0]), wavelength: Float(v[1])))]
    case "plate_scale":
        return [Double(try plateScale(focalLength: Float(v[0])))]
    case "angular_size":
        return [Double(try angularSize(size: Float(v[0]), focalLength: Float(v[1])))]
    case "size_from_angle":
        return [Double(try sizeFromAngle(angle: Float(v[0]), focalLength: Float(v[1])))]
    case "focal_plane_angle":
        return [Double(try focalPlaneAngle(offset: Float(v[0]), focalLength: Float(v[1])))]
    case "focal_plane_offset":
        return [Double(try focalPlaneOffset(angle: Float(v[0]), focalLength: Float(v[1])))]
    case "diffraction_limit":
        return [Double(try diffractionLimit(wavelength: Float(v[0]), aperture: Float(v[1])))]
    case "dawes_limit":
        return [Double(try dawesLimit(aperture: Float(v[0])))]
    case "seeing_fwhm_fried":
        return [Double(try seeingFwhmFried(wavelength: Float(v[0]), r0: Float(v[1])))]
    case "seeing_fwhm_power":
        return [Double(try seeingFwhmPower(fwhmRef: Float(v[0]), wavelength: Float(v[1]), referenceWavelength: Float(v[2])))]
    case "signal_to_noise":
        return [Double(try signalToNoise(sourceRate: Float(v[0]), skyRate: Float(v[1]), darkRate: Float(v[2]), readNoise: Float(v[3]), pixels: Float(v[4]), exposure: Float(v[5])))]
    case "exposure_time":
        return [Double(try exposureTime(snr: Float(v[0]), sourceRate: Float(v[1]), skyRate: Float(v[2]), darkRate: Float(v[3]), readNoise: Float(v[4]), pixels: Float(v[5])))]
    case "limiting_source_rate":
        return [Double(try limitingSourceRate(snr: Float(v[0]), exposure: Float(v[1]), skyRate: Float(v[2]), darkRate: Float(v[3]), readNoise: Float(v[4]), pixels: Float(v[5])))]
    case "langley_fit":
        let (xs, ys, rest) = splitArrays(v, wire: wire, scalars: 0)
        let fit = try langleyFit(airmass: xs.map { Float($0) }, magnitude: ys.map { Float($0) })
        return [Double(fit.slope), Double(fit.intercept)]
    case "optical_depth_power_law":
        return [Double(try opticalDepthPowerLaw(tauRef: Float(v[0]), wavelength: Float(v[1]), wavelengthRef: Float(v[2]), exponent: Float(v[3])))]
    case "angstrom_exponent":
        return [Double(try angstromExponent(tau1: Float(v[0]), wavelength1: Float(v[1]), tau2: Float(v[2]), wavelength2: Float(v[3])))]
    case "rayleigh_optical_depth":
        return [Double(try rayleighOpticalDepth(tauRef: Float(v[0]), wavelength: Float(v[1]), wavelengthRef: Float(v[2]), pressure: Float(v[3]), pressureRef: Float(v[4])))]
    case "zenith_distance_rate":
        return [Double(try zenithDistanceRate(hourAngle: Float(v[0]), declination: Float(v[1]), latitude: Float(v[2])))]
    case "parallactic_angle_rate":
        return [Double(try parallacticAngleRate(hourAngle: Float(v[0]), declination: Float(v[1]), latitude: Float(v[2])))]
    case "surface_brightness":
        return [Double(try surfaceBrightness(magnitude: Float(v[0]), pixelArea: Float(v[1])))]
    case "apparent_magnitude":
        return [Double(try apparentMagnitude(absolute: Float(v[0]), distancePc: Float(v[1])))]
    case "magnitude_error_from_snr":
        return [Double(try magnitudeErrorFromSnr(snr: Float(v[0])))]
    case "refraction_shell_from_apparent":
        return [Double(try refractionShellFromApparent(apparentZenith: Float(v[0]), index: Float(v[1]), radiusRatio: Float(v[2])))]
    case "refraction_shell_from_true":
        return [Double(try refractionShellFromTrue(trueZenith: Float(v[0]), index: Float(v[1]), radiusRatio: Float(v[2])))]
    case "signal_to_noise_ccd":
        return [Double(try signalToNoiseCcd(sourceRate: Float(v[0]), skyRate: Float(v[1]), darkRate: Float(v[2]), readNoise: Float(v[3]), digitizationNoise: Float(v[4]), pixels: Float(v[5]), skyPixels: Float(v[6]), exposure: Float(v[7])))]
    case "exposure_time_ccd":
        return [Double(try exposureTimeCcd(snr: Float(v[0]), sourceRate: Float(v[1]), skyRate: Float(v[2]), darkRate: Float(v[3]), readNoise: Float(v[4]), digitizationNoise: Float(v[5]), pixels: Float(v[6]), skyPixels: Float(v[7])))]
    case "limiting_source_rate_ccd":
        return [Double(try limitingSourceRateCcd(snr: Float(v[0]), exposure: Float(v[1]), skyRate: Float(v[2]), darkRate: Float(v[3]), readNoise: Float(v[4]), digitizationNoise: Float(v[5]), pixels: Float(v[6]), skyPixels: Float(v[7])))]
    case "ozone_optical_depth_from_table":
        let (xs, ys, rest) = splitArrays(v, wire: wire, scalars: 2)
        return [Double(try ozoneOpticalDepthFromTable(wavelengths: xs.map { Float($0) }, crossSections: ys.map { Float($0) }, wavelength: Float(rest[0]), dobson: Float(rest[1])))]
    case "ozone_cross_section_interpolated":
        let (xs, ys, rest) = splitArrays(v, wire: wire, scalars: 1)
        return [Double(try ozoneCrossSectionInterpolated(wavelengths: xs.map { Float($0) }, crossSections: ys.map { Float($0) }, wavelength: Float(rest[0])))]
    case "ozone_column_from_dobson":
        return [Double(try ozoneColumnFromDobson(dobson: Float(v[0])))]
    case "ozone_optical_depth":
        return [Double(try ozoneOpticalDepth(crossSection: Float(v[0]), dobson: Float(v[1])))]
    case "ozone_extinction_magnitude":
        return [Double(try ozoneExtinctionMagnitude(opticalDepth: Float(v[0]), airmass: Float(v[1])))]
    case "magnitude_total":
        return [Double(try magnitudeTotal(magnitudes: v.map { Float($0) }))]
    default:
        return nil
    }
}

func callPropagate(_ name: String, _ v: [Double]) throws -> PropagateResult? {
    let zero = [Double](repeating: 0.0, count: v.count)
    switch name {
    case "airmass_plane_parallel":
        return try airmassPlaneParallelPropagate(values: v, stdDevs: zero)
    case "airmass_spherical":
        return try airmassSphericalPropagate(values: v, stdDevs: zero)
    case "airmass_exponential":
        return try airmassExponentialPropagate(values: v, stdDevs: zero)
    case "observed_magnitude":
        return try observedMagnitudePropagate(values: v, stdDevs: zero)
    case "extra_atmospheric_magnitude":
        return try extraAtmosphericMagnitudePropagate(values: v, stdDevs: zero)
    case "transmission":
        return try transmissionPropagate(values: v, stdDevs: zero)
    case "extinction_from_optical_depth":
        return try extinctionFromOpticalDepthPropagate(values: v, stdDevs: zero)
    case "optical_depth_from_extinction":
        return try opticalDepthFromExtinctionPropagate(values: v, stdDevs: zero)
    case "optical_depth_power_law":
        return try opticalDepthPowerLawPropagate(values: v, stdDevs: zero)
    case "angstrom_exponent":
        return try angstromExponentPropagate(values: v, stdDevs: zero)
    case "rayleigh_optical_depth":
        return try rayleighOpticalDepthPropagate(values: v, stdDevs: zero)
    case "ab_magnitude":
        return try abMagnitudePropagate(values: v, stdDevs: zero)
    case "flux_density_from_ab":
        return try fluxDensityFromAbPropagate(values: v, stdDevs: zero)
    case "st_magnitude":
        return try stMagnitudePropagate(values: v, stdDevs: zero)
    case "flux_density_from_st":
        return try fluxDensityFromStPropagate(values: v, stdDevs: zero)
    case "flux_nu_from_lambda":
        return try fluxNuFromLambdaPropagate(values: v, stdDevs: zero)
    case "flux_lambda_from_nu":
        return try fluxLambdaFromNuPropagate(values: v, stdDevs: zero)
    case "zenith_distance":
        return try zenithDistancePropagate(values: v, stdDevs: zero)
    case "parallactic_angle":
        return try parallacticAnglePropagate(values: v, stdDevs: zero)
    case "hour_angle_at_zenith_distance":
        return try hourAngleAtZenithDistancePropagate(values: v, stdDevs: zero)
    case "zenith_distance_rate":
        return try zenithDistanceRatePropagate(values: v, stdDevs: zero)
    case "parallactic_angle_rate":
        return try parallacticAngleRatePropagate(values: v, stdDevs: zero)
    case "magnitude_from_flux_ratio":
        return try magnitudeFromFluxRatioPropagate(values: v, stdDevs: zero)
    case "flux_ratio_from_magnitude":
        return try fluxRatioFromMagnitudePropagate(values: v, stdDevs: zero)
    case "magnitude_sum":
        return try magnitudeSumPropagate(values: v, stdDevs: zero)
    case "distance_modulus":
        return try distanceModulusPropagate(values: v, stdDevs: zero)
    case "distance_from_modulus":
        return try distanceFromModulusPropagate(values: v, stdDevs: zero)
    case "absolute_magnitude":
        return try absoluteMagnitudePropagate(values: v, stdDevs: zero)
    case "magnitude_per_pixel":
        return try magnitudePerPixelPropagate(values: v, stdDevs: zero)
    case "count_rate":
        return try countRatePropagate(values: v, stdDevs: zero)
    case "surface_brightness":
        return try surfaceBrightnessPropagate(values: v, stdDevs: zero)
    case "apparent_magnitude":
        return try apparentMagnitudePropagate(values: v, stdDevs: zero)
    case "magnitude_error_from_snr":
        return try magnitudeErrorFromSnrPropagate(values: v, stdDevs: zero)
    case "ozone_column_from_dobson":
        return try ozoneColumnFromDobsonPropagate(values: v, stdDevs: zero)
    case "ozone_optical_depth":
        return try ozoneOpticalDepthPropagate(values: v, stdDevs: zero)
    case "ozone_extinction_magnitude":
        return try ozoneExtinctionMagnitudePropagate(values: v, stdDevs: zero)
    case "plate_scale":
        return try plateScalePropagate(values: v, stdDevs: zero)
    case "angular_size":
        return try angularSizePropagate(values: v, stdDevs: zero)
    case "size_from_angle":
        return try sizeFromAnglePropagate(values: v, stdDevs: zero)
    case "focal_plane_angle":
        return try focalPlaneAnglePropagate(values: v, stdDevs: zero)
    case "focal_plane_offset":
        return try focalPlaneOffsetPropagate(values: v, stdDevs: zero)
    case "diffraction_limit":
        return try diffractionLimitPropagate(values: v, stdDevs: zero)
    case "refraction_from_apparent":
        return try refractionFromApparentPropagate(values: v, stdDevs: zero)
    case "refraction_from_true":
        return try refractionFromTruePropagate(values: v, stdDevs: zero)
    case "differential_refraction":
        return try differentialRefractionPropagate(values: v, stdDevs: zero)
    case "refraction_tan_series":
        return try refractionTanSeriesPropagate(values: v, stdDevs: zero)
    case "refraction_shell_from_apparent":
        return try refractionShellFromApparentPropagate(values: v, stdDevs: zero)
    case "refraction_shell_from_true":
        return try refractionShellFromTruePropagate(values: v, stdDevs: zero)
    case "dawes_limit":
        return try dawesLimitPropagate(values: v, stdDevs: zero)
    case "seeing_fwhm_fried":
        return try seeingFwhmFriedPropagate(values: v, stdDevs: zero)
    case "seeing_fwhm_power":
        return try seeingFwhmPowerPropagate(values: v, stdDevs: zero)
    case "signal_to_noise":
        return try signalToNoisePropagate(values: v, stdDevs: zero)
    case "exposure_time":
        return try exposureTimePropagate(values: v, stdDevs: zero)
    case "limiting_source_rate":
        return try limitingSourceRatePropagate(values: v, stdDevs: zero)
    case "signal_to_noise_ccd":
        return try signalToNoiseCcdPropagate(values: v, stdDevs: zero)
    case "exposure_time_ccd":
        return try exposureTimeCcdPropagate(values: v, stdDevs: zero)
    case "limiting_source_rate_ccd":
        return try limitingSourceRateCcdPropagate(values: v, stdDevs: zero)
    default:
        return nil
    }
}

let wrappedFunctionNames: [String] = [
    "ab_magnitude",
    "absolute_magnitude",
    "air_refractivity",
    "air_wavelength_from_vacuum",
    "airmass_exponential",
    "airmass_hardie",
    "airmass_kasten_young",
    "airmass_pickering",
    "airmass_plane_parallel",
    "airmass_rozenberg",
    "airmass_spherical",
    "airmass_young",
    "airmass_young_irvine",
    "angstrom_exponent",
    "angular_size",
    "apparent_magnitude",
    "colour_excess_from_line_ratio",
    "count_rate",
    "dawes_limit",
    "differential_refraction",
    "diffraction_limit",
    "distance_from_modulus",
    "distance_modulus",
    "dust_extinction_coefficient",
    "dust_extinction_magnitude",
    "dust_extinction_ratio",
    "exposure_time",
    "exposure_time_ccd",
    "extinction_from_optical_depth",
    "extra_atmospheric_magnitude",
    "flux_corrected_for_extinction",
    "flux_density_from_ab",
    "flux_density_from_st",
    "flux_lambda_from_nu",
    "flux_nu_from_lambda",
    "flux_ratio_from_magnitude",
    "focal_plane_angle",
    "focal_plane_offset",
    "hour_angle_at_zenith_distance",
    "k_correction_power_law",
    "langley_fit",
    "limiting_source_rate",
    "limiting_source_rate_ccd",
    "line_width_intrinsic",
    "line_width_km_s",
    "log10_nu_l_nu",
    "magnitude_error_from_snr",
    "magnitude_from_flux_ratio",
    "magnitude_per_pixel",
    "magnitude_sum",
    "magnitude_total",
    "observed_magnitude",
    "optical_depth_from_extinction",
    "optical_depth_power_law",
    "ozone_column_from_dobson",
    "ozone_cross_section_interpolated",
    "ozone_extinction_magnitude",
    "ozone_optical_depth",
    "ozone_optical_depth_from_table",
    "parallactic_angle",
    "parallactic_angle_rate",
    "plate_scale",
    "rayleigh_optical_depth",
    "redshift_from_velocity",
    "refraction_from_apparent",
    "refraction_from_true",
    "refraction_shell_from_apparent",
    "refraction_shell_from_true",
    "refraction_tan_series",
    "seeing_fwhm_fried",
    "seeing_fwhm_power",
    "signal_to_noise",
    "signal_to_noise_ccd",
    "size_from_angle",
    "st_magnitude",
    "stellar_colour_excess",
    "surface_brightness",
    "transmission",
    "vacuum_wavelength_from_air",
    "velocity_from_redshift",
    "velocity_from_wavelength",
    "zenith_distance",
    "zenith_distance_rate",
]
