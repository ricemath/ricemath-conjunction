Implement the assigned XLL wrappers and fixture replay within the named XLL files.
Read repository scope and ABI guidance before changing the implementation.
Write failing harness coverage first, then implement and run the declared gate.
Keep fixture values generated and preserve the existing gate and core library.
The existing gate fails its lint baseline on a replay include suppression; removing it and checking an exception-free integration. The Windows Rust target is absent, so the declared gate will skip Wine; native ABI replay will supplement it.
Replaced the forbidden lint suppression with an explicit unity-build include macro. The gate now passes the lint baseline and is running the repository tests; preparing a native loader shim for focused replay validation.
