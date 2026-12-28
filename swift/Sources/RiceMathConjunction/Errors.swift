// DO NOT EDIT: written by python3 -I tools/gen_swift.py from the C headers.
// A change goes in the generator or in the headers.

import CRiceMathConjunction

/// The kind of an error that the C library reports.
public enum ErrorKind: Int32, Sendable {
    case invalidInput = 1
    case noValue = 2
    case noConvergence = 3
    case nullPointer = 4
    case panic = 5
    case unknownError = 6
    case unavailable = 7
}

/// An error from the C library: the kind, the argument, the name of the input and the reason.
public struct ConjunctionError: Error, Sendable, CustomStringConvertible {
    /// The kind of the error.
    public let kind: ErrorKind
    /// The raw status code of the C call.
    public let status: Int32
    /// The one-based position of the argument, or 0 when no argument is named.
    public let argument: Int
    /// The name of the input that the library names, or an empty text.
    public let field: String
    /// The reason in English.
    public let reason: String

    init(status: Int32, detail: rm_conjunction_error_detail) {
        var copy = detail
        self.status = status
        self.kind = ErrorKind(rawValue: status & 0xff) ?? .unknownError
        self.argument = Int(status >> 8)
        self.field = withUnsafeBytes(of: &copy.field) { ConjunctionError.text($0) }
        self.reason = withUnsafeBytes(of: &copy.reason) { ConjunctionError.text($0) }
    }

    private static func text(_ bytes: UnsafeRawBufferPointer) -> String {
        String(decoding: bytes.prefix(while: { $0 != 0 }), as: UTF8.self)
    }

    public var description: String {
        "\(kind): \(reason)" + (field.isEmpty ? "" : " (input \(field))")
    }
}

/// Return the version text of the C library.
public func version() -> String {
    String(cString: rm_conjunction_version())
}

/// Return the error kind of a status code, or nil for a code that is not an error.
public func errorKind(_ code: Int32) -> ErrorKind? {
    ErrorKind(rawValue: rm_conjunction_error_kind(code))
}

/// Return the name of the error kind of a status code.
public func errorKindName(_ code: Int32) -> String {
    String(cString: rm_conjunction_error_kind_name(code))
}

/// Return the text of a note of a result with a standard deviation.
public func noteText(_ note: Int32) -> String {
    String(cString: rm_conjunction_note_text(note))
}
