# Binding replay and error transport audit

This audit covers the original 30 numeric APIs, the three later 3D distance
APIs, and Monte Carlo in the current Python native replay. It does not extend
the independent mathematical oracle to every binding. Native bit agreement
proves transport and precision preservation only.

Python `test_native_catalog_complete` requires every `_native.PROTOTYPES` entry
in the replay catalog. `test_every_function_covered` requires both precisions
of every catalog entry and exact agreement with the public function exports.
No native index is silently skipped. `test_public_keyword_signatures_and_results`
selects a successful native record for each of the 68 plain functions, compares
its parameter names to the first (plain numeric) stub overload, requires all
parameters to be required and positional-or-keyword, calls entirely by keyword,
and checks the exact declared result class and every result bit. Measured
number overloads are outside this check.

`test_concurrent_error_details` calls real InvalidInput, NoValue and
NoConvergence cases in both precisions through the public Python functions.
It compares all exposed details to serial calls across eight workers. The
NoConvergence witness is `pc_chan(Encounter(1500, 0, 1, 0, 1), 0.1)`, whose
Poisson mixture exhausts the unchanged iteration bound. This is an arbitrary
input with an exact error contract, not a hand-written oracle fixture.

`test_real_null_pointer_transport_details` invokes the native C normal interval
with a null output and a live caller-owned detail. It verifies status 772,
NullPointerError, argument position 2 (zero-based), field `out`, reason
`the pointer is null`, and absence of all optional numerical details. It uses
the ctypes error mapper directly even when the public package uses pyo3.

Cgo `TestPublicConvergenceDetails` exercises the same real Chan failure in
both precisions, requires errors.As to NoConvergenceError and errors.Is to
ErrNoConvergence, checks the exact reason and untouched zero output, makes
eight simultaneous calls, and then checks a successful public call. The
existing fixture and concurrent-detail tests cover InvalidInput and NoValue.

## Limits justified by the transport paths

C `call_mapped` checks nulls before reading inputs and catches unwinding panics
when built with std. Its unit test `tests::panic_preserves_output` injects a
panic into the shared boundary helper and proves status 5, details and output
preservation. The public numeric functions have no panic-injection argument.
A synthetic numeric input is not claimed to produce this internal failure.
`error_code` maps all three current core Error variants; status 6 is the
non-exhaustive fallback for a future variant and has no current numeric witness.
C replay tests exercise every pointer position and untouched failure outputs.
These facts explain the absent public panic/unknown-error witnesses; they do
not replace an actual public witness with status-name decoding.

Cgo public wrappers construct live, non-null C inputs, output and detail locally
and call `invoke` synchronously. A caller cannot pass a null C pointer through
these value-based Go signatures. `invoke` maps all three numeric kinds to their
Go error types. Its default mapping preserves the complete numeric C status and
reason in `fmt.Errorf("conjunction C status %d: %s", ...)`, so C-only kinds
remain distinguishable as text, without a typed Go transport error. Public
null, panic and unknown numeric witnesses cannot be added through these
signatures without a test hook or a new API; neither is added here.

Wasm `run_with` handles Fault::Core, Fault::Uncertain and Fault::BadCall. The
numeric core branch uses the same three-variant `fault_of` mapping as C. The
wasm argument ABI uses module-owned vectors rather than caller C pointers;
null C output is not a supported argument. `run_with` has no catch_unwind
path producing status 5. Thus panic status-name decoding is not evidence for a
recoverable wasm panic status, and a wasm trap is not claimed to be that status.
Unknown numeric status 6 has the same future-variant restriction as C.
Existing Node replay exercises reachable core failures and BAD_CALL, empty
results after failure, and successful recovery.

Python ctypes `_errors.check` selects exception classes from the low status
byte and `_native.Detail`; public wrappers always allocate output and detail.
The real null-output test above deliberately uses the C ABI directly. Panic
and unknown classes have mapper/parity tests in `test_pyo3_errors.py`, but those
synthetic status tests do not establish a reachable numeric failure. A current
public numeric witness for these reserved paths cannot be supplied without
changing the API or manufacturing an internal fault. LibraryNotFoundError is
a loader failure, separately tested in `test_part1.py::test_missing_library`.

Remaining independent O/S/X, special-value matrices, documentation and property
sensitivity audits remain listed in followups.md. No grade is assigned here.

Compiled pyo3 replay initially failed on 72 RTN covariance records: it returned
bare InvalidInput status 1 instead of the owning argument status 769 or 1025.
The specialized RTN wrapper now preserves the covariance owner, the core field
`c`, and the exact core reason. `test_rtn_covariance_error_positions` checks every
covariance component and first-invalid precedence in both precisions. The full
compiled replay and the existing pyo3 API/error parity tests check the repair.
