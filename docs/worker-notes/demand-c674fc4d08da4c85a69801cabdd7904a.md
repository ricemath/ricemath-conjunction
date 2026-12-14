I will inspect the repository plan and arithmetic candidates before choosing the batch API.
I will add failing Rust tests before the scalar lane kernels.
The API will check every length before writing and preserve each scalar result.
I will run focused tests and the declared project gate, without changing fixtures or dependencies.
The new batch test failed on the missing API as expected. Scalar wrappers now validate lengths before running chunks; next I will run the focused tests and lints.
