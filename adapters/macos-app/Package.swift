// swift-tools-version:5.9
// SPDX-License-Identifier: GPL-3.0-or-later
//
// Package.swift — TextVN macOS Menu Bar App & Settings Panel (P2-4, PLAN §3.6, PLAN §4.1)

import PackageDescription

// Tính absolute path tới `adapters/macos-imk/lib` từ `#filePath` (= Package.swift).
// Chỉ dùng stdlib vì PackageDescription scope không có Foundation (MAC-031/MAC-032).
let imkLibDir: String = {
    let filePath = "\(#filePath)"
    guard let pkgSlash = filePath.lastIndex(of: "/") else { return "../macos-imk/lib" }
    let pkgDir = filePath[..<pkgSlash]
    guard let adaptersSlash = pkgDir.lastIndex(of: "/") else { return "../macos-imk/lib" }
    return String(pkgDir[..<adaptersSlash]) + "/macos-imk/lib"
}()

let package = Package(
    name: "textvn-app",
    platforms: [.macOS(.v13)],
    products: [
        .executable(name: "TextVN", targets: ["TextVNApp"]),
        .library(name: "TextVNAppLib", targets: ["TextVNAppLib"]),
    ],
    dependencies: [],
    targets: [
        .target(
            name: "CTextVNFFI",
            path: "Sources/CTextVNFFI",
            publicHeadersPath: "include"
        ),
        .target(
            name: "TextVNAppLib",
            dependencies: ["CTextVNFFI"],
            path: "Sources/TextVNAppLib",
            linkerSettings: [
                .unsafeFlags(
                    ["-L\(imkLibDir)", "-ltextvn_ffi"],
                    .when(platforms: [.macOS])
                ),
            ]
        ),
        .executableTarget(
            name: "TextVNApp",
            dependencies: ["TextVNAppLib"],
            path: "Sources/TextVNApp"
        ),
        .testTarget(
            name: "TextVNAppTests",
            dependencies: ["TextVNAppLib"],
            path: "Tests/TextVNAppTests"
        ),
    ]
)
