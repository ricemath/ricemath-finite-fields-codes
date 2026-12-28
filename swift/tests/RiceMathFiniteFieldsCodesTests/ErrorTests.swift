import Foundation
import XCTest
import RiceMathFiniteFieldsCodes

final class ErrorTests: XCTestCase {
    func testErrorsAndFloatingInputs() throws {
        let invalid: [Request] = [
            .gf2mInv(m: 4, polynomial: 0x13, a: 0), .gf2mAdd(m: 0, polynomial: 0x13, a: 1, b: 1),
            .gf2mFillTables(m: 17, polynomial: 0x13), .rs2mGenerator(m: 4, polynomial: 0x13, parity: 15, firstRoot: 0),
            .rs2mEncode(m: 4, polynomial: 0x13, n: 15, k: 11, firstRoot: 0, message: [0, 0, 0]),
            .rs2mSyndromes(m: 4, polynomial: 0x13, n: 11, k: 15, firstRoot: 0, word: [UInt16](repeating: 0, count: 11)),
            .rs2mDecode(m: 4, polynomial: 0x13, n: 15, k: 11, firstRoot: 0, word: [UInt16](repeating: 0, count: 15), erasures: [99]),
            .rs2mEncodeBytes(m: 4, polynomial: 0x13, n: 15, k: 11, firstRoot: 0, message: [UInt8](repeating: 0, count: 11)),
            .gf2mMulTables(m: 4, polynomial: 0x13, exp: [0, 0], log: [0, 0], a: 1, b: 1),
            .nttRoot(field: 17, n: -1)
        ]
        for request in invalid {
            XCTAssertThrowsError(try FiniteFieldsCodes.run(request)) { error in
                guard let error = error as? RiceMathError else { return XCTFail("wrong error type") }
                XCTAssertNotEqual(error.code, 0)
                XCTAssertFalse(error.reason.isEmpty)
                XCTAssertEqual(FiniteFieldsCodes.errorKind(error.code), error.kind)
                XCTAssertFalse(FiniteFieldsCodes.errorKindName(error.code).isEmpty)
            }
        }
        XCTAssertFalse(FiniteFieldsCodes.version.isEmpty)
        XCTAssertTrue(try FiniteFieldsCodes.isPrime(Double(17)))
        XCTAssertTrue(try FiniteFieldsCodes.isPrime(Float(17)))
        for value in [Double.nan, .infinity, -.infinity, -1, 1.5, 4_294_967_296] {
            XCTAssertThrowsError(try FiniteFieldsCodes.isPrime(value))
        }
        do {
            _ = try FiniteFieldsCodes.run(.hammingEncode(r: 7, message: 1))
            XCTFail("accepted invalid input")
        } catch let error as RiceMathError {
            XCTAssertEqual(error.kind, .invalidInput)
            XCTAssertEqual(error.parameter, 1)
            XCTAssertEqual(error.field, "r")
            XCTAssertTrue(error.description.contains(error.reason))
        }
        XCTAssertEqual(try FiniteFieldsCodes.run(.hammingEncode(r: 3, message: 5)), .unsigned(45))
    }

    func testFourThreads() throws {
        // Each worker owns all request arrays and receives its own diagnostic and result.
        let queue = OperationQueue()
        queue.maxConcurrentOperationCount = 4
        let done = expectation(description: "four independent workers")
        done.expectedFulfillmentCount = 4
        for _ in 0..<4 {
            queue.addOperation {
                defer { done.fulfill() }
                do {
                    for _ in 0..<40 {
                        let result = try FiniteFieldsCodes.run(.hammingEncode(r: 3, message: 5))
                        XCTAssertEqual(result, .unsigned(45))
                        XCTAssertThrowsError(try FiniteFieldsCodes.run(.hammingEncode(r: 7, message: 1)))
                    }
                } catch {
                    XCTFail("worker failed: \(error)")
                }
            }
        }
        wait(for: [done], timeout: 10)
        queue.waitUntilAllOperationsAreFinished()
    }
}
