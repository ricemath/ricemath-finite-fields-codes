import Foundation
import XCTest
@testable import RiceMathFiniteFieldsCodes

final class CoverageTests: XCTestCase {
    func uncovered(_ header: String, _ wrapper: String, _ omissions: String) throws -> [String] {
        let pattern = #"\b(rm_finitefieldscodes_\w+)\s*\("#
        let regex = try NSRegularExpression(pattern: pattern)
        let names = regex.matches(in: header, range: NSRange(header.startIndex..., in: header)).map {
            String(header[Range($0.range(at: 1), in: header)!])
        }
        XCTAssertFalse(names.isEmpty, "No C functions found")
        let omitted = Set(omissions.split(separator: "\n").compactMap { line -> String? in
            let cells = line.split(separator: "\t", omittingEmptySubsequences: false)
            guard cells.count == 2, !cells[1].trimmingCharacters(in: .whitespaces).isEmpty else { return nil }
            return String(cells[0])
        })
        return names.filter { !wrapper.contains($0 + "(") && !omitted.contains($0) }
    }

    func testHeaderCoverage() throws {
        let root = try repositoryRoot()
        let header = try String(contentsOf: root.appendingPathComponent("capi/include/ricemath_finitefieldscodes.h"), encoding: .utf8)
        let source = root.appendingPathComponent("swift/Sources/RiceMathFiniteFieldsCodes")
        let wrapper = try FileManager.default.contentsOfDirectory(at: source, includingPropertiesForKeys: nil)
            .filter { $0.pathExtension == "swift" }
            .map { try String(contentsOf: $0, encoding: .utf8) }.joined(separator: "\n")
        let omissions = try String(contentsOf: root.appendingPathComponent("swift/not-in-this-package.tsv"), encoding: .utf8)
        XCTAssertEqual(try uncovered(header, wrapper, omissions), [])
    }

    func testCoverageNamesMissingFunction() throws {
        let missing = "rm_finitefieldscodes_future_bulk"
        XCTAssertEqual(try uncovered("int32_t \(missing)(void);", "", ""), [missing])
        XCTAssertEqual(try uncovered("int32_t \(missing)(void);", "", "\(missing)\tNot available in this release"), [])
        XCTAssertEqual(try uncovered("int32_t \(missing)(void);", "", "\(missing)\t"), [missing])
    }
}
