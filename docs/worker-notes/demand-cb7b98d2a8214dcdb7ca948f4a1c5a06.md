Plan: edit c-release.yml (matrix of 10, level, arch for VsDevCmd, replay step, cpu check), add tests/c-archives/cpu.rs, docs/c-api.md table, CHANGELOG line, extend capi/tests/c_release_workflow.rs.
Read the workflow, the test and wheels.yml replay lines. The ctypes layer loads RICEMATH_CONJUNCTION_LIB; _compiled is None when the pyo3 module is not built.
Next: write the workflow, then the test, doc, changelog, run capi test and gate.
