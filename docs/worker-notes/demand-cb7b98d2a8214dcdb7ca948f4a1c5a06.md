Plan: edit c-release.yml (matrix of 10, level, arch for VsDevCmd, replay step, cpu check), add tests/c-archives/cpu.rs, docs/c-api.md table, CHANGELOG line, extend capi/tests/c_release_workflow.rs.
Read the workflow, the test and wheels.yml replay lines. The ctypes layer loads RICEMATH_CONJUNCTION_LIB; _compiled is None when the pyo3 module is not built.
Next: write the workflow, then the test, doc, changelog, run capi test and gate.
- 2026-12-24T21:57:51Z launcher: no commit for 60 s; 182 s elapsed. Files changed so far: .github/workflows/c-release.yml, CHANGELOG.md, capi/tests/c_release_workflow.rs, docs/c-api.md, docs/worker-notes/demand-cb7b98d2a8214dcdb7ca948f4a1c5a06.md, tests/c-archives/cpu.rs.
- 2026-12-24T21:58:52Z launcher: no commit for 60 s; 243 s elapsed. Files changed so far: .github/workflows/c-release.yml, CHANGELOG.md, capi/tests/c_release_workflow.rs, docs/c-api.md, docs/worker-notes/demand-cb7b98d2a8214dcdb7ca948f4a1c5a06.md, tests/c-archives/cpu.rs.
