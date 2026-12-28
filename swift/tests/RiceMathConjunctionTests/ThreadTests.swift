import RiceMathConjunction
import XCTest

final class ThreadTests: XCTestCase {
    /// Given four tasks that call the same function, when they run, then all results are equal.
    func testFourThreads() async throws {
        let e = Encounter(xm: 2.0, zm: 1.0, sxx: 1.0, sxz: 0.2, szz: 0.5)
        let expected = try pcFoster(e, 0.3)
        let results = try await withThrowingTaskGroup(of: [Double].self) { group in
            for _ in 0..<4 {
                group.addTask { try (0..<2000).map { _ in try pcFoster(e, 0.3) } }
            }
            var all: [Double] = []
            for try await part in group { all += part }
            return all
        }
        XCTAssertEqual(results.count, 8000)
        XCTAssertTrue(results.allSatisfy { $0 == expected })
    }
}
