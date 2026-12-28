import RiceMathAstroObs

do {
    let plain = try airmassPlaneParallel(zenith: 0.5)
    print("Plain:    \(plain)")
    let measured = try airmassPlaneParallel(zenith: Measured(value: 0.5, stdDev: 0.01))
    print("Measured: \(measured.value)")
    print("Std dev:  \(measured.stdDev > 0.0)")
    print("Note:     \(measured.note)")
    _ = try airmassPlaneParallel(zenith: -1.0)
} catch let error as AstroObsError {
    print("\(error.kind.name): \(error.field)")
}
