import Foundation
import XCTest

final class CoverageTests: XCTestCase {
    /// Given the C headers, when the wrapper is read, then each function has a call or a reason.
    func testEveryHeaderFunctionHasACallOrAReason() throws {
        let names = try Repo.headerNames()
        XCTAssertFalse(names.isEmpty, "no function name was found in the headers")
        var wrapper = ""
        let folder = Repo.root.appendingPathComponent("swift/Sources/RiceMathConjunction")
        for file in try FileManager.default.contentsOfDirectory(atPath: folder.path)
        where file.hasSuffix(".swift") {
            wrapper += try Repo.text("swift/Sources/RiceMathConjunction/" + file)
        }
        let reasons = Set(try Repo.rows("swift/not-in-this-package.tsv").map { $0[0] })
        let missing = names.filter { !wrapper.contains($0 + "(") && !reasons.contains($0) }
        XCTAssertTrue(missing.isEmpty, "no Swift call and no reason line for: \(missing)")
        for line in try Repo.rows("swift/not-in-this-package.tsv") {
            XCTAssertEqual(line.count, 2, "a reason line has a name and a reason: \(line)")
            XCTAssertTrue(names.contains(line[0]), "the reason line names no header function: \(line[0])")
        }
        let page = try Repo.text("swift/README.md")
        XCTAssertFalse(page.contains("package: in preparation"))
    }

    /// Given the page, when each wrapper function is looked up, then the table names it.
    func testPageNamesEveryWrappedFunction() throws {
        let page = try Repo.text("swift/README.md")
        let wrapper = try Repo.text("swift/Sources/RiceMathConjunction/Conjunction.swift")
        let regex = try NSRegularExpression(pattern: #"public func (\w+)\("#)
        let all = NSRange(wrapper.startIndex..., in: wrapper)
        var count = 0
        for match in regex.matches(in: wrapper, range: all) {
            guard let range = Range(match.range(at: 1), in: wrapper) else { continue }
            let name = String(wrapper[range])
            XCTAssertTrue(page.contains("| `\(name)` |"), "the table of the page has no line for \(name)")
            count += 1
        }
        XCTAssertGreaterThan(count, 0)
    }
}
