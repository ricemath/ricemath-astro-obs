import CRiceMathAstroObs

/// The kind of an error that the C library reports.
public enum ErrorKind: Int32, Sendable {
    /// An input is not valid.
    case invalidInput = 1
    /// The call has no value for these inputs.
    case noValue = 2
    /// A pointer was null.
    case nullPointer = 3
    /// The library stopped on an internal fault.
    case panic = 4
    /// The kind is not known to this package.
    case unknownError = 5

    /// The name of the kind, as the C library writes it.
    public var name: String {
        String(cString: rm_astroobs_error_kind_name(rawValue))
    }
}

/// The error of a call: kind, input name, reason and the detail numbers.
public struct AstroObsError: Error, Sendable, CustomStringConvertible {
    /// The kind of the error.
    public let kind: ErrorKind
    /// The status code of the C call.
    public let code: Int32
    /// The zero-based position of the input in the C signature, or -1 when there is none.
    public let argument: Int
    /// The name of the input that the library rejected, or an empty text.
    public let field: String
    /// The reason, as text.
    public let reason: String
    /// The expected count, when the library gives one.
    public let expected: UInt64?
    /// The count that was found, when the library gives one.
    public let found: UInt64?
    /// The index of an array element, when the library gives one.
    public let index: UInt64?
    /// The expected value, when the library gives one.
    public let expectedValue: Double?
    /// The value that was found, when the library gives one.
    public let foundValue: Double?

    /// Make an error from a status code and the detail that the C call wrote.
    init(code: Int32, detail: rm_astroobs_error_detail) {
        self.code = code
        let known = rm_astroobs_error_kind(code)
        self.kind = ErrorKind(rawValue: known) ?? .unknownError
        self.argument = Int(code >> 8) - 1
        self.field = textOf(detail.field)
        self.reason = textOf(detail.reason)
        self.expected = detail.set & detailBitExpected != 0 ? detail.expected : nil
        self.found = detail.set & detailBitFound != 0 ? detail.found : nil
        self.index = detail.set & detailBitIndex != 0 ? detail.index : nil
        let hasExpected = detail.set & detailBitExpectedValue != 0
        let hasFound = detail.set & detailBitFoundValue != 0
        self.expectedValue = hasExpected ? detail.expected_value : nil
        self.foundValue = hasFound ? detail.found_value : nil
    }

    /// Make an error that the Swift layer finds before the C call.
    init(kind: ErrorKind, field: String, reason: String) {
        self.kind = kind
        self.code = kind.rawValue
        self.argument = -1
        self.field = field
        self.reason = reason
        self.expected = nil
        self.found = nil
        self.index = nil
        self.expectedValue = nil
        self.foundValue = nil
    }

    public var description: String {
        "\(kind.name): \(field): \(reason)"
    }
}

// The macros RM_ASTROOBS_DETAIL_* of the C header are not imported by Swift: same values.
let detailBitExpected: UInt32 = 1
let detailBitFound: UInt32 = 2
let detailBitIndex: UInt32 = 4
let detailBitExpectedValue: UInt32 = 8
let detailBitFoundValue: UInt32 = 16

/// Read a fixed-size C text field of a tuple as a Swift string.
func textOf<T>(_ field: T) -> String {
    withUnsafeBytes(of: field) { raw in
        String(decoding: raw.prefix { $0 != 0 }, as: UTF8.self)
    }
}

/// Throw the error of a status code, or return when the status is 0.
func check(_ code: Int32, _ detail: rm_astroobs_error_detail) throws {
    if code != 0 {
        throw AstroObsError(code: code, detail: detail)
    }
}

/// The version text of the C library.
public func libraryVersion() -> String {
    String(cString: rm_astroobs_version())
}

/// A measured value and its standard deviation (double precision).
public struct Measured: Sendable, Equatable {
    /// The value.
    public var value: Double
    /// The standard deviation, in the unit of the value.
    public var stdDev: Double

    /// Make a measured value.
    public init(value: Double, stdDev: Double) {
        self.value = value
        self.stdDev = stdDev
    }

    var c: rm_measured { rm_measured(value: value, std_dev: stdDev) }
}

/// A measured value and its standard deviation (single precision).
public struct MeasuredF32: Sendable, Equatable {
    /// The value.
    public var value: Float
    /// The standard deviation, in the unit of the value.
    public var stdDev: Float

    /// Make a measured value.
    public init(value: Float, stdDev: Float) {
        self.value = value
        self.stdDev = stdDev
    }

    var c: rm_measured_f32 { rm_measured_f32(value: value, std_dev: stdDev) }
}

/// The note of a measured result.
public enum Note: Sendable, Equatable {
    /// The library has nothing to report.
    case none
    /// The input at this zero-based position is near a limit of the method.
    case nearLimit(input: Int)
    /// The standard deviation is not available for the input at this position.
    case unavailable(input: Int)
    /// A note code that this package does not know.
    case unknown(code: Int32)

    init(code: Int32) {
        let input = Int(code >> 8) - 1
        if code == 0 {
            self = .none
            return
        }
        switch code & 0xFF {
        case 1: self = .nearLimit(input: input)
        case 2: self = .unavailable(input: input)
        default: self = .unknown(code: code)
        }
    }
}

/// The result of a call with measured inputs (double precision).
public struct MeasuredResult: Sendable, Equatable {
    /// The value of the result.
    public let value: Double
    /// The standard deviation of the result.
    public let stdDev: Double
    /// The note code of the C library; 0 means no report.
    public let noteCode: Int32
    /// The note, as a value.
    public var note: Note { Note(code: noteCode) }
    /// The static text of the kind of the note.
    public var noteText: String { String(cString: rm_astro_obs_note_text(noteCode & 0xFF)) }

    init(_ out: rm_measured_out) {
        value = out.value
        stdDev = out.std_dev
        noteCode = out.note
    }
}

/// The result of a call with measured inputs (single precision).
public struct MeasuredResultF32: Sendable, Equatable {
    /// The value of the result.
    public let value: Float
    /// The standard deviation of the result.
    public let stdDev: Float
    /// The note code of the C library; 0 means no report.
    public let noteCode: Int32
    /// The note, as a value.
    public var note: Note { Note(code: noteCode) }
    /// The static text of the kind of the note.
    public var noteText: String { String(cString: rm_astro_obs_note_text(noteCode & 0xFF)) }

    init(_ out: rm_measured_out_f32) {
        value = out.value
        stdDev = out.std_dev
        noteCode = out.note
    }
}

/// The result of a propagate call: value, standard deviation, note and the gradient.
public struct PropagateResult: Sendable, Equatable {
    /// The value of the result.
    public let value: Double
    /// The standard deviation of the result.
    public let stdDev: Double
    /// The note code of the C library; 0 means no report.
    public let noteCode: Int32
    /// The partial derivative of the result for each measured input.
    public let gradient: [Double]
    /// The note, as a value.
    public var note: Note { Note(code: noteCode) }

    init(value: Double, stdDev: Double, noteCode: Int32, gradient: [Double]) {
        self.value = value
        self.stdDev = stdDev
        self.noteCode = noteCode
        self.gradient = gradient
    }
}

/// A least-squares line in double precision.
public struct LineFit: Sendable, Equatable {
    /// The slope of the line.
    public let slope: Double
    /// The intercept of the line.
    public let intercept: Double
}

/// A least-squares line in single precision.
public struct LineFitF32: Sendable, Equatable {
    /// The slope of the line.
    public let slope: Float
    /// The intercept of the line.
    public let intercept: Float
}
