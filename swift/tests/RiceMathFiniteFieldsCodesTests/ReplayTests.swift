import Foundation
import XCTest
import RiceMathFiniteFieldsCodes

enum ReplayFailure: Error { case badData(String) }

func repositoryRoot() throws -> URL {
    guard let path = ProcessInfo.processInfo.environment["RICEMATH_SWIFT_ROOT"], !path.isEmpty else {
        throw ReplayFailure.badData("RICEMATH_SWIFT_ROOT is required")
    }
    return URL(fileURLWithPath: path)
}

struct NativeArguments {
    let slots: [UInt64]
    var offset = 0
    var remaining: Int { slots.count - offset }
    mutating func raw() throws -> UInt64 {
        guard offset < slots.count else { throw ReplayFailure.badData("short slots") }
        defer { offset += 1 }
        return slots[offset]
    }
    mutating func number() throws -> UInt64 {
        let value = Double(bitPattern: try raw())
        if value < 0, let signed = Int64(exactly: value) { return UInt64(bitPattern: signed) }
        guard let integer = UInt64(exactly: value) else { throw ReplayFailure.badData("noninteger transport") }
        return integer
    }
    mutating func array(_ count: Int, raw: Bool) throws -> [UInt64] {
        guard count >= 0 && count <= remaining else { throw ReplayFailure.badData("array slots") }
        return try (0..<count).map { _ in try raw ? self.raw() : number() }
    }
    mutating func array(_ count: UInt64, raw: Bool) throws -> [UInt64] {
        guard let size = Int(exactly: count) else { throw ReplayFailure.badData("array length") }
        return try array(size, raw: raw)
    }
}

final class ReplayTests: XCTestCase {
    func bits(_ result: RiceMathFiniteFieldsCodes.Result, _ name: String) -> [UInt64] {
        var values: [UInt64]
        var raw = 0
        switch result {
        case let .unsigned(x):
            values = [x]
            if ["bch_generator", "bch_encode", "cyclic_encode", "hamming_encode", "extended_hamming_encode", "order_of_x", "griesmer_length", "count_primitive", "rm_encode"].contains(name) { raw = 1 }
        case let .words(x): values = x.map(UInt64.init)
        case let .symbols(x): values = x.map(UInt64.init)
        case let .bytes(x): values = x.map(UInt64.init)
        case let .counts(x): values = x; raw = x.count
        case let .binary(x): values = [x.codeword, x.message, UInt64(x.errors)]; raw = 2
        case let .wide(x): values = [x.hi, x.lo]; raw = 2
        case let .signedWide(x): values = [UInt64(bitPattern: x.hi), x.lo]; raw = 2
        case let .factors(x): values = x.flatMap { [UInt64($0.multiplicity), UInt64($0.coefficients.count)] + $0.coefficients.map(UInt64.init) }
        case let .division(x): values = [UInt64(x.quotient.count)] + (x.quotient + x.remainder).map(UInt64.init)
        case let .degree(x): values = [UInt64(x.value), x.found ? 1 : 0]
        case let .decodedWords(x): values = [UInt64(x.errors)] + x.symbols.map(UInt64.init)
        case let .decoded(x): values = [UInt64(x.errors)] + x.symbols.map(UInt64.init)
        case let .decodedBytes(x): values = [UInt64(x.errors)] + x.bytes.map(UInt64.init)
        case let .generators(x): values = [x.g1, x.g2]; raw = 2
        case .tables: preconditionFailure("tables have no native transport")
        }
        return values.enumerated().map { $0.offset < raw ? $0.element : Double($0.element).bitPattern }
    }

    func testNativeReplay() throws {
        let root = try repositoryRoot()
        let text = try String(contentsOf: root.appendingPathComponent("target/swift/fixture_results.tsv"), encoding: .utf8)
        var count = 0
        var seen = Set<Int>()
        var names = Set<String>()
        var ended = false
        for line in text.split(separator: "\n") {
            XCTAssertFalse(ended, "rows after END")
            if line.hasPrefix("END ") {
                XCTAssertEqual(Int(line.dropFirst(4)), count)
                ended = true
                continue
            }
            let c = line.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
            guard c.count >= 7, let number = Int(c[1]), let status = Int32(c[5]) else { throw ReplayFailure.badData(String(line)) }
            let slots = try hexSlots(c[3])
            let expected = try hexSlots(c[4])
            let request = try nativeRequest(number, slots)
            let name = String(describing: request).split(separator: "(")[0]
            // The transport name is independent of the Swift spelling.
            let nativeName = Self.nativeNames[number]
            do {
                let result = try FiniteFieldsCodes.run(request)
                XCTAssertEqual(status, 0, String(line))
                XCTAssertEqual(bits(result, nativeName), expected, String(line))
            } catch let error as RiceMathError {
                XCTAssertEqual(error.code, status, String(line))
                XCTAssertEqual(error.field, c[6] == "-" ? "" : c[6], String(line))
            }
            names.insert(String(name)); seen.insert(number); count += 1
        }
        XCTAssertTrue(ended, "missing END")
        XCTAssertGreaterThan(count, 0)
        XCTAssertEqual(seen, Set(Self.nativeNames.indices))
        print("Swift native replay: \(count) rows, exact bits")
        try reportWithoutReplay(names)
    }

    func hexSlots(_ text: String) throws -> [UInt64] {
        if text == "-" { return [] }
        return try text.split(separator: ",").map {
            guard let value = UInt64($0, radix: 16) else { throw ReplayFailure.badData(text) }
            return value
        }
    }

    func reportWithoutReplay(_ native: Set<String>) throws {
        let root = try repositoryRoot()
        let text = try String(contentsOf: root.appendingPathComponent("swift/Sources/RiceMathFiniteFieldsCodes/Request.swift"), encoding: .utf8)
        let extra: Set<String> = ["gf2mAdd", "gf2mMul", "gf2mPow", "gf2mInv", "gf2mFillTables", "gf2mMulTables", "rs2mGenerator", "rs2mEncode", "rs2mSyndromes", "rs2mDecode", "rs2mEncodeBytes", "rs2mSyndromesBytes", "rs2mDecodeBytes", "ntt", "intt", "convolveMod"]
        for line in text.split(separator: "\n") where line.trimmingCharacters(in: .whitespaces).hasPrefix("case ") {
            let name = String(line.trimmingCharacters(in: .whitespaces).dropFirst(5).split(separator: "(")[0])
            if !native.contains(name) && !extra.contains(name) { print("No replay data: \(name): the Java replay sources have no rows; checked by properties") }
        }
        print("No replay data: version, errorKind, errorKindName: metadata, checked by error tests")
    }
}
