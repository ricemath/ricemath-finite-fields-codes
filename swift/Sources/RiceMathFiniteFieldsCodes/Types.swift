import CRiceMathFiniteFieldsCodes

public enum ErrorKind: Int32, Sendable {
    case invalidInput = 1, bufferTooSmall, noInverse, noValue, overflow
    case decodingFailure, nullPointer, panic, unknownError
}

public struct RiceMathError: Error, Sendable, CustomStringConvertible {
    public let code: Int32
    public var kind: ErrorKind { ErrorKind(rawValue: code & 255) ?? .unknownError }
    public var parameter: Int32 { code >> 8 }
    public let field: String
    public let reason: String
    public let expected: UInt64?
    public let found: UInt64?
    public let index: UInt64?
    public var description: String { "\(kind): \(field): \(reason)" }
}

public struct BinaryDecoded: Sendable, Equatable {
    public let codeword: UInt64
    public let message: UInt64
    public let errors: UInt32
}
public struct Unsigned128: Sendable, Equatable {
    public let hi: UInt64
    public let lo: UInt64
}
public struct Signed128: Sendable, Equatable {
    public let hi: Int64
    public let lo: UInt64
}
public struct Factor: Sendable, Equatable {
    public let multiplicity: UInt32
    public let coefficients: [UInt32]
}
public struct DivRem: Sendable, Equatable {
    public let quotient: [UInt32]
    public let remainder: [UInt32]
}
public struct Degree: Sendable, Equatable {
    public let value: Int
    public let found: Bool
}
public struct DecodedSymbols: Sendable, Equatable {
    public let symbols: [UInt16]
    public let errors: Int
}
public struct DecodedWords: Sendable, Equatable {
    public let symbols: [UInt32]
    public let errors: Int
}
public struct DecodedBytes: Sendable, Equatable {
    public let bytes: [UInt8]
    public let errors: Int
}
public struct Tables: Sendable, Equatable {
    public let exp: [UInt16]
    public let log: [UInt16]
}
public struct QrGenerators: Sendable, Equatable {
    public let g1: UInt64
    public let g2: UInt64
}

public enum Result: Sendable, Equatable {
    case unsigned(UInt64), words([UInt32]), symbols([UInt16]), bytes([UInt8]), counts([UInt64])
    case binary(BinaryDecoded), wide(Unsigned128), signedWide(Signed128), factors([Factor])
    case division(DivRem), degree(Degree), decoded(DecodedSymbols), decodedWords(DecodedWords)
    case decodedBytes(DecodedBytes), tables(Tables), generators(QrGenerators)
}

public enum FiniteFieldsCodes {
    public static var version: String { String(cString: rm_finitefieldscodes_version()) }
    public static func errorKind(_ code: Int32) -> ErrorKind {
        ErrorKind(rawValue: rm_finitefieldscodes_error_kind(code)) ?? .unknownError
    }
    public static func errorKindName(_ code: Int32) -> String {
        String(cString: rm_finitefieldscodes_error_kind_name(code))
    }
    static func check(_ code: Int32, _ detail: RmFinitefieldscodesErrorDetail) throws {
        guard code != 0 else { return }
        var detail = detail
        let field = withUnsafeBytes(of: &detail.field) { bytes in
            String(decoding: bytes.prefix { $0 != 0 }, as: UTF8.self)
        }
        let reason = withUnsafeBytes(of: &detail.reason) { bytes in
            String(decoding: bytes.prefix { $0 != 0 }, as: UTF8.self)
        }
        throw RiceMathError(code: code, field: field, reason: reason,
            expected: detail.set & 1 != 0 ? detail.expected : nil,
            found: detail.set & 2 != 0 ? detail.found : nil,
            index: detail.set & 4 != 0 ? detail.index : nil)
    }
    static func convolutionCapacity(_ a: Int, _ b: Int) -> Int {
        var size = 1
        while size < a + b - 1 { size *= 2 }
        return size
    }
    static func validateSize(_ value: Int, _ field: String) throws {
        guard value >= 0 && value <= 1_048_576 else {
            throw RiceMathError(code: 1, field: field, reason: "size must be in 0...1048576", expected: nil, found: nil, index: nil)
        }
    }
    /// Exact conversion only. Fractional and out-of-range floating inputs are errors.
    public static func isPrime(_ n: Double) throws -> Bool {
        guard let value = UInt32(exactly: n) else {
            throw RiceMathError(code: 257, field: "n", reason: "must be an exact UInt32", expected: nil, found: nil, index: nil)
        }
        return try run(.isPrime(n: value)) == .unsigned(1)
    }
    public static func isPrime(_ n: Float) throws -> Bool { try isPrime(Double(n)) }
}
