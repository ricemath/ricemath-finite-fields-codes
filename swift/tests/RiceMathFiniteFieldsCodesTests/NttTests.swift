import Foundation
import XCTest
import RiceMathFiniteFieldsCodes

final class NttTests: XCTestCase {
    func testReplay() throws {
        let root = try repositoryRoot()
        let text = try String(contentsOf: root.appendingPathComponent("tests/data/ntt.tsv"), encoding: .utf8)
        var count = 0
        for row in text.split(separator: "\n") where !row.hasPrefix("#") && !row.hasPrefix("function") {
            let c = row.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
            guard c.count == 6 else { throw ReplayFailure.badData(String(row)) }
            let pairs = c[2].split(separator: ";").map { $0.split(separator: "=", maxSplits: 1).map(String.init) }
            let args = Dictionary(uniqueKeysWithValues: pairs.map { ($0[0], $0[1]) })
            guard let field = UInt32(args["p"] ?? "") else { throw ReplayFailure.badData(String(row)) }
            let list: (String) throws -> [UInt32] = { key in
                guard let text = args[key] else { throw ReplayFailure.badData(key) }
                return try text.dropFirst().dropLast().split(separator: ",").map {
                    guard let x = UInt32($0) else { throw ReplayFailure.badData(text) }
                    return x
                }
            }
            let request: Request
            switch c[0] {
            case "ntt::ntt": request = .ntt(field: field, data: try list("data"), root: UInt32(args["root"]!)!)
            case "ntt::intt": request = .intt(field: field, data: try list("data"), root: UInt32(args["root"]!)!)
            case "ntt::convolve_mod": request = .convolveMod(field: field, a: try list("a"), b: try list("b"))
            default: throw ReplayFailure.badData(String(row))
            }
            do {
                guard case let .words(got) = try FiniteFieldsCodes.run(request) else { throw ReplayFailure.badData("NTT result") }
                XCTAssertEqual(c[3], "-", String(row))
                XCTAssertEqual("out=[" + got.map(String.init).joined(separator: ",") + "]", c[4], String(row))
            } catch let error as RiceMathError {
                let squash: (String) -> String = { $0.lowercased().filter(\.isLetter) }
                XCTAssertNotEqual(c[3], "-", String(row))
                XCTAssertEqual(squash(String(describing: error.kind)), squash(c[3].components(separatedBy: ":")[0]), String(row))
            }
            count += 1
        }
        XCTAssertGreaterThan(count, 0)
        print("Swift NTT replay: \(count) rows, exact integers")
    }

    func testRootAndCyclicProduct() throws {
        guard case let .unsigned(root) = try FiniteFieldsCodes.run(.nttRoot(field: 17, n: 4)) else { throw ReplayFailure.badData("root") }
        XCTAssertEqual(root * root % 17 * root % 17 * root % 17, 1)
        XCTAssertNotEqual(root * root % 17, 1)
        XCTAssertThrowsError(try FiniteFieldsCodes.run(.nttRoot(field: 17, n: 3)))
        let a: [UInt32] = [1, 2, 3, 4], b: [UInt32] = [5, 6, 7, 8]
        var expected = [UInt32](repeating: 0, count: 4)
        for i in 0..<4 { for j in 0..<4 { expected[(i + j) % 4] = (expected[(i + j) % 4] + a[i] * b[j]) % 17 } }
        XCTAssertEqual(try FiniteFieldsCodes.run(.convolveCyclicMod(field: 17, a: a, b: b)), .words(expected))
    }
}
