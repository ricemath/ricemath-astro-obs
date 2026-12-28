// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "RiceMathAstroObs",
    products: [
        .library(name: "RiceMathAstroObs", targets: ["RiceMathAstroObs"]),
        .executable(name: "RiceMathAstroObsExample", targets: ["RiceMathAstroObsExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathAstroObs", path: "Sources/CRiceMathAstroObs"),
        .target(name: "RiceMathAstroObs", dependencies: ["CRiceMathAstroObs"]),
        .executableTarget(
            name: "RiceMathAstroObsExample", dependencies: ["RiceMathAstroObs"]),
        .testTarget(
            name: "RiceMathAstroObsTests", dependencies: ["RiceMathAstroObs"],
            path: "tests/RiceMathAstroObsTests"),
    ],
    swiftLanguageModes: [.v6]
)
