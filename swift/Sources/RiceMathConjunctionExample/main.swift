import Foundation
import RiceMathConjunction

do {
    let first = State(r: SIMD3(7000.0, 0.0, 0.0), v: SIMD3(0.0, 7.5, 0.0))
    let second = State(r: SIMD3(7000.1, 0.5, -0.2), v: SIMD3(0.0, -7.4, 0.3))
    let covariance = Cov3(xx: 1.0, xy: 0.0, xz: 0.0, yy: 1.0, yz: 0.0, zz: 1.0)
    let approach = try closestApproach(first, second)
    let plane = try encounterPlane(first, second, covariance, covariance)
    print(String(format: "time: %.6g s", approach.t))
    print(String(format: "miss: %.6g km", approach.miss))
    print(String(format: "Pc: %.6g", try pcFoster(plane, 0.3)))
    let encounter = MeasuredEncounter(
        xm: Measured(value: 2.0, stdDev: 0.1), zm: Measured(value: 1.0, stdDev: 0.1),
        sxx: Measured(value: 1.0, stdDev: 0.05), sxz: Measured(value: 0.2, stdDev: 0.01),
        szz: Measured(value: 0.5, stdDev: 0.02))
    let uncertain = try pcFoster(encounter, Measured(value: 0.3, stdDev: 0.01))
    print(String(format: "Pc with std dev: %.4g +- %.2g", uncertain.value, uncertain.stdDev))
    print("note: " + noteText(uncertain.note))
} catch {
    print("unexpected error: \(error)")
}

do {
    _ = try normalInterval(2.0, 1.0)
} catch let error as ConjunctionError {
    print("\(error.kind) \(error.field)")
} catch {
    print("unexpected error: \(error)")
}
