import CRiceMathAstroObs

/// A description of one settings key.
public struct KeyInfo: Sendable, Equatable {
    /// True for a key with a name, false for a number key.
    public let isNamed: Bool
    /// The name of the key.
    public let key: String
    /// The default number of a number key.
    public let defaultValue: Double
    /// The smallest allowed number.
    public let min: Double
    /// The largest allowed number.
    public let max: Double
    /// The default name of a named key.
    public let defaultName: String
    /// The unit of the key.
    public let unit: String
    /// The source of the default value.
    public let citation: String
    /// The place in the source.
    public let locator: String
    /// A short text about the key.
    public let text: String
}

/// The settings of the library: numbers and names that some calls read.
public struct Settings: Sendable {
    private var words: [UInt64]

    /// Make settings that hold the default value of each key.
    public init() throws {
        let size = rm_astroobs_settings_size()
        guard rm_astroobs_settings_align() <= MemoryLayout<UInt64>.alignment else {
            throw AstroObsError(
                kind: .invalidInput, field: "settings", reason: "alignment is not supported")
        }
        words = [UInt64](repeating: 0, count: (size + 7) / 8)
        var detail = rm_astroobs_error_detail()
        let code = words.withUnsafeMutableBytes { raw in
            rm_astroobs_settings_default(
                raw.bindMemory(to: UInt8.self).baseAddress, &detail)
        }
        try check(code, detail)
    }

    /// The count of keys.
    public static var keyCount: Int { rm_astroobs_settings_key_count() }

    func withPointer(_ body: (UnsafePointer<UInt8>) -> Int32) -> Int32 {
        words.withUnsafeBytes { raw in
            body(raw.bindMemory(to: UInt8.self).baseAddress!)
        }
    }

    private mutating func withMutablePointer(_ body: (UnsafeMutablePointer<UInt8>) -> Int32) -> Int32 {
        words.withUnsafeMutableBytes { raw in
            body(raw.bindMemory(to: UInt8.self).baseAddress!)
        }
    }

    /// Read the number of a key.
    public func value(of key: String) throws -> Double {
        var out = 0.0
        var detail = rm_astroobs_error_detail()
        let code = withPointer { rm_astroobs_settings_get($0, key, &out, &detail) }
        try check(code, detail)
        return out
    }

    /// Set the number of a key.
    public mutating func set(_ key: String, to value: Double) throws {
        var detail = rm_astroobs_error_detail()
        let code = withMutablePointer { rm_astroobs_settings_set($0, key, value, &detail) }
        try check(code, detail)
    }

    /// Set the name of a named key, for example a curve name.
    public mutating func setName(_ key: String, to name: String) throws {
        var detail = rm_astroobs_error_detail()
        let code = withMutablePointer { rm_astroobs_settings_set_named($0, key, name, &detail) }
        try check(code, detail)
    }

    /// Read the name of a named key.
    public func name(of key: String) throws -> String {
        try text(capacity: 256) { pointer, buffer, capacity, length, detail in
            rm_astroobs_settings_get_named(pointer, key, buffer, capacity, length, &detail)
        }
    }

    /// Apply settings text in YAML form; return the count of keys that were set.
    @discardableResult
    public mutating func applyYaml(_ text: String) throws -> Int {
        var count = 0
        var detail = rm_astroobs_error_detail()
        let code = withMutablePointer { rm_astroobs_settings_apply_yaml($0, text, &count, &detail) }
        try check(code, detail)
        return count
    }

    /// Apply settings text in environment form; return the count of keys that were set.
    @discardableResult
    public mutating func applyEnvironmentText(_ text: String) throws -> Int {
        var count = 0
        var detail = rm_astroobs_error_detail()
        let code = withMutablePointer {
            rm_astroobs_settings_apply_env_text($0, text, &count, &detail)
        }
        try check(code, detail)
        return count
    }

    /// Apply one environment variable; return true when the library knows its name.
    @discardableResult
    public mutating func applyEnvironmentVariable(name: String, value: String) throws -> Bool {
        var applied: Int32 = 0
        var detail = rm_astroobs_error_detail()
        let code = withMutablePointer {
            rm_astroobs_settings_apply_env_var($0, name, value, &applied, &detail)
        }
        try check(code, detail)
        return applied != 0
    }

    /// Write the settings as YAML text.
    public func yaml() throws -> String {
        try text(capacity: 4096) { pointer, buffer, capacity, length, detail in
            rm_astroobs_settings_write_yaml(pointer, buffer, capacity, length, &detail)
        }
    }

    /// Return the fingerprint of the settings.
    public func fingerprint() throws -> UInt64 {
        var out: UInt64 = 0
        var detail = rm_astroobs_error_detail()
        let code = withPointer { rm_astroobs_settings_fingerprint($0, &out, &detail) }
        try check(code, detail)
        return out
    }

    /// Check the settings and throw an error when they are not valid.
    public func validate() throws {
        var detail = rm_astroobs_error_detail()
        let code = withPointer { rm_astroobs_settings_validate($0, &detail) }
        try check(code, detail)
    }

    /// Describe the key at a position, from 0 to `keyCount - 1`.
    public static func keyInfo(at index: Int) throws -> KeyInfo {
        var out = rm_astroobs_key_info()
        var detail = rm_astroobs_error_detail()
        let code = rm_astroobs_settings_info(index, &out, &detail)
        try check(code, detail)
        return KeyInfo(
            isNamed: out.kind == 1, key: textOf(out.key), defaultValue: out.default_value,
            min: out.min, max: out.max, defaultName: textOf(out.default_name),
            unit: textOf(out.unit), citation: textOf(out.citation),
            locator: textOf(out.locator), text: textOf(out.text))
    }

    private func text(
        capacity start: Int,
        _ call: (
            UnsafePointer<UInt8>, UnsafeMutablePointer<CChar>, Int, UnsafeMutablePointer<Int>,
            inout rm_astroobs_error_detail
        ) -> Int32
    ) throws -> String {
        var capacity = start
        while true {
            var buffer = [CChar](repeating: 0, count: capacity)
            var length = 0
            var detail = rm_astroobs_error_detail()
            let code = withPointer { pointer in
                call(pointer, &buffer, capacity, &length, &detail)
            }
            if code == 0 {
                let bytes = buffer.prefix(length).map { UInt8(bitPattern: $0) }
                return String(decoding: bytes, as: UTF8.self)
            }
            let needed = detail.set & UInt32(RM_ASTROOBS_DETAIL_EXPECTED) != 0
                ? Int(detail.expected) : 0
            if needed <= capacity { throw AstroObsError(code: code, detail: detail) }
            capacity = needed
        }
    }
}
