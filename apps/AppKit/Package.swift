// swift-tools-version: 5.9

import PackageDescription

let package = Package(
    name: "RhwpAppKit",
    platforms: [.macOS(.v12)],
    products: [.executable(name: "RhwpAppKit", targets: ["RhwpAppKit"])],
    dependencies: [.package(path: "../../bindings/swift")],
    targets: [
        .executableTarget(
            name: "RhwpAppKit",
            dependencies: [.product(name: "Rhwp", package: "swift")],
            resources: [.embedInCode("Resources/InsertPalette.json")]
        ),
        .testTarget(name: "RhwpAppKitTests", dependencies: ["RhwpAppKit"]),
    ]
)
