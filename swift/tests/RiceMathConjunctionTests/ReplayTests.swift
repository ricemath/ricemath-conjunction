import Foundation
import RiceMathConjunction
import XCTest

final class ReplayTests: XCTestCase {
    /// The reference tables that have the columns function, variant, args, error, o, scale, k, x.
    private func plainTables() throws -> [String] {
        var found = ["tests/fixtures/values.tsv", "tests/fixtures/values_f32.tsv"]
        let folder = Repo.root.appendingPathComponent("tests/data")
        for file in try FileManager.default.contentsOfDirectory(atPath: folder.path).sorted()
        where file.hasSuffix(".tsv") && file != "monte_carlo.tsv" {
            let head = try Repo.text("tests/data/" + file).split(separator: "\n")
                .first { !$0.hasPrefix("#") } ?? ""
            if head.hasPrefix("function\tvariant\targs\terror") { found.append("tests/data/" + file) }
        }
        return found
    }

    private func close(_ actual: Double, _ expected: Double, _ message: String) {
        XCTAssertLessThanOrEqual(abs(actual - expected), 1e-9 * abs(expected) + 1e-300, message)
    }

    /// Given the reference tables of the Java tests, when each row runs, then it is in the bound.
    func testReferenceRowsAgreeAtTheJavaTolerance() throws {
        var total = 0
        var functions = Set<String>()
        for table in try plainTables() {
            let narrow = table.hasSuffix("_f32.tsv")
            let eps = narrow ? pow(2.0, -23.0) : pow(2.0, -52.0)
            var rows = 0
            for row in try Repo.rows(table) where row[0] != "function" {
                rows += 1
                functions.insert(row[0])
                let input = try numbers(row[2])
                do {
                    let result = narrow ? try replayFloat(row[0], input) : try replayDouble(row[0], input)
                    XCTAssertEqual(row[3], "-", "an error was expected: \(row)")
                    let part = ["low": "lo", "min": "lo", "high": "hi", "max": "hi"][row[1]] ?? row[1]
                    guard let value = result[part] else { return XCTFail("no result part: \(row)") }
                    let expected = try number(row[4])
                    let bound = try number(row[6]) * eps * (try number(row[5]))
                    XCTAssertTrue(value.isFinite && abs(value - expected) <= bound, "O replay: \(row) got \(value)")
                    if row[7] != "-" {
                        let x = try number(row[7])
                        XCTAssertLessThanOrEqual(abs(value - x), bound + abs(x - expected), "X replay: \(row)")
                    }
                } catch let error as ConjunctionError {
                    let expected = row[3].split(separator: ":", maxSplits: 1).map(String.init)
                    XCTAssertEqual(error.kind, errorKind(named: expected[0]), "error kind: \(row)")
                    if expected.count > 1 { XCTAssertEqual(error.field, expected[1], "error field: \(row)") }
                    XCTAssertFalse(error.reason.isEmpty)
                }
            }
            XCTAssertGreaterThan(rows, 0, "no rows in \(table)")
            total += rows
        }
        XCTAssertGreaterThan(total, 500)
        let wide = Set(try Repo.headerNames().map { $0.dropFirst("rm_conjunction_".count) })
            .map { String($0) }
            .filter { !$0.hasSuffix("_f32") && !$0.hasSuffix("_u") && !$0.contains("propagate") }
        for name in wide.sorted() where !functions.contains(name) {
            print("no replay data for \(name): it has no row in the plain reference tables")
        }
    }

    /// Given the distance tables, when each row runs in both precisions, then it is in the bound.
    func testDistanceRows() throws {
        var seen = 0
        for narrow in [false, true] {
            let eps = narrow ? pow(2.0, -23.0) : pow(2.0, -52.0)
            let tiny = narrow ? Double(Float.leastNormalMagnitude) : Double.leastNormalMagnitude
            for line in try Repo.rows("tests/data/distance3" + (narrow ? "_f32" : "") + ".tsv") {
                let tail = line[0] == "mahalanobis_3d_tail"
                guard tail || line[0] == "mahalanobis_3d" else { continue }
                for cell in line.dropFirst() {
                    let parts = cell.split(separator: "|").map(String.init)
                    let a = try numbers(parts[0])
                    let res = parts[1].split(separator: " ").map(String.init)
                    seen += 1
                    var y = Double.nan
                    var failure: String?
                    do {
                        y = narrow ? Double(try distance32(a, tail)) : try distance64(a, tail)
                    } catch let error as ConjunctionError {
                        XCTAssertEqual(error.kind, .invalidInput, "kind: \(cell)")
                        failure = "InvalidInput:" + error.field
                    }
                    if res[0] != "-" {
                        XCTAssertEqual(res[0], failure, "expected \(res[0]): \(cell)")
                        continue
                    }
                    let o = try number(res[1])
                    let bound = 64 * eps * (try number(res[2])) * abs(o) + tiny
                    XCTAssertNil(failure, "distance: \(cell)")
                    XCTAssertLessThanOrEqual(abs(y - o), bound, "distance: \(cell) got \(y)")
                }
            }
        }
        XCTAssertGreaterThanOrEqual(seen, 100)
    }

    private func distance64(_ a: [Double], _ tail: Bool) throws -> Double {
        if tail { return try mahalanobis3dTail(a[0]) }
        return try mahalanobis3d(
            Vec3(x: a[0], y: a[1], z: a[2]), Vec3(x: a[3], y: a[4], z: a[5]),
            Cov3(xx: a[6], xy: a[7], xz: a[8], yy: a[9], yz: a[10], zz: a[11]),
            Cov3(xx: a[12], xy: a[13], xz: a[14], yy: a[15], yz: a[16], zz: a[17]))
    }

    private func distance32(_ a: [Double], _ tail: Bool) throws -> Float {
        let f = a.map { Float($0) }
        if tail { return try mahalanobis3dTail(f[0]) }
        return try mahalanobis3d(
            Vec3F32(x: f[0], y: f[1], z: f[2]), Vec3F32(x: f[3], y: f[4], z: f[5]),
            Cov3F32(xx: f[6], xy: f[7], xz: f[8], yy: f[9], yz: f[10], zz: f[11]),
            Cov3F32(xx: f[12], xy: f[13], xz: f[14], yy: f[15], yz: f[16], zz: f[17]))
    }

    /// Given tests/data/monte_carlo.tsv, when each case runs in both precisions, then it agrees.
    func testMonteCarloRows() throws {
        var checked = 0
        for row in try Repo.rows("tests/data/monte_carlo.tsv") where row[0] != "function" {
            let a = try numbers(row[2])
            let expected = try number(row[4])
            let wide = try pcMonteCarlo(
                State(r: SIMD3(a[0], a[1], a[2]), v: SIMD3(a[3], a[4], a[5])),
                covariance: Array(a[6..<42]), r: a[42], normals: Array(a[44...]), alpha: a[43])
            let f = a.map { Float($0) }
            let narrow = try pcMonteCarlo(
                StateF32(r: SIMD3(f[0], f[1], f[2]), v: SIMD3(f[3], f[4], f[5])),
                covariance: Array(f[6..<42]), r: f[42], normals: Array(f[44...]), alpha: f[43])
            let parts: (Double, Double)
            switch row[1] {
            case "hits":
                XCTAssertEqual(wide.hits, UInt64(expected), "hits: \(row[0])")
                XCTAssertEqual(narrow.hits, UInt64(expected), "hits f32: \(row[0])")
                checked += 1
                continue
            case "pc": parts = (wide.pc, Double(narrow.pc))
            case "low": parts = (wide.lo, Double(narrow.lo))
            default: parts = (wide.hi, Double(narrow.hi))
            }
            XCTAssertLessThanOrEqual(abs(parts.0 - expected), 64 * Double.ulpOfOne, "f64 \(row[1])")
            XCTAssertLessThanOrEqual(abs(parts.1 - expected), 64 * Double(Float.ulpOfOne), "f32 \(row[1])")
            checked += 1
        }
        XCTAssertGreaterThan(checked, 0)
    }

    /// Given the uncertain reference table, when each measured row runs, then it agrees at 1e-9.
    func testMeasuredRows() throws {
        var checked = 0
        for c in try Repo.rows("tests/data/uncertain_reference.tsv") where c[0].hasSuffix("_u") {
            let name = String(c[0].dropLast(2))
            let variant = c[1].split(separator: "/").map(String.init)
            let part = variant.count > 1 ? variant[1] : (name == "principal_2d" ? "var_major" : "")
            let result = try replayMeasured(name, try numbers(c[2]), try numbers(c[3]))
            guard let got = result[part] else { return XCTFail("no result part: \(c[0]) \(part)") }
            close(got[0], try number(c[6]), "value \(c[0]) \(c[1])")
            close(got[1], try number(c[5]), "std_dev \(c[0]) \(c[1])")
            checked += 1
        }
        XCTAssertGreaterThanOrEqual(checked, 20)
    }
}
