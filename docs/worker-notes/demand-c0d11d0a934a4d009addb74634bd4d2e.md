Plan: read AGENTS.md, Cargo.toml include, gate.sh, release-ci.yml; edit include, add gate step, workflow, check test.
gate step added; next run it to find failing tests
Blocked: cargo package --no-verify fails offline (ricemath-core 0.1.3 unpublished). Wrote NEEDS_OWNER.json, reverted gate.sh.
