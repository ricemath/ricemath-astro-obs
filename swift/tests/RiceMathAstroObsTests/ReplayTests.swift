import Foundation
import XCTest

import RiceMathAstroObs

/// Replay of the data that the Java tests replay, with the same tolerances.
final class ReplayTests: XCTestCase {
    /// The names of the wrapped functions that a replay row called, with "/double" or "/float".
    nonisolated(unsafe) static var replayed = Set<String>()

    private func call(_ name: String, _ v: [Double], single: Bool, wire: Bool) throws -> [Double] {
        let result = single ? try callSingle(name, v, wire: wire) : try callDouble(name, v, wire: wire)
        guard let values = result else {
            throw ReplayFault.message("no wrapper in the replay table: \(name) single=\(single)")
        }
        return values
    }

    // Given the oracle fixtures, when each row is replayed in double and float, then the result
    // is inside the bound of the row, or the error has the kind and the field of the row.
    func testFixtureRows() throws {
        var count = 0
        for file in ["values.tsv", "values_f32.tsv", "seeing.tsv", "seeing_f32.tsv"] {
            let single = file.contains("f32")
            for line in try readLines("tests/fixtures/\(file)") {
                if line.hasPrefix("#") || line.hasPrefix("function") || line.isEmpty { continue }
                let c = columns(line)
                let args = try (2..<10).filter { c[$0] != "-" }.map { try parseNumber(c[$0]) }
                do {
                    let values = try call(c[0], args, single: single, wire: false)
                    XCTAssertEqual(c[10], "-", "expected error: \(line)")
                    let got = values[c[1] == "intercept" ? 1 : 0]
                    let expected = try parseNumber(c[11])
                    let unit = pow(2.0, single ? -23.0 : -52.0)
                    let bound = try parseNumber(c[13]) * unit * parseNumber(c[12])
                    XCTAssertLessThanOrEqual(abs(got - expected), bound, "O bound: \(line) got \(got)")
                    if c[14] != "-" {
                        let x = try parseNumber(c[14])
                        XCTAssertLessThanOrEqual(abs(got - x), bound + abs(x - expected), "X bound: \(line)")
                    }
                } catch let error as AstroObsError {
                    XCTAssertNotEqual(c[10], "-", "unexpected error: \(line): \(error)")
                    let parts = c[10].components(separatedBy: ":")
                    let kind: ErrorKind = parts[0] == "InvalidInput" ? .invalidInput : .noValue
                    XCTAssertEqual(error.kind, kind, line)
                    if parts.count == 2 { XCTAssertEqual(error.field, parts[1], line) }
                }
                Self.replayed.insert(c[0] + (single ? "/float" : "/double"))
                count += 1
            }
        }
        XCTAssertGreaterThan(count, 3000, "missing fixtures")
        print("fixture replay: \(count) rows, double and float")
    }

    // Given the native stream of the Rust example, when each row is replayed, then the bits of
    // the result agree, or the error has the argument position and the field of the row.
    func testNativeStream() throws {
        let source = try readLines("wasm/src/lib.rs").joined(separator: "\n")
        let registry = source.components(separatedBy: "pub const FUNCTION_NAMES:")[1]
            .components(separatedBy: "];")[0]
        let names = registry.components(separatedBy: "\"").enumerated()
            .filter { $0.offset % 2 == 1 }.map { $0.element }
        let lines = try readLines("target/swift/fixture_results.tsv")
        XCTAssertEqual(lines.last, "END \(lines.count - 1)", "native stream incomplete")
        for line in lines.dropLast() {
            let c = columns(line)
            let name = names[Int(c[2])!]
            let single = c[1] == "f32"
            let args = c[4] == "-" ? [] : c[4].components(separatedBy: ",")
                .map { Double(bitPattern: UInt64($0, radix: 16)!) }
            let status = Int32(c[6])!
            do {
                let values = try call(name, args, single: single, wire: true)
                XCTAssertEqual(status, 0, "expected native error: \(line)")
                let bits = c[5].components(separatedBy: ",")
                XCTAssertEqual(values.count, bits.count, line)
                for (value, text) in zip(values, bits) {
                    XCTAssertEqual(value.bitPattern, UInt64(text, radix: 16), "native bits: \(line)")
                }
            } catch let error as AstroObsError {
                XCTAssertNotEqual(status, 0, "unexpected native error: \(line)")
                XCTAssertEqual(error.argument, Int(status) / 256 - 1, "native argument: \(line)")
                XCTAssertEqual(error.field.isEmpty ? "-" : error.field, c[7], "native field: \(line)")
            }
            Self.replayed.insert(name + (single ? "/float" : "/double"))
        }
        print("native replay: \(lines.count - 1) rows")
    }

    // Given the airmass formula table, when each row is replayed, then double agrees to 1e-12
    // and float agrees to 1e-4, as in the Java test.
    func testAirmassFormulas() throws {
        var rows = 0
        for line in try readLines("tests/data/airmass_formulas.tsv") where !line.hasPrefix("#") {
            let p = columns(line)
            let z = try parseNumber(p[1]) * Double.pi / 180.0
            let want = try parseNumber(p[2])
            let got = try call(p[0], [z], single: false, wire: false)[0]
            XCTAssertLessThanOrEqual(abs(got - want), 1e-12 * max(abs(want), 1.0), line)
            let single = try call(p[0], [z], single: true, wire: false)[0]
            XCTAssertLessThanOrEqual(abs(single - want), 1e-4 * max(abs(want), 1.0), "float \(line)")
            Self.replayed.insert(p[0] + "/double")
            rows += 1
        }
        XCTAssertGreaterThan(rows, 0, "no rows")
        print("air mass formulas: \(rows) rows, double and float")
    }

    // Given the uncertain reference table, when each row is replayed, then the gradient agrees
    // to 1e-9 and the value equals the plain call to the bit.
    func testUncertainReference() throws {
        var rows = 0
        for line in try readLines("tests/data/uncertain_reference.tsv")
        where !line.hasPrefix("#") && !line.isEmpty {
            let c = columns(line)
            let n = Int(c[1])!
            let v = try (0..<n).map { try parseNumber(c[2 + $0]) }
            let want = try (0..<n).map { try parseNumber(c[10 + $0]) }
            let tiny = want.map { abs($0) }.max()! * 1e-14 + 1e-30
            guard let result = try callPropagate(c[0], v) else {
                throw ReplayFault.message("no propagate wrapper: \(c[0])")
            }
            for i in 0..<n {
                XCTAssertLessThanOrEqual(
                    abs(result.gradient[i] - want[i]), 1e-9 * abs(want[i]) + tiny,
                    "\(c[0]) gradient \(i)")
            }
            XCTAssertEqual(result.stdDev, 0.0, "\(c[0]): exact inputs give a zero deviation")
            let plain = try call(c[0], v, single: false, wire: false)[0]
            XCTAssertEqual(result.value.bitPattern, plain.bitPattern, "\(c[0]) value bits")
            Self.replayed.insert(c[0] + "/double")
            rows += 1
        }
        XCTAssertGreaterThan(rows, 0, "no rows")
        print("uncertain replay: \(rows) rows, gradient and value bits")
    }

    // Given the replay above, when it ends, then each function with no data is named.
    func testZZNameFunctionsWithNoReplayData() {
        let called = Set(Self.replayed.map { String($0.split(separator: "/")[0]) })
        for name in wrappedFunctionNames where !called.contains(name) {
            print("no replay data: \(camelCase(name)): the Java tests replay no table for it")
        }
        XCTAssertFalse(called.isEmpty, "the replay tests ran no row")
    }
}
