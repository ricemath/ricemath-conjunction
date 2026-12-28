import RiceMathConjunction
import XCTest

final class ErrorTests: XCTestCase {
    /// Given a high bound below the low bound, when the call runs, then it throws with the field.
    func testInvalidInputNamesTheField() {
        XCTAssertThrowsError(try normalInterval(2.0, 1.0)) { error in
            guard let error = error as? ConjunctionError else { return XCTFail("wrong error type") }
            XCTAssertEqual(error.kind, .invalidInput)
            XCTAssertEqual(error.field, "hi")
            XCTAssertFalse(error.reason.isEmpty)
            XCTAssertTrue(error.description.contains("invalidInput"))
        }
        XCTAssertThrowsError(try normalInterval(Float(2.0), Float(1.0)))
    }

    /// Given a NaN, a negative standard deviation or no normals, when the call runs, then it throws.
    func testBadValuesThrow() {
        XCTAssertThrowsError(try normalQuantile(Double.nan))
        XCTAssertThrowsError(try normalQuantile(Measured(value: 0.5, stdDev: -1.0))) { error in
            XCTAssertEqual((error as? ConjunctionError)?.kind, .invalidInput)
        }
        let state = State(r: SIMD3(1, 0, 0), v: SIMD3(0, 1, 0))
        XCTAssertThrowsError(try pcMonteCarlo(state, covariance: [], r: 1.0, normals: [], alpha: 0.05))
    }

    /// Given the status helpers, when they run, then they return the text of the C library.
    func testHelpers() {
        XCTAssertFalse(version().isEmpty)
        XCTAssertEqual(errorKind(257), .invalidInput)
        XCTAssertEqual(errorKindName(257), "invalid_input")
        XCTAssertFalse(noteText(1).isEmpty)
    }

    /// Given a valid call, when it runs, then it does not throw and the note is clean.
    func testGoodCall() throws {
        let result = try normalQuantile(Measured(value: 0.5, stdDev: 0.01))
        XCTAssertEqual(result.note, 0)
        XCTAssertEqual(result.value, 0.0, accuracy: 1e-12)
    }
}
