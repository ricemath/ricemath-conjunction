# Methods of src/batch.rs

What each public function calculates and how the code does it. Functions of the forms `_u`, `_propagate` and `_batch` are `same-as` entries and have no section here.

## batch_force_scalar

Sets a process flag. With true the batch functions use the scalar code; with false the kernel is chosen at run time. It is meant for tests that compare the scalar and the SIMD kernel.

## batch_kernel

Returns the name of the kernel in use: scalar, avx2 (feature simd, std and AVX2 present) or neon (feature simd on ARM64). A forced scalar mode (batch_force_scalar) gives scalar.
