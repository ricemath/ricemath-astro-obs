import Foundation
import XCTest

import RiceMathAstroObs

final class BehaviourTests: XCTestCase {
    // Given a bad input, when the call runs, then the error has the kind and the field.
    func testErrorsHaveKindAndField() {
        XCTAssertThrowsError(try airmassPlaneParallel(zenith: -1.0)) { error in
            guard let error = error as? AstroObsError else { return XCTFail("wrong error type") }
            XCTAssertEqual(error.kind, .invalidInput)
            XCTAssertEqual(error.field, "zenith")
            XCTAssertEqual(error.argument, 0)
            XCTAssertFalse(error.reason.isEmpty)
            XCTAssertEqual(error.kind.name, "invalid_input")
        }
        XCTAssertThrowsError(try airmassPlaneParallel(zenith: Float(-1.0))) { error in
            XCTAssertEqual((error as? AstroObsError)?.kind, .invalidInput)
        }
    }

    // Given a negative standard deviation, when the call runs, then the field is std_dev.
    func testNegativeStdDevIsRejected() {
        XCTAssertThrowsError(
            try airmassPlaneParallel(zenith: Measured(value: 1.0, stdDev: -1.0))
        ) { error in
            XCTAssertEqual((error as? AstroObsError)?.field, "std_dev")
        }
    }

    // Given measured inputs, when the call runs, then the result has a value and a deviation.
    func testMeasuredResult() throws {
        let measured = try airmassPlaneParallel(zenith: Measured(value: 0.5, stdDev: 0.01))
        XCTAssertEqual(measured.note, .none)
        XCTAssertGreaterThan(measured.value, 1.0)
        XCTAssertGreaterThan(measured.stdDev, 0.0)
        let single = try airmassPlaneParallel(zenith: MeasuredF32(value: 0.5, stdDev: 0.01))
        XCTAssertEqual(Double(single.value), measured.value, accuracy: 1e-4)
        XCTAssertEqual(try airmassPlaneParallel(zenith: 0.0), 1.0, accuracy: 1e-12)
    }

    // Given a propagate call with a wrong count, when it runs, then it throws before the C call.
    func testPropagateChecksCounts() throws {
        XCTAssertThrowsError(try airmassPlaneParallelPropagate(values: [0.5, 0.1], stdDevs: [0.0]))
        let result = try airmassPlaneParallelPropagate(values: [0.5], stdDevs: [0.01])
        XCTAssertEqual(result.gradient.count, 1)
        XCTAssertGreaterThan(result.stdDev, 0.0)
    }

    // Given settings, when a key is set, then the value and the fingerprint change.
    func testSettingsRoundTrip() throws {
        var settings = try Settings()
        let before = try settings.fingerprint()
        try settings.set("dawes_coefficient", to: 120.0)
        XCTAssertEqual(try settings.value(of: "dawes_coefficient"), 120.0)
        XCTAssertNotEqual(try settings.fingerprint(), before)
        XCTAssertTrue(try settings.yaml().contains("dawes_coefficient"))
        try settings.validate()
        XCTAssertThrowsError(try settings.value(of: "no_such_key"))
        XCTAssertGreaterThan(Settings.keyCount, 0)
        XCTAssertFalse(try Settings.keyInfo(at: 0).key.isEmpty)
        XCTAssertFalse(libraryVersion().isEmpty)
        let plain = try dawesLimit(settings: try Settings(), aperture: 100.0)
        let changed = try dawesLimit(settings: settings, aperture: 100.0)
        XCTAssertNotEqual(plain, changed)
    }

    // Given four threads, when each calls the library, then every result is correct.
    func testFourThreads() {
        let box = ThreadBox()
        let group = DispatchGroup()
        for worker in 0..<4 {
            group.enter()
            let thread = Thread {
                var good = true
                for step in 0..<2000 {
                    let zenith = Double(step % 100) / 100.0
                    guard let a = try? airmassPlaneParallel(zenith: zenith),
                        let b = try? airmassSpherical(zenith: zenith, radiusRatio: 0.001)
                    else {
                        good = false
                        break
                    }
                    if a < 1.0 || b < 1.0 { good = false }
                    if (try? airmassPlaneParallel(zenith: -1.0)) != nil { good = false }
                }
                box.record(worker: worker, good: good)
                group.leave()
            }
            thread.start()
        }
        group.wait()
        XCTAssertEqual(box.results, [true, true, true, true])
    }
}

final class ThreadBox: @unchecked Sendable {
    private let lock = NSLock()
    private var values = [Bool](repeating: false, count: 4)

    func record(worker: Int, good: Bool) {
        lock.lock()
        values[worker] = good
        lock.unlock()
    }

    var results: [Bool] {
        lock.lock()
        defer { lock.unlock() }
        return values
    }
}
