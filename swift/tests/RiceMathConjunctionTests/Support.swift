import Foundation
import RiceMathConjunction
import XCTest

/// The root of the repository: this file is at swift/tests/RiceMathConjunctionTests/.
enum Repo {
    static let root: URL = URL(fileURLWithPath: #filePath)
        .deletingLastPathComponent().deletingLastPathComponent()
        .deletingLastPathComponent().deletingLastPathComponent()

    static func text(_ path: String) throws -> String {
        try String(contentsOf: root.appendingPathComponent(path), encoding: .utf8)
    }

    /// The lines of a table that are not comments and not empty.
    static func rows(_ path: String) throws -> [[String]] {
        try text(path).split(separator: "\n", omittingEmptySubsequences: true)
            .filter { !$0.hasPrefix("#") }
            .map { $0.split(separator: "\t", omittingEmptySubsequences: false).map(String.init) }
    }

    /// The names of the C functions in the three headers.
    static func headerNames() throws -> [String] {
        let headers = [
            "capi/include/ricemath_conjunction.h",
            "capi/include/ricemath_conjunction_numbers.h",
            "capi/include/ricemath_conjunction_uncertain.h",
            "capi/include/ricemath_measured_types.h",
        ]
        let regex = try NSRegularExpression(pattern: #"(?:int32_t|char \*)\s*(rm_conjunction_\w+)\("#)
        var names: [String] = []
        for header in headers {
            let body = try text(header)
            let all = NSRange(body.startIndex..., in: body)
            for match in regex.matches(in: body, range: all) {
                if let range = Range(match.range(at: 1), in: body) { names.append(String(body[range])) }
            }
        }
        return names
    }
}

func number(_ text: String) throws -> Double {
    switch text.lowercased() {
    case "nan", "-nan", "+nan": return .nan
    case "inf", "+inf": return .infinity
    case "-inf": return -.infinity
    default:
        guard let value = Double(text) else { throw ReplayError(name: "number: \(text)") }
        return value
    }
}

func numbers(_ text: String) throws -> [Double] {
    try text.split(separator: " ").map { try number(String($0)) }
}

func errorKind(named text: String) -> ErrorKind? {
    switch text {
    case "InvalidInput": return .invalidInput
    case "NoValue": return .noValue
    case "NoConvergence": return .noConvergence
    default: return nil
    }
}
