// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "RiceMathFiniteFieldsCodes",
    products: [
        .library(name: "RiceMathFiniteFieldsCodes", targets: ["RiceMathFiniteFieldsCodes"]),
        .executable(name: "RiceMathFiniteFieldsCodesExample", targets: ["RiceMathFiniteFieldsCodesExample"])
    ],
    targets: [
        .systemLibrary(name: "CRiceMathFiniteFieldsCodes"),
        .target(name: "RiceMathFiniteFieldsCodes", dependencies: ["CRiceMathFiniteFieldsCodes"], linkerSettings: [.linkedLibrary("m", .when(platforms: [.linux]))]),
        .executableTarget(name: "RiceMathFiniteFieldsCodesExample", dependencies: ["RiceMathFiniteFieldsCodes"]),
        .testTarget(name: "RiceMathFiniteFieldsCodesTests", dependencies: ["RiceMathFiniteFieldsCodes"], path: "tests/RiceMathFiniteFieldsCodesTests")
    ],
    swiftLanguageModes: [.v6]
)
