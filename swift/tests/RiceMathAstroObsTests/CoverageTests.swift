import Foundation
import XCTest

@testable import RiceMathAstroObs

final class CoverageTests: XCTestCase {
    /// The C function names of the three headers, read when the test runs.
    static func headerNames() throws -> Set<String> {
        let folder = repoRoot.appendingPathComponent("capi/include")
        let files = try FileManager.default.contentsOfDirectory(atPath: folder.path)
            .filter { $0.hasSuffix(".h") }
        let pattern = try NSRegularExpression(pattern: "\\b(rm_astro_?obs_[a-z0-9_]+)\\(")
        var names = Set<String>()
        for file in files {
            let text = try String(contentsOf: folder.appendingPathComponent(file), encoding: .utf8)
            let range = NSRange(text.startIndex..., in: text)
            for match in pattern.matches(in: text, range: range) {
                names.insert(String(text[Range(match.range(at: 1), in: text)!]))
            }
        }
        return names
    }

    static func wrapperSource() throws -> String {
        let folder = repoRoot.appendingPathComponent("swift/Sources/RiceMathAstroObs")
        return try FileManager.default.contentsOfDirectory(atPath: folder.path)
            .filter { $0.hasSuffix(".swift") }.sorted()
            .map { try String(contentsOf: folder.appendingPathComponent($0), encoding: .utf8) }
            .joined(separator: "\n")
    }

    static func listed() throws -> [String: String] {
        var out: [String: String] = [:]
        for line in try readLines("swift/not-in-this-package.tsv")
        where !line.trimmingCharacters(in: .whitespaces).isEmpty && !line.hasPrefix("#") {
            let parts = line.components(separatedBy: "\t")
            out[parts[0]] = parts.count > 1 ? parts[1] : ""
        }
        return out
    }

    // Given the C headers, when the coverage test runs, then each function has a call in the
    // wrapper or a line in the tsv, and the test names each function that has neither.
    func testEachHeaderFunctionHasACallOrAReason() throws {
        let names = try Self.headerNames()
        XCTAssertFalse(names.isEmpty, "no C function found in capi/include")
        let source = try Self.wrapperSource()
        let listed = try Self.listed()
        let missing = names.filter { !source.contains($0 + "(") && listed[$0] == nil }.sorted()
        XCTAssertTrue(missing.isEmpty, "C functions with no Swift call and no tsv line: \(missing)")
        XCTAssertTrue(listed.values.allSatisfy { !$0.isEmpty }, "a line of the tsv has no reason")
        let unknown = listed.keys.filter { !names.contains("rm_astroobs_" + $0) }.sorted()
        XCTAssertTrue(unknown.isEmpty, "the tsv names functions that the headers lack: \(unknown)")
        print("coverage: \(names.count) C functions read from the headers, \(listed.count) listed")
    }

    // Given the page, when the test runs, then it is final and each function has a table line.
    func testPageHasATableLineForEachFunction() throws {
        let text = try readLines("swift/README.md").joined(separator: "\n")
        XCTAssertFalse(text.contains("package: in preparation"), "the page says in preparation")
        XCTAssertTrue(text.contains("## Release notes"), "no release notes")
        let table = text.components(separatedBy: "<!-- BEGIN GENERATED FUNCTION TABLE -->")
            .last!.components(separatedBy: "<!-- END GENERATED FUNCTION TABLE -->").first!
        let missing = wrappedFunctionNames.map(camelCase).filter { !table.contains("| `\($0)` |") }
        XCTAssertTrue(missing.isEmpty, "functions with no line in the table: \(missing)")
    }
}
