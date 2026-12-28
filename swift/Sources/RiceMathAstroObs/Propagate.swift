// DO NOT EDIT: written by tools/gen_swift.py from the C headers.

import CRiceMathAstroObs

/// Check the counts of the arrays of a propagate call before the C library reads them.
func checkPropagateInputs(
    _ values: [Double], _ stdDevs: [Double], _ correlation: [Double]?, count: Int
) throws {
    guard values.count == count, stdDevs.count == count else {
        throw AstroObsError(
            kind: .invalidInput, field: "values",
            reason: "expected \(count) values and \(count) standard deviations")
    }
    if let matrix = correlation, matrix.count != count * count {
        throw AstroObsError(
            kind: .invalidInput, field: "correlation",
            reason: "expected \(count * count) numbers, row by row")
    }
}

/// Call the C function `rm_astroobs_airmass_plane_parallel_propagate`: values, standard deviations and an
/// optional row-major correlation matrix. The result holds the gradient.
public func airmassPlaneParallelPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagateInputs(values, stdDevs, correlation, count: 1)
    let safeCorrelation = correlation ?? [0.0]
    var outValue = 0.0
    var outStdDev = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0.0, count: 1)
    var detail = rm_astroobs_error_detail()
    let code = values.withUnsafeBufferPointer { pv in
        stdDevs.withUnsafeBufferPointer { ps in
            safeCorrelation.withUnsafeBufferPointer { pcb in
                gradient.withUnsafeMutableBufferPointer { pg in
                    let pc = correlation == nil ? nil : pcb.baseAddress
                    return rm_astroobs_airmass_plane_parallel_propagate(pv.baseAddress, ps.baseAddress, pc, &outValue, &outStdDev, &outNote, pg.baseAddress, &detail)
                }
            }
        }
    }
    try check(code, detail)
    return PropagateResult(
        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)
}

/// Call the C function `rm_astroobs_airmass_spherical_propagate`: values, standard deviations and an
/// optional row-major correlation matrix. The result holds the gradient.
public func airmassSphericalPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagateInputs(values, stdDevs, correlation, count: 2)
    let safeCorrelation = correlation ?? [0.0]
    var outValue = 0.0
    var outStdDev = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0.0, count: 2)
    var detail = rm_astroobs_error_detail()
    let code = values.withUnsafeBufferPointer { pv in
        stdDevs.withUnsafeBufferPointer { ps in
            safeCorrelation.withUnsafeBufferPointer { pcb in
                gradient.withUnsafeMutableBufferPointer { pg in
                    let pc = correlation == nil ? nil : pcb.baseAddress
                    return rm_astroobs_airmass_spherical_propagate(pv.baseAddress, ps.baseAddress, pc, &outValue, &outStdDev, &outNote, pg.baseAddress, &detail)
                }
            }
        }
    }
    try check(code, detail)
    return PropagateResult(
        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)
}

/// Call the C function `rm_astroobs_airmass_exponential_propagate`: values, standard deviations and an
/// optional row-major correlation matrix. The result holds the gradient.
public func airmassExponentialPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagateInputs(values, stdDevs, correlation, count: 2)
    let safeCorrelation = correlation ?? [0.0]
    var outValue = 0.0
    var outStdDev = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0.0, count: 2)
    var detail = rm_astroobs_error_detail()
    let code = values.withUnsafeBufferPointer { pv in
        stdDevs.withUnsafeBufferPointer { ps in
            safeCorrelation.withUnsafeBufferPointer { pcb in
                gradient.withUnsafeMutableBufferPointer { pg in
                    let pc = correlation == nil ? nil : pcb.baseAddress
                    return rm_astroobs_airmass_exponential_propagate(pv.baseAddress, ps.baseAddress, pc, &outValue, &outStdDev, &outNote, pg.baseAddress, &detail)
                }
            }
        }
    }
    try check(code, detail)
    return PropagateResult(
        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)
}

/// Call the C function `rm_astroobs_observed_magnitude_propagate`: values, standard deviations and an
/// optional row-major correlation matrix. The result holds the gradient.
public func observedMagnitudePropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagateInputs(values, stdDevs, correlation, count: 3)
    let safeCorrelation = correlation ?? [0.0]
    var outValue = 0.0
    var outStdDev = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0.0, count: 3)
    var detail = rm_astroobs_error_detail()
    let code = values.withUnsafeBufferPointer { pv in
        stdDevs.withUnsafeBufferPointer { ps in
            safeCorrelation.withUnsafeBufferPointer { pcb in
                gradient.withUnsafeMutableBufferPointer { pg in
                    let pc = correlation == nil ? nil : pcb.baseAddress
                    return rm_astroobs_observed_magnitude_propagate(pv.baseAddress, ps.baseAddress, pc, &outValue, &outStdDev, &outNote, pg.baseAddress, &detail)
                }
            }
        }
    }
    try check(code, detail)
    return PropagateResult(
        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)
}

/// Call the C function `rm_astroobs_extra_atmospheric_magnitude_propagate`: values, standard deviations and an
/// optional row-major correlation matrix. The result holds the gradient.
public func extraAtmosphericMagnitudePropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagateInputs(values, stdDevs, correlation, count: 3)
    let safeCorrelation = correlation ?? [0.0]
    var outValue = 0.0
    var outStdDev = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0.0, count: 3)
    var detail = rm_astroobs_error_detail()
    let code = values.withUnsafeBufferPointer { pv in
        stdDevs.withUnsafeBufferPointer { ps in
            safeCorrelation.withUnsafeBufferPointer { pcb in
                gradient.withUnsafeMutableBufferPointer { pg in
                    let pc = correlation == nil ? nil : pcb.baseAddress
                    return rm_astroobs_extra_atmospheric_magnitude_propagate(pv.baseAddress, ps.baseAddress, pc, &outValue, &outStdDev, &outNote, pg.baseAddress, &detail)
                }
            }
        }
    }
    try check(code, detail)
    return PropagateResult(
        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)
}

/// Call the C function `rm_astroobs_transmission_propagate`: values, standard deviations and an
/// optional row-major correlation matrix. The result holds the gradient.
public func transmissionPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagateInputs(values, stdDevs, correlation, count: 2)
    let safeCorrelation = correlation ?? [0.0]
    var outValue = 0.0
    var outStdDev = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0.0, count: 2)
    var detail = rm_astroobs_error_detail()
    let code = values.withUnsafeBufferPointer { pv in
        stdDevs.withUnsafeBufferPointer { ps in
            safeCorrelation.withUnsafeBufferPointer { pcb in
                gradient.withUnsafeMutableBufferPointer { pg in
                    let pc = correlation == nil ? nil : pcb.baseAddress
                    return rm_astroobs_transmission_propagate(pv.baseAddress, ps.baseAddress, pc, &outValue, &outStdDev, &outNote, pg.baseAddress, &detail)
                }
            }
        }
    }
    try check(code, detail)
    return PropagateResult(
        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)
}

/// Call the C function `rm_astroobs_extinction_from_optical_depth_propagate`: values, standard deviations and an
/// optional row-major correlation matrix. The result holds the gradient.
public func extinctionFromOpticalDepthPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagateInputs(values, stdDevs, correlation, count: 1)
    let safeCorrelation = correlation ?? [0.0]
    var outValue = 0.0
    var outStdDev = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0.0, count: 1)
    var detail = rm_astroobs_error_detail()
    let code = values.withUnsafeBufferPointer { pv in
        stdDevs.withUnsafeBufferPointer { ps in
            safeCorrelation.withUnsafeBufferPointer { pcb in
                gradient.withUnsafeMutableBufferPointer { pg in
                    let pc = correlation == nil ? nil : pcb.baseAddress
                    return rm_astroobs_extinction_from_optical_depth_propagate(pv.baseAddress, ps.baseAddress, pc, &outValue, &outStdDev, &outNote, pg.baseAddress, &detail)
                }
            }
        }
    }
    try check(code, detail)
    return PropagateResult(
        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)
}

/// Call the C function `rm_astroobs_optical_depth_from_extinction_propagate`: values, standard deviations and an
/// optional row-major correlation matrix. The result holds the gradient.
public func opticalDepthFromExtinctionPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagateInputs(values, stdDevs, correlation, count: 1)
    let safeCorrelation = correlation ?? [0.0]
    var outValue = 0.0
    var outStdDev = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0.0, count: 1)
    var detail = rm_astroobs_error_detail()
    let code = values.withUnsafeBufferPointer { pv in
        stdDevs.withUnsafeBufferPointer { ps in
            safeCorrelation.withUnsafeBufferPointer { pcb in
                gradient.withUnsafeMutableBufferPointer { pg in
                    let pc = correlation == nil ? nil : pcb.baseAddress
                    return rm_astroobs_optical_depth_from_extinction_propagate(pv.baseAddress, ps.baseAddress, pc, &outValue, &outStdDev, &outNote, pg.baseAddress, &detail)
                }
            }
        }
    }
    try check(code, detail)
    return PropagateResult(
        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)
}

/// Call the C function `rm_astroobs_optical_depth_power_law_propagate`: values, standard deviations and an
/// optional row-major correlation matrix. The result holds the gradient.
public func opticalDepthPowerLawPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagateInputs(values, stdDevs, correlation, count: 4)
    let safeCorrelation = correlation ?? [0.0]
    var outValue = 0.0
    var outStdDev = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0.0, count: 4)
    var detail = rm_astroobs_error_detail()
    let code = values.withUnsafeBufferPointer { pv in
        stdDevs.withUnsafeBufferPointer { ps in
            safeCorrelation.withUnsafeBufferPointer { pcb in
                gradient.withUnsafeMutableBufferPointer { pg in
                    let pc = correlation == nil ? nil : pcb.baseAddress
                    return rm_astroobs_optical_depth_power_law_propagate(pv.baseAddress, ps.baseAddress, pc, &outValue, &outStdDev, &outNote, pg.baseAddress, &detail)
                }
            }
        }
    }
    try check(code, detail)
    return PropagateResult(
        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)
}

/// Call the C function `rm_astroobs_angstrom_exponent_propagate`: values, standard deviations and an
/// optional row-major correlation matrix. The result holds the gradient.
public func angstromExponentPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagateInputs(values, stdDevs, correlation, count: 4)
    let safeCorrelation = correlation ?? [0.0]
    var outValue = 0.0
    var outStdDev = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0.0, count: 4)
    var detail = rm_astroobs_error_detail()
    let code = values.withUnsafeBufferPointer { pv in
        stdDevs.withUnsafeBufferPointer { ps in
            safeCorrelation.withUnsafeBufferPointer { pcb in
                gradient.withUnsafeMutableBufferPointer { pg in
                    let pc = correlation == nil ? nil : pcb.baseAddress
                    return rm_astroobs_angstrom_exponent_propagate(pv.baseAddress, ps.baseAddress, pc, &outValue, &outStdDev, &outNote, pg.baseAddress, &detail)
                }
            }
        }
    }
    try check(code, detail)
    return PropagateResult(
        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)
}

/// Call the C function `rm_astroobs_rayleigh_optical_depth_propagate`: values, standard deviations and an
/// optional row-major correlation matrix. The result holds the gradient.
public func rayleighOpticalDepthPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagateInputs(values, stdDevs, correlation, count: 5)
    let safeCorrelation = correlation ?? [0.0]
    var outValue = 0.0
    var outStdDev = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0.0, count: 5)
    var detail = rm_astroobs_error_detail()
    let code = values.withUnsafeBufferPointer { pv in
        stdDevs.withUnsafeBufferPointer { ps in
            safeCorrelation.withUnsafeBufferPointer { pcb in
                gradient.withUnsafeMutableBufferPointer { pg in
                    let pc = correlation == nil ? nil : pcb.baseAddress
                    return rm_astroobs_rayleigh_optical_depth_propagate(pv.baseAddress, ps.baseAddress, pc, &outValue, &outStdDev, &outNote, pg.baseAddress, &detail)
                }
            }
        }
    }
    try check(code, detail)
    return PropagateResult(
        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)
}

/// Call the C function `rm_astroobs_ab_magnitude_propagate`: values, standard deviations and an
/// optional row-major correlation matrix. The result holds the gradient.
public func abMagnitudePropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagateInputs(values, stdDevs, correlation, count: 1)
    let safeCorrelation = correlation ?? [0.0]
    var outValue = 0.0
    var outStdDev = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0.0, count: 1)
    var detail = rm_astroobs_error_detail()
    let code = values.withUnsafeBufferPointer { pv in
        stdDevs.withUnsafeBufferPointer { ps in
            safeCorrelation.withUnsafeBufferPointer { pcb in
                gradient.withUnsafeMutableBufferPointer { pg in
                    let pc = correlation == nil ? nil : pcb.baseAddress
                    return rm_astroobs_ab_magnitude_propagate(pv.baseAddress, ps.baseAddress, pc, &outValue, &outStdDev, &outNote, pg.baseAddress, &detail)
                }
            }
        }
    }
    try check(code, detail)
    return PropagateResult(
        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)
}

/// Call the C function `rm_astroobs_flux_density_from_ab_propagate`: values, standard deviations and an
/// optional row-major correlation matrix. The result holds the gradient.
public func fluxDensityFromAbPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagateInputs(values, stdDevs, correlation, count: 1)
    let safeCorrelation = correlation ?? [0.0]
    var outValue = 0.0
    var outStdDev = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0.0, count: 1)
    var detail = rm_astroobs_error_detail()
    let code = values.withUnsafeBufferPointer { pv in
        stdDevs.withUnsafeBufferPointer { ps in
            safeCorrelation.withUnsafeBufferPointer { pcb in
                gradient.withUnsafeMutableBufferPointer { pg in
                    let pc = correlation == nil ? nil : pcb.baseAddress
                    return rm_astroobs_flux_density_from_ab_propagate(pv.baseAddress, ps.baseAddress, pc, &outValue, &outStdDev, &outNote, pg.baseAddress, &detail)
                }
            }
        }
    }
    try check(code, detail)
    return PropagateResult(
        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)
}

/// Call the C function `rm_astroobs_st_magnitude_propagate`: values, standard deviations and an
/// optional row-major correlation matrix. The result holds the gradient.
public func stMagnitudePropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagateInputs(values, stdDevs, correlation, count: 1)
    let safeCorrelation = correlation ?? [0.0]
    var outValue = 0.0
    var outStdDev = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0.0, count: 1)
    var detail = rm_astroobs_error_detail()
    let code = values.withUnsafeBufferPointer { pv in
        stdDevs.withUnsafeBufferPointer { ps in
            safeCorrelation.withUnsafeBufferPointer { pcb in
                gradient.withUnsafeMutableBufferPointer { pg in
                    let pc = correlation == nil ? nil : pcb.baseAddress
                    return rm_astroobs_st_magnitude_propagate(pv.baseAddress, ps.baseAddress, pc, &outValue, &outStdDev, &outNote, pg.baseAddress, &detail)
                }
            }
        }
    }
    try check(code, detail)
    return PropagateResult(
        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)
}

/// Call the C function `rm_astroobs_flux_density_from_st_propagate`: values, standard deviations and an
/// optional row-major correlation matrix. The result holds the gradient.
public func fluxDensityFromStPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagateInputs(values, stdDevs, correlation, count: 1)
    let safeCorrelation = correlation ?? [0.0]
    var outValue = 0.0
    var outStdDev = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0.0, count: 1)
    var detail = rm_astroobs_error_detail()
    let code = values.withUnsafeBufferPointer { pv in
        stdDevs.withUnsafeBufferPointer { ps in
            safeCorrelation.withUnsafeBufferPointer { pcb in
                gradient.withUnsafeMutableBufferPointer { pg in
                    let pc = correlation == nil ? nil : pcb.baseAddress
                    return rm_astroobs_flux_density_from_st_propagate(pv.baseAddress, ps.baseAddress, pc, &outValue, &outStdDev, &outNote, pg.baseAddress, &detail)
                }
            }
        }
    }
    try check(code, detail)
    return PropagateResult(
        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)
}

/// Call the C function `rm_astroobs_flux_nu_from_lambda_propagate`: values, standard deviations and an
/// optional row-major correlation matrix. The result holds the gradient.
public func fluxNuFromLambdaPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagateInputs(values, stdDevs, correlation, count: 2)
    let safeCorrelation = correlation ?? [0.0]
    var outValue = 0.0
    var outStdDev = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0.0, count: 2)
    var detail = rm_astroobs_error_detail()
    let code = values.withUnsafeBufferPointer { pv in
        stdDevs.withUnsafeBufferPointer { ps in
            safeCorrelation.withUnsafeBufferPointer { pcb in
                gradient.withUnsafeMutableBufferPointer { pg in
                    let pc = correlation == nil ? nil : pcb.baseAddress
                    return rm_astroobs_flux_nu_from_lambda_propagate(pv.baseAddress, ps.baseAddress, pc, &outValue, &outStdDev, &outNote, pg.baseAddress, &detail)
                }
            }
        }
    }
    try check(code, detail)
    return PropagateResult(
        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)
}

/// Call the C function `rm_astroobs_flux_lambda_from_nu_propagate`: values, standard deviations and an
/// optional row-major correlation matrix. The result holds the gradient.
public func fluxLambdaFromNuPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagateInputs(values, stdDevs, correlation, count: 2)
    let safeCorrelation = correlation ?? [0.0]
    var outValue = 0.0
    var outStdDev = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0.0, count: 2)
    var detail = rm_astroobs_error_detail()
    let code = values.withUnsafeBufferPointer { pv in
        stdDevs.withUnsafeBufferPointer { ps in
            safeCorrelation.withUnsafeBufferPointer { pcb in
                gradient.withUnsafeMutableBufferPointer { pg in
                    let pc = correlation == nil ? nil : pcb.baseAddress
                    return rm_astroobs_flux_lambda_from_nu_propagate(pv.baseAddress, ps.baseAddress, pc, &outValue, &outStdDev, &outNote, pg.baseAddress, &detail)
                }
            }
        }
    }
    try check(code, detail)
    return PropagateResult(
        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)
}

/// Call the C function `rm_astroobs_zenith_distance_propagate`: values, standard deviations and an
/// optional row-major correlation matrix. The result holds the gradient.
public func zenithDistancePropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagateInputs(values, stdDevs, correlation, count: 3)
    let safeCorrelation = correlation ?? [0.0]
    var outValue = 0.0
    var outStdDev = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0.0, count: 3)
    var detail = rm_astroobs_error_detail()
    let code = values.withUnsafeBufferPointer { pv in
        stdDevs.withUnsafeBufferPointer { ps in
            safeCorrelation.withUnsafeBufferPointer { pcb in
                gradient.withUnsafeMutableBufferPointer { pg in
                    let pc = correlation == nil ? nil : pcb.baseAddress
                    return rm_astroobs_zenith_distance_propagate(pv.baseAddress, ps.baseAddress, pc, &outValue, &outStdDev, &outNote, pg.baseAddress, &detail)
                }
            }
        }
    }
    try check(code, detail)
    return PropagateResult(
        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)
}

/// Call the C function `rm_astroobs_parallactic_angle_propagate`: values, standard deviations and an
/// optional row-major correlation matrix. The result holds the gradient.
public func parallacticAnglePropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagateInputs(values, stdDevs, correlation, count: 3)
    let safeCorrelation = correlation ?? [0.0]
    var outValue = 0.0
    var outStdDev = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0.0, count: 3)
    var detail = rm_astroobs_error_detail()
    let code = values.withUnsafeBufferPointer { pv in
        stdDevs.withUnsafeBufferPointer { ps in
            safeCorrelation.withUnsafeBufferPointer { pcb in
                gradient.withUnsafeMutableBufferPointer { pg in
                    let pc = correlation == nil ? nil : pcb.baseAddress
                    return rm_astroobs_parallactic_angle_propagate(pv.baseAddress, ps.baseAddress, pc, &outValue, &outStdDev, &outNote, pg.baseAddress, &detail)
                }
            }
        }
    }
    try check(code, detail)
    return PropagateResult(
        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)
}

/// Call the C function `rm_astroobs_hour_angle_at_zenith_distance_propagate`: values, standard deviations and an
/// optional row-major correlation matrix. The result holds the gradient.
public func hourAngleAtZenithDistancePropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagateInputs(values, stdDevs, correlation, count: 3)
    let safeCorrelation = correlation ?? [0.0]
    var outValue = 0.0
    var outStdDev = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0.0, count: 3)
    var detail = rm_astroobs_error_detail()
    let code = values.withUnsafeBufferPointer { pv in
        stdDevs.withUnsafeBufferPointer { ps in
            safeCorrelation.withUnsafeBufferPointer { pcb in
                gradient.withUnsafeMutableBufferPointer { pg in
                    let pc = correlation == nil ? nil : pcb.baseAddress
                    return rm_astroobs_hour_angle_at_zenith_distance_propagate(pv.baseAddress, ps.baseAddress, pc, &outValue, &outStdDev, &outNote, pg.baseAddress, &detail)
                }
            }
        }
    }
    try check(code, detail)
    return PropagateResult(
        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)
}

/// Call the C function `rm_astroobs_zenith_distance_rate_propagate`: values, standard deviations and an
/// optional row-major correlation matrix. The result holds the gradient.
public func zenithDistanceRatePropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagateInputs(values, stdDevs, correlation, count: 3)
    let safeCorrelation = correlation ?? [0.0]
    var outValue = 0.0
    var outStdDev = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0.0, count: 3)
    var detail = rm_astroobs_error_detail()
    let code = values.withUnsafeBufferPointer { pv in
        stdDevs.withUnsafeBufferPointer { ps in
            safeCorrelation.withUnsafeBufferPointer { pcb in
                gradient.withUnsafeMutableBufferPointer { pg in
                    let pc = correlation == nil ? nil : pcb.baseAddress
                    return rm_astroobs_zenith_distance_rate_propagate(pv.baseAddress, ps.baseAddress, pc, &outValue, &outStdDev, &outNote, pg.baseAddress, &detail)
                }
            }
        }
    }
    try check(code, detail)
    return PropagateResult(
        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)
}

/// Call the C function `rm_astroobs_parallactic_angle_rate_propagate`: values, standard deviations and an
/// optional row-major correlation matrix. The result holds the gradient.
public func parallacticAngleRatePropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagateInputs(values, stdDevs, correlation, count: 3)
    let safeCorrelation = correlation ?? [0.0]
    var outValue = 0.0
    var outStdDev = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0.0, count: 3)
    var detail = rm_astroobs_error_detail()
    let code = values.withUnsafeBufferPointer { pv in
        stdDevs.withUnsafeBufferPointer { ps in
            safeCorrelation.withUnsafeBufferPointer { pcb in
                gradient.withUnsafeMutableBufferPointer { pg in
                    let pc = correlation == nil ? nil : pcb.baseAddress
                    return rm_astroobs_parallactic_angle_rate_propagate(pv.baseAddress, ps.baseAddress, pc, &outValue, &outStdDev, &outNote, pg.baseAddress, &detail)
                }
            }
        }
    }
    try check(code, detail)
    return PropagateResult(
        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)
}

/// Call the C function `rm_astroobs_magnitude_from_flux_ratio_propagate`: values, standard deviations and an
/// optional row-major correlation matrix. The result holds the gradient.
public func magnitudeFromFluxRatioPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagateInputs(values, stdDevs, correlation, count: 1)
    let safeCorrelation = correlation ?? [0.0]
    var outValue = 0.0
    var outStdDev = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0.0, count: 1)
    var detail = rm_astroobs_error_detail()
    let code = values.withUnsafeBufferPointer { pv in
        stdDevs.withUnsafeBufferPointer { ps in
            safeCorrelation.withUnsafeBufferPointer { pcb in
                gradient.withUnsafeMutableBufferPointer { pg in
                    let pc = correlation == nil ? nil : pcb.baseAddress
                    return rm_astroobs_magnitude_from_flux_ratio_propagate(pv.baseAddress, ps.baseAddress, pc, &outValue, &outStdDev, &outNote, pg.baseAddress, &detail)
                }
            }
        }
    }
    try check(code, detail)
    return PropagateResult(
        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)
}

/// Call the C function `rm_astroobs_flux_ratio_from_magnitude_propagate`: values, standard deviations and an
/// optional row-major correlation matrix. The result holds the gradient.
public func fluxRatioFromMagnitudePropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagateInputs(values, stdDevs, correlation, count: 1)
    let safeCorrelation = correlation ?? [0.0]
    var outValue = 0.0
    var outStdDev = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0.0, count: 1)
    var detail = rm_astroobs_error_detail()
    let code = values.withUnsafeBufferPointer { pv in
        stdDevs.withUnsafeBufferPointer { ps in
            safeCorrelation.withUnsafeBufferPointer { pcb in
                gradient.withUnsafeMutableBufferPointer { pg in
                    let pc = correlation == nil ? nil : pcb.baseAddress
                    return rm_astroobs_flux_ratio_from_magnitude_propagate(pv.baseAddress, ps.baseAddress, pc, &outValue, &outStdDev, &outNote, pg.baseAddress, &detail)
                }
            }
        }
    }
    try check(code, detail)
    return PropagateResult(
        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)
}

/// Call the C function `rm_astroobs_magnitude_sum_propagate`: values, standard deviations and an
/// optional row-major correlation matrix. The result holds the gradient.
public func magnitudeSumPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagateInputs(values, stdDevs, correlation, count: 2)
    let safeCorrelation = correlation ?? [0.0]
    var outValue = 0.0
    var outStdDev = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0.0, count: 2)
    var detail = rm_astroobs_error_detail()
    let code = values.withUnsafeBufferPointer { pv in
        stdDevs.withUnsafeBufferPointer { ps in
            safeCorrelation.withUnsafeBufferPointer { pcb in
                gradient.withUnsafeMutableBufferPointer { pg in
                    let pc = correlation == nil ? nil : pcb.baseAddress
                    return rm_astroobs_magnitude_sum_propagate(pv.baseAddress, ps.baseAddress, pc, &outValue, &outStdDev, &outNote, pg.baseAddress, &detail)
                }
            }
        }
    }
    try check(code, detail)
    return PropagateResult(
        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)
}

/// Call the C function `rm_astroobs_distance_modulus_propagate`: values, standard deviations and an
/// optional row-major correlation matrix. The result holds the gradient.
public func distanceModulusPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagateInputs(values, stdDevs, correlation, count: 1)
    let safeCorrelation = correlation ?? [0.0]
    var outValue = 0.0
    var outStdDev = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0.0, count: 1)
    var detail = rm_astroobs_error_detail()
    let code = values.withUnsafeBufferPointer { pv in
        stdDevs.withUnsafeBufferPointer { ps in
            safeCorrelation.withUnsafeBufferPointer { pcb in
                gradient.withUnsafeMutableBufferPointer { pg in
                    let pc = correlation == nil ? nil : pcb.baseAddress
                    return rm_astroobs_distance_modulus_propagate(pv.baseAddress, ps.baseAddress, pc, &outValue, &outStdDev, &outNote, pg.baseAddress, &detail)
                }
            }
        }
    }
    try check(code, detail)
    return PropagateResult(
        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)
}

/// Call the C function `rm_astroobs_distance_from_modulus_propagate`: values, standard deviations and an
/// optional row-major correlation matrix. The result holds the gradient.
public func distanceFromModulusPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagateInputs(values, stdDevs, correlation, count: 1)
    let safeCorrelation = correlation ?? [0.0]
    var outValue = 0.0
    var outStdDev = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0.0, count: 1)
    var detail = rm_astroobs_error_detail()
    let code = values.withUnsafeBufferPointer { pv in
        stdDevs.withUnsafeBufferPointer { ps in
            safeCorrelation.withUnsafeBufferPointer { pcb in
                gradient.withUnsafeMutableBufferPointer { pg in
                    let pc = correlation == nil ? nil : pcb.baseAddress
                    return rm_astroobs_distance_from_modulus_propagate(pv.baseAddress, ps.baseAddress, pc, &outValue, &outStdDev, &outNote, pg.baseAddress, &detail)
                }
            }
        }
    }
    try check(code, detail)
    return PropagateResult(
        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)
}

/// Call the C function `rm_astroobs_absolute_magnitude_propagate`: values, standard deviations and an
/// optional row-major correlation matrix. The result holds the gradient.
public func absoluteMagnitudePropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagateInputs(values, stdDevs, correlation, count: 2)
    let safeCorrelation = correlation ?? [0.0]
    var outValue = 0.0
    var outStdDev = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0.0, count: 2)
    var detail = rm_astroobs_error_detail()
    let code = values.withUnsafeBufferPointer { pv in
        stdDevs.withUnsafeBufferPointer { ps in
            safeCorrelation.withUnsafeBufferPointer { pcb in
                gradient.withUnsafeMutableBufferPointer { pg in
                    let pc = correlation == nil ? nil : pcb.baseAddress
                    return rm_astroobs_absolute_magnitude_propagate(pv.baseAddress, ps.baseAddress, pc, &outValue, &outStdDev, &outNote, pg.baseAddress, &detail)
                }
            }
        }
    }
    try check(code, detail)
    return PropagateResult(
        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)
}

/// Call the C function `rm_astroobs_magnitude_per_pixel_propagate`: values, standard deviations and an
/// optional row-major correlation matrix. The result holds the gradient.
public func magnitudePerPixelPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagateInputs(values, stdDevs, correlation, count: 2)
    let safeCorrelation = correlation ?? [0.0]
    var outValue = 0.0
    var outStdDev = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0.0, count: 2)
    var detail = rm_astroobs_error_detail()
    let code = values.withUnsafeBufferPointer { pv in
        stdDevs.withUnsafeBufferPointer { ps in
            safeCorrelation.withUnsafeBufferPointer { pcb in
                gradient.withUnsafeMutableBufferPointer { pg in
                    let pc = correlation == nil ? nil : pcb.baseAddress
                    return rm_astroobs_magnitude_per_pixel_propagate(pv.baseAddress, ps.baseAddress, pc, &outValue, &outStdDev, &outNote, pg.baseAddress, &detail)
                }
            }
        }
    }
    try check(code, detail)
    return PropagateResult(
        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)
}

/// Call the C function `rm_astroobs_count_rate_propagate`: values, standard deviations and an
/// optional row-major correlation matrix. The result holds the gradient.
public func countRatePropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagateInputs(values, stdDevs, correlation, count: 2)
    let safeCorrelation = correlation ?? [0.0]
    var outValue = 0.0
    var outStdDev = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0.0, count: 2)
    var detail = rm_astroobs_error_detail()
    let code = values.withUnsafeBufferPointer { pv in
        stdDevs.withUnsafeBufferPointer { ps in
            safeCorrelation.withUnsafeBufferPointer { pcb in
                gradient.withUnsafeMutableBufferPointer { pg in
                    let pc = correlation == nil ? nil : pcb.baseAddress
                    return rm_astroobs_count_rate_propagate(pv.baseAddress, ps.baseAddress, pc, &outValue, &outStdDev, &outNote, pg.baseAddress, &detail)
                }
            }
        }
    }
    try check(code, detail)
    return PropagateResult(
        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)
}

/// Call the C function `rm_astroobs_surface_brightness_propagate`: values, standard deviations and an
/// optional row-major correlation matrix. The result holds the gradient.
public func surfaceBrightnessPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagateInputs(values, stdDevs, correlation, count: 2)
    let safeCorrelation = correlation ?? [0.0]
    var outValue = 0.0
    var outStdDev = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0.0, count: 2)
    var detail = rm_astroobs_error_detail()
    let code = values.withUnsafeBufferPointer { pv in
        stdDevs.withUnsafeBufferPointer { ps in
            safeCorrelation.withUnsafeBufferPointer { pcb in
                gradient.withUnsafeMutableBufferPointer { pg in
                    let pc = correlation == nil ? nil : pcb.baseAddress
                    return rm_astroobs_surface_brightness_propagate(pv.baseAddress, ps.baseAddress, pc, &outValue, &outStdDev, &outNote, pg.baseAddress, &detail)
                }
            }
        }
    }
    try check(code, detail)
    return PropagateResult(
        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)
}

/// Call the C function `rm_astroobs_apparent_magnitude_propagate`: values, standard deviations and an
/// optional row-major correlation matrix. The result holds the gradient.
public func apparentMagnitudePropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagateInputs(values, stdDevs, correlation, count: 2)
    let safeCorrelation = correlation ?? [0.0]
    var outValue = 0.0
    var outStdDev = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0.0, count: 2)
    var detail = rm_astroobs_error_detail()
    let code = values.withUnsafeBufferPointer { pv in
        stdDevs.withUnsafeBufferPointer { ps in
            safeCorrelation.withUnsafeBufferPointer { pcb in
                gradient.withUnsafeMutableBufferPointer { pg in
                    let pc = correlation == nil ? nil : pcb.baseAddress
                    return rm_astroobs_apparent_magnitude_propagate(pv.baseAddress, ps.baseAddress, pc, &outValue, &outStdDev, &outNote, pg.baseAddress, &detail)
                }
            }
        }
    }
    try check(code, detail)
    return PropagateResult(
        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)
}

/// Call the C function `rm_astroobs_magnitude_error_from_snr_propagate`: values, standard deviations and an
/// optional row-major correlation matrix. The result holds the gradient.
public func magnitudeErrorFromSnrPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagateInputs(values, stdDevs, correlation, count: 1)
    let safeCorrelation = correlation ?? [0.0]
    var outValue = 0.0
    var outStdDev = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0.0, count: 1)
    var detail = rm_astroobs_error_detail()
    let code = values.withUnsafeBufferPointer { pv in
        stdDevs.withUnsafeBufferPointer { ps in
            safeCorrelation.withUnsafeBufferPointer { pcb in
                gradient.withUnsafeMutableBufferPointer { pg in
                    let pc = correlation == nil ? nil : pcb.baseAddress
                    return rm_astroobs_magnitude_error_from_snr_propagate(pv.baseAddress, ps.baseAddress, pc, &outValue, &outStdDev, &outNote, pg.baseAddress, &detail)
                }
            }
        }
    }
    try check(code, detail)
    return PropagateResult(
        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)
}

/// Call the C function `rm_astroobs_ozone_column_from_dobson_propagate`: values, standard deviations and an
/// optional row-major correlation matrix. The result holds the gradient.
public func ozoneColumnFromDobsonPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagateInputs(values, stdDevs, correlation, count: 1)
    let safeCorrelation = correlation ?? [0.0]
    var outValue = 0.0
    var outStdDev = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0.0, count: 1)
    var detail = rm_astroobs_error_detail()
    let code = values.withUnsafeBufferPointer { pv in
        stdDevs.withUnsafeBufferPointer { ps in
            safeCorrelation.withUnsafeBufferPointer { pcb in
                gradient.withUnsafeMutableBufferPointer { pg in
                    let pc = correlation == nil ? nil : pcb.baseAddress
                    return rm_astroobs_ozone_column_from_dobson_propagate(pv.baseAddress, ps.baseAddress, pc, &outValue, &outStdDev, &outNote, pg.baseAddress, &detail)
                }
            }
        }
    }
    try check(code, detail)
    return PropagateResult(
        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)
}

/// Call the C function `rm_astroobs_ozone_optical_depth_propagate`: values, standard deviations and an
/// optional row-major correlation matrix. The result holds the gradient.
public func ozoneOpticalDepthPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagateInputs(values, stdDevs, correlation, count: 2)
    let safeCorrelation = correlation ?? [0.0]
    var outValue = 0.0
    var outStdDev = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0.0, count: 2)
    var detail = rm_astroobs_error_detail()
    let code = values.withUnsafeBufferPointer { pv in
        stdDevs.withUnsafeBufferPointer { ps in
            safeCorrelation.withUnsafeBufferPointer { pcb in
                gradient.withUnsafeMutableBufferPointer { pg in
                    let pc = correlation == nil ? nil : pcb.baseAddress
                    return rm_astroobs_ozone_optical_depth_propagate(pv.baseAddress, ps.baseAddress, pc, &outValue, &outStdDev, &outNote, pg.baseAddress, &detail)
                }
            }
        }
    }
    try check(code, detail)
    return PropagateResult(
        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)
}

/// Call the C function `rm_astroobs_ozone_extinction_magnitude_propagate`: values, standard deviations and an
/// optional row-major correlation matrix. The result holds the gradient.
public func ozoneExtinctionMagnitudePropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagateInputs(values, stdDevs, correlation, count: 2)
    let safeCorrelation = correlation ?? [0.0]
    var outValue = 0.0
    var outStdDev = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0.0, count: 2)
    var detail = rm_astroobs_error_detail()
    let code = values.withUnsafeBufferPointer { pv in
        stdDevs.withUnsafeBufferPointer { ps in
            safeCorrelation.withUnsafeBufferPointer { pcb in
                gradient.withUnsafeMutableBufferPointer { pg in
                    let pc = correlation == nil ? nil : pcb.baseAddress
                    return rm_astroobs_ozone_extinction_magnitude_propagate(pv.baseAddress, ps.baseAddress, pc, &outValue, &outStdDev, &outNote, pg.baseAddress, &detail)
                }
            }
        }
    }
    try check(code, detail)
    return PropagateResult(
        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)
}

/// Call the C function `rm_astroobs_plate_scale_propagate`: values, standard deviations and an
/// optional row-major correlation matrix. The result holds the gradient.
public func plateScalePropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagateInputs(values, stdDevs, correlation, count: 1)
    let safeCorrelation = correlation ?? [0.0]
    var outValue = 0.0
    var outStdDev = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0.0, count: 1)
    var detail = rm_astroobs_error_detail()
    let code = values.withUnsafeBufferPointer { pv in
        stdDevs.withUnsafeBufferPointer { ps in
            safeCorrelation.withUnsafeBufferPointer { pcb in
                gradient.withUnsafeMutableBufferPointer { pg in
                    let pc = correlation == nil ? nil : pcb.baseAddress
                    return rm_astroobs_plate_scale_propagate(pv.baseAddress, ps.baseAddress, pc, &outValue, &outStdDev, &outNote, pg.baseAddress, &detail)
                }
            }
        }
    }
    try check(code, detail)
    return PropagateResult(
        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)
}

/// Call the C function `rm_astroobs_angular_size_propagate`: values, standard deviations and an
/// optional row-major correlation matrix. The result holds the gradient.
public func angularSizePropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagateInputs(values, stdDevs, correlation, count: 2)
    let safeCorrelation = correlation ?? [0.0]
    var outValue = 0.0
    var outStdDev = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0.0, count: 2)
    var detail = rm_astroobs_error_detail()
    let code = values.withUnsafeBufferPointer { pv in
        stdDevs.withUnsafeBufferPointer { ps in
            safeCorrelation.withUnsafeBufferPointer { pcb in
                gradient.withUnsafeMutableBufferPointer { pg in
                    let pc = correlation == nil ? nil : pcb.baseAddress
                    return rm_astroobs_angular_size_propagate(pv.baseAddress, ps.baseAddress, pc, &outValue, &outStdDev, &outNote, pg.baseAddress, &detail)
                }
            }
        }
    }
    try check(code, detail)
    return PropagateResult(
        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)
}

/// Call the C function `rm_astroobs_size_from_angle_propagate`: values, standard deviations and an
/// optional row-major correlation matrix. The result holds the gradient.
public func sizeFromAnglePropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagateInputs(values, stdDevs, correlation, count: 2)
    let safeCorrelation = correlation ?? [0.0]
    var outValue = 0.0
    var outStdDev = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0.0, count: 2)
    var detail = rm_astroobs_error_detail()
    let code = values.withUnsafeBufferPointer { pv in
        stdDevs.withUnsafeBufferPointer { ps in
            safeCorrelation.withUnsafeBufferPointer { pcb in
                gradient.withUnsafeMutableBufferPointer { pg in
                    let pc = correlation == nil ? nil : pcb.baseAddress
                    return rm_astroobs_size_from_angle_propagate(pv.baseAddress, ps.baseAddress, pc, &outValue, &outStdDev, &outNote, pg.baseAddress, &detail)
                }
            }
        }
    }
    try check(code, detail)
    return PropagateResult(
        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)
}

/// Call the C function `rm_astroobs_focal_plane_angle_propagate`: values, standard deviations and an
/// optional row-major correlation matrix. The result holds the gradient.
public func focalPlaneAnglePropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagateInputs(values, stdDevs, correlation, count: 2)
    let safeCorrelation = correlation ?? [0.0]
    var outValue = 0.0
    var outStdDev = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0.0, count: 2)
    var detail = rm_astroobs_error_detail()
    let code = values.withUnsafeBufferPointer { pv in
        stdDevs.withUnsafeBufferPointer { ps in
            safeCorrelation.withUnsafeBufferPointer { pcb in
                gradient.withUnsafeMutableBufferPointer { pg in
                    let pc = correlation == nil ? nil : pcb.baseAddress
                    return rm_astroobs_focal_plane_angle_propagate(pv.baseAddress, ps.baseAddress, pc, &outValue, &outStdDev, &outNote, pg.baseAddress, &detail)
                }
            }
        }
    }
    try check(code, detail)
    return PropagateResult(
        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)
}

/// Call the C function `rm_astroobs_focal_plane_offset_propagate`: values, standard deviations and an
/// optional row-major correlation matrix. The result holds the gradient.
public func focalPlaneOffsetPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagateInputs(values, stdDevs, correlation, count: 2)
    let safeCorrelation = correlation ?? [0.0]
    var outValue = 0.0
    var outStdDev = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0.0, count: 2)
    var detail = rm_astroobs_error_detail()
    let code = values.withUnsafeBufferPointer { pv in
        stdDevs.withUnsafeBufferPointer { ps in
            safeCorrelation.withUnsafeBufferPointer { pcb in
                gradient.withUnsafeMutableBufferPointer { pg in
                    let pc = correlation == nil ? nil : pcb.baseAddress
                    return rm_astroobs_focal_plane_offset_propagate(pv.baseAddress, ps.baseAddress, pc, &outValue, &outStdDev, &outNote, pg.baseAddress, &detail)
                }
            }
        }
    }
    try check(code, detail)
    return PropagateResult(
        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)
}

/// Call the C function `rm_astroobs_diffraction_limit_propagate`: values, standard deviations and an
/// optional row-major correlation matrix. The result holds the gradient.
public func diffractionLimitPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagateInputs(values, stdDevs, correlation, count: 2)
    let safeCorrelation = correlation ?? [0.0]
    var outValue = 0.0
    var outStdDev = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0.0, count: 2)
    var detail = rm_astroobs_error_detail()
    let code = values.withUnsafeBufferPointer { pv in
        stdDevs.withUnsafeBufferPointer { ps in
            safeCorrelation.withUnsafeBufferPointer { pcb in
                gradient.withUnsafeMutableBufferPointer { pg in
                    let pc = correlation == nil ? nil : pcb.baseAddress
                    return rm_astroobs_diffraction_limit_propagate(pv.baseAddress, ps.baseAddress, pc, &outValue, &outStdDev, &outNote, pg.baseAddress, &detail)
                }
            }
        }
    }
    try check(code, detail)
    return PropagateResult(
        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)
}

/// Call the C function `rm_astroobs_refraction_from_apparent_propagate`: values, standard deviations and an
/// optional row-major correlation matrix. The result holds the gradient.
public func refractionFromApparentPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagateInputs(values, stdDevs, correlation, count: 2)
    let safeCorrelation = correlation ?? [0.0]
    var outValue = 0.0
    var outStdDev = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0.0, count: 2)
    var detail = rm_astroobs_error_detail()
    let code = values.withUnsafeBufferPointer { pv in
        stdDevs.withUnsafeBufferPointer { ps in
            safeCorrelation.withUnsafeBufferPointer { pcb in
                gradient.withUnsafeMutableBufferPointer { pg in
                    let pc = correlation == nil ? nil : pcb.baseAddress
                    return rm_astroobs_refraction_from_apparent_propagate(pv.baseAddress, ps.baseAddress, pc, &outValue, &outStdDev, &outNote, pg.baseAddress, &detail)
                }
            }
        }
    }
    try check(code, detail)
    return PropagateResult(
        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)
}

/// Call the C function `rm_astroobs_refraction_from_true_propagate`: values, standard deviations and an
/// optional row-major correlation matrix. The result holds the gradient.
public func refractionFromTruePropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagateInputs(values, stdDevs, correlation, count: 2)
    let safeCorrelation = correlation ?? [0.0]
    var outValue = 0.0
    var outStdDev = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0.0, count: 2)
    var detail = rm_astroobs_error_detail()
    let code = values.withUnsafeBufferPointer { pv in
        stdDevs.withUnsafeBufferPointer { ps in
            safeCorrelation.withUnsafeBufferPointer { pcb in
                gradient.withUnsafeMutableBufferPointer { pg in
                    let pc = correlation == nil ? nil : pcb.baseAddress
                    return rm_astroobs_refraction_from_true_propagate(pv.baseAddress, ps.baseAddress, pc, &outValue, &outStdDev, &outNote, pg.baseAddress, &detail)
                }
            }
        }
    }
    try check(code, detail)
    return PropagateResult(
        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)
}

/// Call the C function `rm_astroobs_differential_refraction_propagate`: values, standard deviations and an
/// optional row-major correlation matrix. The result holds the gradient.
public func differentialRefractionPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagateInputs(values, stdDevs, correlation, count: 3)
    let safeCorrelation = correlation ?? [0.0]
    var outValue = 0.0
    var outStdDev = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0.0, count: 3)
    var detail = rm_astroobs_error_detail()
    let code = values.withUnsafeBufferPointer { pv in
        stdDevs.withUnsafeBufferPointer { ps in
            safeCorrelation.withUnsafeBufferPointer { pcb in
                gradient.withUnsafeMutableBufferPointer { pg in
                    let pc = correlation == nil ? nil : pcb.baseAddress
                    return rm_astroobs_differential_refraction_propagate(pv.baseAddress, ps.baseAddress, pc, &outValue, &outStdDev, &outNote, pg.baseAddress, &detail)
                }
            }
        }
    }
    try check(code, detail)
    return PropagateResult(
        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)
}

/// Call the C function `rm_astroobs_refraction_tan_series_propagate`: values, standard deviations and an
/// optional row-major correlation matrix. The result holds the gradient.
public func refractionTanSeriesPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagateInputs(values, stdDevs, correlation, count: 3)
    let safeCorrelation = correlation ?? [0.0]
    var outValue = 0.0
    var outStdDev = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0.0, count: 3)
    var detail = rm_astroobs_error_detail()
    let code = values.withUnsafeBufferPointer { pv in
        stdDevs.withUnsafeBufferPointer { ps in
            safeCorrelation.withUnsafeBufferPointer { pcb in
                gradient.withUnsafeMutableBufferPointer { pg in
                    let pc = correlation == nil ? nil : pcb.baseAddress
                    return rm_astroobs_refraction_tan_series_propagate(pv.baseAddress, ps.baseAddress, pc, &outValue, &outStdDev, &outNote, pg.baseAddress, &detail)
                }
            }
        }
    }
    try check(code, detail)
    return PropagateResult(
        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)
}

/// Call the C function `rm_astroobs_refraction_shell_from_apparent_propagate`: values, standard deviations and an
/// optional row-major correlation matrix. The result holds the gradient.
public func refractionShellFromApparentPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagateInputs(values, stdDevs, correlation, count: 3)
    let safeCorrelation = correlation ?? [0.0]
    var outValue = 0.0
    var outStdDev = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0.0, count: 3)
    var detail = rm_astroobs_error_detail()
    let code = values.withUnsafeBufferPointer { pv in
        stdDevs.withUnsafeBufferPointer { ps in
            safeCorrelation.withUnsafeBufferPointer { pcb in
                gradient.withUnsafeMutableBufferPointer { pg in
                    let pc = correlation == nil ? nil : pcb.baseAddress
                    return rm_astroobs_refraction_shell_from_apparent_propagate(pv.baseAddress, ps.baseAddress, pc, &outValue, &outStdDev, &outNote, pg.baseAddress, &detail)
                }
            }
        }
    }
    try check(code, detail)
    return PropagateResult(
        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)
}

/// Call the C function `rm_astroobs_refraction_shell_from_true_propagate`: values, standard deviations and an
/// optional row-major correlation matrix. The result holds the gradient.
public func refractionShellFromTruePropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagateInputs(values, stdDevs, correlation, count: 3)
    let safeCorrelation = correlation ?? [0.0]
    var outValue = 0.0
    var outStdDev = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0.0, count: 3)
    var detail = rm_astroobs_error_detail()
    let code = values.withUnsafeBufferPointer { pv in
        stdDevs.withUnsafeBufferPointer { ps in
            safeCorrelation.withUnsafeBufferPointer { pcb in
                gradient.withUnsafeMutableBufferPointer { pg in
                    let pc = correlation == nil ? nil : pcb.baseAddress
                    return rm_astroobs_refraction_shell_from_true_propagate(pv.baseAddress, ps.baseAddress, pc, &outValue, &outStdDev, &outNote, pg.baseAddress, &detail)
                }
            }
        }
    }
    try check(code, detail)
    return PropagateResult(
        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)
}

/// Call the C function `rm_astroobs_dawes_limit_propagate`: values, standard deviations and an
/// optional row-major correlation matrix. The result holds the gradient.
public func dawesLimitPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagateInputs(values, stdDevs, correlation, count: 1)
    let safeCorrelation = correlation ?? [0.0]
    var outValue = 0.0
    var outStdDev = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0.0, count: 1)
    var detail = rm_astroobs_error_detail()
    let code = values.withUnsafeBufferPointer { pv in
        stdDevs.withUnsafeBufferPointer { ps in
            safeCorrelation.withUnsafeBufferPointer { pcb in
                gradient.withUnsafeMutableBufferPointer { pg in
                    let pc = correlation == nil ? nil : pcb.baseAddress
                    return rm_astroobs_dawes_limit_propagate(pv.baseAddress, ps.baseAddress, pc, &outValue, &outStdDev, &outNote, pg.baseAddress, &detail)
                }
            }
        }
    }
    try check(code, detail)
    return PropagateResult(
        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)
}

/// Call the C function `rm_astroobs_seeing_fwhm_fried_propagate`: values, standard deviations and an
/// optional row-major correlation matrix. The result holds the gradient.
public func seeingFwhmFriedPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagateInputs(values, stdDevs, correlation, count: 2)
    let safeCorrelation = correlation ?? [0.0]
    var outValue = 0.0
    var outStdDev = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0.0, count: 2)
    var detail = rm_astroobs_error_detail()
    let code = values.withUnsafeBufferPointer { pv in
        stdDevs.withUnsafeBufferPointer { ps in
            safeCorrelation.withUnsafeBufferPointer { pcb in
                gradient.withUnsafeMutableBufferPointer { pg in
                    let pc = correlation == nil ? nil : pcb.baseAddress
                    return rm_astroobs_seeing_fwhm_fried_propagate(pv.baseAddress, ps.baseAddress, pc, &outValue, &outStdDev, &outNote, pg.baseAddress, &detail)
                }
            }
        }
    }
    try check(code, detail)
    return PropagateResult(
        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)
}

/// Call the C function `rm_astroobs_seeing_fwhm_power_propagate`: values, standard deviations and an
/// optional row-major correlation matrix. The result holds the gradient.
public func seeingFwhmPowerPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagateInputs(values, stdDevs, correlation, count: 3)
    let safeCorrelation = correlation ?? [0.0]
    var outValue = 0.0
    var outStdDev = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0.0, count: 3)
    var detail = rm_astroobs_error_detail()
    let code = values.withUnsafeBufferPointer { pv in
        stdDevs.withUnsafeBufferPointer { ps in
            safeCorrelation.withUnsafeBufferPointer { pcb in
                gradient.withUnsafeMutableBufferPointer { pg in
                    let pc = correlation == nil ? nil : pcb.baseAddress
                    return rm_astroobs_seeing_fwhm_power_propagate(pv.baseAddress, ps.baseAddress, pc, &outValue, &outStdDev, &outNote, pg.baseAddress, &detail)
                }
            }
        }
    }
    try check(code, detail)
    return PropagateResult(
        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)
}

/// Call the C function `rm_astroobs_signal_to_noise_propagate`: values, standard deviations and an
/// optional row-major correlation matrix. The result holds the gradient.
public func signalToNoisePropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagateInputs(values, stdDevs, correlation, count: 6)
    let safeCorrelation = correlation ?? [0.0]
    var outValue = 0.0
    var outStdDev = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0.0, count: 6)
    var detail = rm_astroobs_error_detail()
    let code = values.withUnsafeBufferPointer { pv in
        stdDevs.withUnsafeBufferPointer { ps in
            safeCorrelation.withUnsafeBufferPointer { pcb in
                gradient.withUnsafeMutableBufferPointer { pg in
                    let pc = correlation == nil ? nil : pcb.baseAddress
                    return rm_astroobs_signal_to_noise_propagate(pv.baseAddress, ps.baseAddress, pc, &outValue, &outStdDev, &outNote, pg.baseAddress, &detail)
                }
            }
        }
    }
    try check(code, detail)
    return PropagateResult(
        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)
}

/// Call the C function `rm_astroobs_exposure_time_propagate`: values, standard deviations and an
/// optional row-major correlation matrix. The result holds the gradient.
public func exposureTimePropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagateInputs(values, stdDevs, correlation, count: 6)
    let safeCorrelation = correlation ?? [0.0]
    var outValue = 0.0
    var outStdDev = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0.0, count: 6)
    var detail = rm_astroobs_error_detail()
    let code = values.withUnsafeBufferPointer { pv in
        stdDevs.withUnsafeBufferPointer { ps in
            safeCorrelation.withUnsafeBufferPointer { pcb in
                gradient.withUnsafeMutableBufferPointer { pg in
                    let pc = correlation == nil ? nil : pcb.baseAddress
                    return rm_astroobs_exposure_time_propagate(pv.baseAddress, ps.baseAddress, pc, &outValue, &outStdDev, &outNote, pg.baseAddress, &detail)
                }
            }
        }
    }
    try check(code, detail)
    return PropagateResult(
        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)
}

/// Call the C function `rm_astroobs_limiting_source_rate_propagate`: values, standard deviations and an
/// optional row-major correlation matrix. The result holds the gradient.
public func limitingSourceRatePropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagateInputs(values, stdDevs, correlation, count: 6)
    let safeCorrelation = correlation ?? [0.0]
    var outValue = 0.0
    var outStdDev = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0.0, count: 6)
    var detail = rm_astroobs_error_detail()
    let code = values.withUnsafeBufferPointer { pv in
        stdDevs.withUnsafeBufferPointer { ps in
            safeCorrelation.withUnsafeBufferPointer { pcb in
                gradient.withUnsafeMutableBufferPointer { pg in
                    let pc = correlation == nil ? nil : pcb.baseAddress
                    return rm_astroobs_limiting_source_rate_propagate(pv.baseAddress, ps.baseAddress, pc, &outValue, &outStdDev, &outNote, pg.baseAddress, &detail)
                }
            }
        }
    }
    try check(code, detail)
    return PropagateResult(
        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)
}

/// Call the C function `rm_astroobs_signal_to_noise_ccd_propagate`: values, standard deviations and an
/// optional row-major correlation matrix. The result holds the gradient.
public func signalToNoiseCcdPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagateInputs(values, stdDevs, correlation, count: 8)
    let safeCorrelation = correlation ?? [0.0]
    var outValue = 0.0
    var outStdDev = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0.0, count: 8)
    var detail = rm_astroobs_error_detail()
    let code = values.withUnsafeBufferPointer { pv in
        stdDevs.withUnsafeBufferPointer { ps in
            safeCorrelation.withUnsafeBufferPointer { pcb in
                gradient.withUnsafeMutableBufferPointer { pg in
                    let pc = correlation == nil ? nil : pcb.baseAddress
                    return rm_astroobs_signal_to_noise_ccd_propagate(pv.baseAddress, ps.baseAddress, pc, &outValue, &outStdDev, &outNote, pg.baseAddress, &detail)
                }
            }
        }
    }
    try check(code, detail)
    return PropagateResult(
        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)
}

/// Call the C function `rm_astroobs_exposure_time_ccd_propagate`: values, standard deviations and an
/// optional row-major correlation matrix. The result holds the gradient.
public func exposureTimeCcdPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagateInputs(values, stdDevs, correlation, count: 8)
    let safeCorrelation = correlation ?? [0.0]
    var outValue = 0.0
    var outStdDev = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0.0, count: 8)
    var detail = rm_astroobs_error_detail()
    let code = values.withUnsafeBufferPointer { pv in
        stdDevs.withUnsafeBufferPointer { ps in
            safeCorrelation.withUnsafeBufferPointer { pcb in
                gradient.withUnsafeMutableBufferPointer { pg in
                    let pc = correlation == nil ? nil : pcb.baseAddress
                    return rm_astroobs_exposure_time_ccd_propagate(pv.baseAddress, ps.baseAddress, pc, &outValue, &outStdDev, &outNote, pg.baseAddress, &detail)
                }
            }
        }
    }
    try check(code, detail)
    return PropagateResult(
        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)
}

/// Call the C function `rm_astroobs_limiting_source_rate_ccd_propagate`: values, standard deviations and an
/// optional row-major correlation matrix. The result holds the gradient.
public func limitingSourceRateCcdPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagateInputs(values, stdDevs, correlation, count: 8)
    let safeCorrelation = correlation ?? [0.0]
    var outValue = 0.0
    var outStdDev = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0.0, count: 8)
    var detail = rm_astroobs_error_detail()
    let code = values.withUnsafeBufferPointer { pv in
        stdDevs.withUnsafeBufferPointer { ps in
            safeCorrelation.withUnsafeBufferPointer { pcb in
                gradient.withUnsafeMutableBufferPointer { pg in
                    let pc = correlation == nil ? nil : pcb.baseAddress
                    return rm_astroobs_limiting_source_rate_ccd_propagate(pv.baseAddress, ps.baseAddress, pc, &outValue, &outStdDev, &outNote, pg.baseAddress, &detail)
                }
            }
        }
    }
    try check(code, detail)
    return PropagateResult(
        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)
}

/// Call the C function `rm_astroobs_dust_extinction_magnitude_with_propagate`: values, standard deviations and an
/// optional row-major correlation matrix. The result holds the gradient.
public func dustExtinctionMagnitudePropagate(settings: Settings, wavelengthUm: Double, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagateInputs(values, stdDevs, correlation, count: 1)
    let safeCorrelation = correlation ?? [0.0]
    var outValue = 0.0
    var outStdDev = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0.0, count: 1)
    var detail = rm_astroobs_error_detail()
    let code = settings.withPointer { sp in
        values.withUnsafeBufferPointer { pv in
            stdDevs.withUnsafeBufferPointer { ps in
                safeCorrelation.withUnsafeBufferPointer { pcb in
                    gradient.withUnsafeMutableBufferPointer { pg in
                        let pc = correlation == nil ? nil : pcb.baseAddress
                        return rm_astroobs_dust_extinction_magnitude_with_propagate(sp, wavelengthUm, pv.baseAddress, ps.baseAddress, pc, &outValue, &outStdDev, &outNote, pg.baseAddress, &detail)
                    }
                }
            }
        }
    }
    try check(code, detail)
    return PropagateResult(
        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)
}

/// Call the C function `rm_astroobs_stellar_colour_excess_with_propagate`: values, standard deviations and an
/// optional row-major correlation matrix. The result holds the gradient.
public func stellarColourExcessPropagate(settings: Settings, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagateResult {
    try checkPropagateInputs(values, stdDevs, correlation, count: 1)
    let safeCorrelation = correlation ?? [0.0]
    var outValue = 0.0
    var outStdDev = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0.0, count: 1)
    var detail = rm_astroobs_error_detail()
    let code = settings.withPointer { sp in
        values.withUnsafeBufferPointer { pv in
            stdDevs.withUnsafeBufferPointer { ps in
                safeCorrelation.withUnsafeBufferPointer { pcb in
                    gradient.withUnsafeMutableBufferPointer { pg in
                        let pc = correlation == nil ? nil : pcb.baseAddress
                        return rm_astroobs_stellar_colour_excess_with_propagate(sp, pv.baseAddress, ps.baseAddress, pc, &outValue, &outStdDev, &outNote, pg.baseAddress, &detail)
                    }
                }
            }
        }
    }
    try check(code, detail)
    return PropagateResult(
        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)
}
