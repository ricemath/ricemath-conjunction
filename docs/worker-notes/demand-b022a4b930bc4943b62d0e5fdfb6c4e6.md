# demand-b022a4b9 CONJ-PYTHON-WHEEL-PYRMCONJUNCTION

Plan: rename python/ricemath_conjunction to python/pyrmconjunction, add _lib lookup in _native.py,
add python/pyproject.toml + setup.py (platform wheel with capi lib), gate.sh wheel step,
.github/workflows/wheels.yml, docs/README install lines. Then run tools/gate.sh.

- renamed package, loader now tries env, _lib, target/release
- wrote pyproject/setup.py/gate step/wheels.yml/docs; running gate next
- gate started 19:06
- prereq test forbids new SKIPPED; made setuptools/wheel required (fail), rerunning gate
- 2026-12-07T19:08:06Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: .github/workflows/wheels.yml, README.md, docs/python.md, docs/worker-notes/demand-b022a4b930bc4943b62d0e5fdfb6c4e6.md, python/.gitignore, python/LICENSE-APACHE, python/LICENSE-MIT, python/README.md, python/examples/example.py, python/pyproject.toml, python/pyrmconjunction/__init__.py, python/pyrmconjunction/__init__.pyi.
- 2026-12-07T19:09:07Z launcher: no commit for 60 s; 302 s elapsed. Files changed so far: .github/workflows/wheels.yml, README.md, docs/python.md, docs/worker-notes/demand-b022a4b930bc4943b62d0e5fdfb6c4e6.md, python/.gitignore, python/LICENSE-APACHE, python/LICENSE-MIT, python/README.md, python/examples/example.py, python/pyproject.toml, python/pyrmconjunction/__init__.py, python/pyrmconjunction/__init__.pyi.
- 2026-12-07T19:10:08Z launcher: no commit for 60 s; 362 s elapsed. Files changed so far: .github/workflows/wheels.yml, README.md, docs/python.md, docs/worker-notes/demand-b022a4b930bc4943b62d0e5fdfb6c4e6.md, python/.gitignore, python/LICENSE-APACHE, python/LICENSE-MIT, python/README.md, python/examples/example.py, python/pyproject.toml, python/pyrmconjunction/__init__.py, python/pyrmconjunction/__init__.pyi.
