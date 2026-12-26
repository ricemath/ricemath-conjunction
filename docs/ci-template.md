# CI template

This repository holds its own full workflow files. No workflow calls a workflow of another repository.
The workflow files use the template from ricemath-roots at commit
`15fc77b485c44db343662499f8178473234f911f`.
The source copies are in `docs/sources/ci-template/`.

## Values to change

Each file has one `env` block at the top. The table lists the values for this library.

| Name | Value | Files |
| --- | --- | --- |
| `LIB_CRATE` | `ricemath-conjunction` | `release-ci.yml` |
| `LIB_CAPI_PACKAGE` | `ricemath-conjunction-capi` | all three |
| `LIB_CAPI_FILE` | `ricemath_conjunction_capi` | `release-ci.yml`, `c-release.yml` |
| `LIB_HEADER` | `ricemath_conjunction.h` | `c-release.yml` |
| `LIB_WASM_PACKAGE` | `ricemath-conjunction-wasm` | `release-ci.yml`, `wheels.yml` |
| `LIB_PYTHON_PACKAGE` | `pyrmathconjunction` | `release-ci.yml`, `wheels.yml` |
| `LIB_REPLAY_EXAMPLE` | `fixture_results` | `release-ci.yml`, `wheels.yml` |

The `publish` job of `wheels.yml` has fixed text, because PyPI and `tools/gate.sh` check it.
This repository keeps its existing publish job, package name and URL.
The wheel jobs run `python/tests/test_replay.py` with `fixture_results.tsv`.
They set `RICEMATH_CONJUNCTION_RESULTS` to the result file.
They require the installed wheel to use the pyo3 backend.

## Layers a library may lack

- No C library: delete `c-release.yml` and the C steps of `release-ci.yml`.
- No wasm crate: remove `LIB_WASM_PACKAGE` and the replay steps that use it in `wheels.yml`.
- No Python package: delete `wheels.yml`.

## Fixed rules

- Pin each action to a full commit id.
- Do not use `-march=native` or `target-cpu=native`.
- Do not use `macos-13` or `macos-14`.
- Line ends stay LF: the `GIT_CONFIG_*` values in `env` set `core.autocrlf` and `core.eol` before the checkout.

## crates.io

`release.yml` publishes the crate by trusted publishing. It uses no stored token.
The job `check` runs the tests and a package check. The job `publish-crate` runs only for a pushed `v*` tag.

Values to change in the `env` block of `release.yml`:

- `LIB_CRATE_INDEX_PATH`: the crates.io index path of the crate, for example `ri/ce/ricemath-conjunction`.
- `LIB_TOOLCHAIN`: the pinned Rust toolchain.

Steps the owner does by hand:

1. Create the GitHub environment `crates-io` in the repository settings.
2. On crates.io, open the crate settings, then Trusted Publishing. Add this repository, the workflow file `release.yml` and the environment `crates-io`.
3. Push one `v*` tag. The publish runs without the token.
4. After that run works, delete the repository secret `CARGO_REGISTRY_TOKEN`.

The jobs `native`, `musl` and `emulated` of `release-ci.yml` test the core crate from the unpacked package (`cargo package`, then `cargo test` or `cross test` in the unpacked folder). `.github/cross.toml` lists the emulated targets; s390x and powerpc64le use `runner = "native"`.
