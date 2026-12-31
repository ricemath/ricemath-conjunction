I will check the Python binding, the number-form inventory, and the C ABI prerequisites.
I will implement generated Python dispatch and focused coverage without changing fixtures or public plain results.
I will run the relevant lint and test steps; the session forbids the complete gate.
The index and C ratio ABI are present; the current Python factory has only plain and explicit f32 calls. Added regression tests first and started the local C library build.
Confirmed failing regressions on the original binding: 2^53 + 1 and bool were silently accepted. Implemented shared dispatch and generated inventory; the initial three regressions pass. Expanding inventory coverage and running existing binding tests next.
The existing non-replay tests pass; replay tests need the gate's generated Rust result stream, which I am building now. Added number-type hints and README examples; compiling the pyo3 backend for parity checks.
