# pyrmathconjunction

Python package for satellite conjunction screening and collision probability.
It calls the C library of the Rust crate `ricemath-conjunction` through standard-library
ctypes. Each platform wheel holds that library in `pyrmathconjunction/_lib/`.

```sh
pip install pyrmathconjunction
```

```python
import pyrmathconjunction
```

Licensed under MIT OR Apache-2.0. See `docs/python.md` in the repository for the API.
