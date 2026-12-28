import Foundation
import XCTest
import RiceMathFiniteFieldsCodes

final class Gf2mTests: XCTestCase {
    func testReplay() throws {
        let root = try repositoryRoot()
        let text = try String(contentsOf: root.appendingPathComponent("tests/data/rs_gf2m.tsv"), encoding: .utf8)
        var count = 0
        for row in text.split(separator: "\n") where !row.hasPrefix("#") && !row.hasPrefix("kind") {
            let c = row.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
            guard c.count == 9, let m = Int(c[1]), let poly = UInt32(c[2]), let fr = Int(c[3]), let n = Int(c[4]), let k = Int(c[5]) else { throw ReplayFailure.badData(String(row)) }
            let list: (String) throws -> [UInt16] = { value in
                if value == "-" { return [] }
                return try value.split(separator: ",").map {
                    guard let x = UInt16($0) else { throw ReplayFailure.badData(value) }
                    return x
                }
            }
            let a = try list(c[6])
            let a0 = a.first ?? 0
            var request: Request
            switch c[0] {
            case "mul":
                guard let b = UInt16(c[7]) else { throw ReplayFailure.badData(String(row)) }
                request = .gf2mMul(m: m, polynomial: poly, a: a0, b: b)
                XCTAssertEqual(try FiniteFieldsCodes.run(.gf2mAdd(m: m, polynomial: poly, a: a0, b: b)), .unsigned(UInt64(a0 ^ b)), String(row))
                guard case let .tables(t) = try FiniteFieldsCodes.run(.gf2mFillTables(m: m, polynomial: poly)) else { throw ReplayFailure.badData("tables") }
                XCTAssertEqual(try FiniteFieldsCodes.run(.gf2mMulTables(m: m, polynomial: poly, exp: t.exp, log: t.log, a: a0, b: b)), .unsigned(UInt64(c[8])!), String(row))
            case "inv": request = .gf2mInv(m: m, polynomial: poly, a: a0)
            case "pow": request = .gf2mPow(m: m, polynomial: poly, a: a0, e: UInt64(c[7])!)
            case "gen": request = .rs2mGenerator(m: m, polynomial: poly, parity: n - k, firstRoot: fr)
            case "enc": request = .rs2mEncode(m: m, polynomial: poly, n: n, k: k, firstRoot: fr, message: a)
            case "syn": request = .rs2mSyndromes(m: m, polynomial: poly, n: n, k: k, firstRoot: fr, word: a)
            case "dec": request = .rs2mDecode(m: m, polynomial: poly, n: n, k: k, firstRoot: fr, word: a, erasures: try list(c[7]).map(Int.init))
            case "prim": request = .gf2mMul(m: m, polynomial: poly, a: 1, b: 1)
            default: throw ReplayFailure.badData(String(row))
            }
            let shouldFail = c[8] == "FAIL" || (c[0] == "prim" && c[8] == "0")
            do {
                let got = try FiniteFieldsCodes.run(request)
                XCTAssertFalse(shouldFail, String(row))
                XCTAssertEqual(try symbols(got), c[0] == "prim" ? [1] : try list(c[8]), String(row))
                if m == 8 {
                    let bytes = a.map(UInt8.init)
                    var byteRequest: Request?
                    switch c[0] {
                    case "enc": byteRequest = .rs2mEncodeBytes(m: m, polynomial: poly, n: n, k: k, firstRoot: fr, message: bytes)
                    case "syn": byteRequest = .rs2mSyndromesBytes(m: m, polynomial: poly, n: n, k: k, firstRoot: fr, word: bytes)
                    case "dec": byteRequest = .rs2mDecodeBytes(m: m, polynomial: poly, n: n, k: k, firstRoot: fr, word: bytes, erasures: try list(c[7]).map(Int.init))
                    default: break
                    }
                    if let byteRequest { XCTAssertEqual(try symbols(FiniteFieldsCodes.run(byteRequest)), try list(c[8]), String(row)) }
                }
            } catch let error as RiceMathError {
                XCTAssertTrue(shouldFail, "\(row): \(error)")
                XCTAssertNotEqual(error.code, 0)
                XCTAssertFalse(error.reason.isEmpty)
            }
            count += 1
        }
        XCTAssertGreaterThan(count, 1000)
        print("Swift GF(2^m) replay: \(count) rows, exact integers")
    }

    func symbols(_ value: RiceMathFiniteFieldsCodes.Result) throws -> [UInt16] {
        switch value {
        case let .unsigned(x): return [UInt16(x)]
        case let .symbols(x): return x
        case let .bytes(x): return x.map(UInt16.init)
        case let .decoded(x): return x.symbols
        case let .decodedBytes(x): return x.bytes.map(UInt16.init)
        default: throw ReplayFailure.badData("unexpected result")
        }
    }
}
