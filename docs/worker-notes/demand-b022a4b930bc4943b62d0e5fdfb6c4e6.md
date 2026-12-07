# demand-b022a4b9 CONJ-PYTHON-WHEEL-PYRMCONJUNCTION

Plan: rename python/ricemath_conjunction to python/pyrmconjunction, add _lib lookup in _native.py,
add python/pyproject.toml + setup.py (platform wheel with capi lib), gate.sh wheel step,
.github/workflows/wheels.yml, docs/README install lines. Then run tools/gate.sh.

- renamed package, loader now tries env, _lib, target/release
- wrote pyproject/setup.py/gate step/wheels.yml/docs; running gate next
- gate started 19:06
- prereq test forbids new SKIPPED; made setuptools/wheel required (fail), rerunning gate
