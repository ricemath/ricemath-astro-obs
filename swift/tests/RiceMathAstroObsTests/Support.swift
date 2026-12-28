import Foundation
import XCTest

/// The root of the repository, found from this file.
let repoRoot: URL = URL(fileURLWithPath: #filePath)
    .deletingLastPathComponent().deletingLastPathComponent()
    .deletingLastPathComponent().deletingLastPathComponent()

/// Read the lines of a text file of the repository; a missing file throws, so the test fails.
func readLines(_ relative: String) throws -> [String] {
    let text = try String(contentsOf: repoRoot.appendingPathComponent(relative), encoding: .utf8)
    var lines = text.components(separatedBy: "\n")
    if lines.last == "" { lines.removeLast() }
    return lines
}

/// Split a tab-separated line and keep the empty columns.
func columns(_ line: String) -> [String] {
    line.components(separatedBy: "\t")
}

/// Read a number of the replay data: a decimal number, `nan`, `inf` or `-inf`.
func parseNumber(_ text: String) throws -> Double {
    guard let value = Double(text) else {
        throw ReplayFault.message("not a number: \(text)")
    }
    return value
}

enum ReplayFault: Error {
    case message(String)
}

/// Split the numbers of a replay row into two arrays and the scalars that follow them.
/// A row with no scalars (a line fit) has either a length first (`wire`) or two equal halves.
func splitArrays(_ v: [Double], wire: Bool, scalars: Int) -> ([Double], [Double], [Double]) {
    if scalars == 0 {
        let length = wire ? Int(v[0]) : v.count / 2
        let start = wire ? 1 : 0
        return (Array(v[start..<start + length]), Array(v[(start + length)...]), [])
    }
    let nx = Int(v[0])
    let ny = Int(v[1])
    return (
        Array(v[2..<2 + nx]), Array(v[(2 + nx)..<(2 + nx + ny)]), Array(v[(2 + nx + ny)...])
    )
}

/// Camel case of a snake case name, as the wrapper writes it.
func camelCase(_ name: String) -> String {
    let parts = name.split(separator: "_").map(String.init)
    return parts[0] + parts.dropFirst().map { $0.prefix(1).uppercased() + $0.dropFirst() }.joined()
}
