// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "RiceMathConjunction",
    products: [
        .library(name: "RiceMathConjunction", targets: ["RiceMathConjunction"]),
        .executable(name: "RiceMathConjunctionExample", targets: ["RiceMathConjunctionExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathConjunction", path: "Sources/CRiceMathConjunction"),
        .target(name: "RiceMathConjunction", dependencies: ["CRiceMathConjunction"]),
        .executableTarget(
            name: "RiceMathConjunctionExample", dependencies: ["RiceMathConjunction"]),
        .testTarget(
            name: "RiceMathConjunctionTests",
            dependencies: ["RiceMathConjunction"],
            path: "tests/RiceMathConjunctionTests"),
    ],
    swiftLanguageModes: [.v6]
)
