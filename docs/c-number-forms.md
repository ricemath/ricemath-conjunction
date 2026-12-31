# C number-form coverage

Generated from `docs/number-forms.tsv`. A dash in the index creates no C form.
Rounded ratio and integer forms return the same double result or result struct as the plain call.

| Function | f32 | ratio / i64 |
| --- | --- | --- |
| `pc_max_small_radius` | native | `_ratio`, `_i64` |
| `pc_orientation_bounds` | native | `_ratio`, `_i64` |
| `pc_max_major_axis` | native | `_ratio`, `_i64` |
| `pc_max_orientation_scale` | native | `_ratio`, `_i64` |
| `pc_small_radius_scaled` | native | `_ratio`, `_i64` |
| `pc_dilution_scales` | native | `_ratio`, `_i64` |
| `closest_approach` | native | Not in the index: ratio: structured real inputs are not supported by the generator; integer: structured real inputs are not supported by the generator |
| `encounter_frame` | native | Not in the index: ratio: structured real inputs are not supported by the generator; integer: structured real inputs are not supported by the generator |
| `rtn_frame` | native | Not in the index: ratio: structured real inputs are not supported by the generator; integer: structured real inputs are not supported by the generator |
| `cov_rtn_to_inertial` | native | Not in the index: ratio: structured real inputs are not supported by the generator; integer: structured real inputs are not supported by the generator |
| `cov_inertial_to_rtn` | native | Not in the index: ratio: structured real inputs are not supported by the generator; integer: structured real inputs are not supported by the generator |
| `encounter_plane_rtn` | native | Not in the index: ratio: structured real inputs are not supported by the generator; integer: structured real inputs are not supported by the generator |
| `relative_state_rtn` | native | Not in the index: ratio: structured real inputs are not supported by the generator; integer: structured real inputs are not supported by the generator |
| `miss_vector_rtn` | native | Not in the index: ratio: structured real inputs are not supported by the generator; integer: structured real inputs are not supported by the generator |
| `batch_kernel` | native | Pointer/array inputs have no typed exact-number adapter or caller conversion workspace. |
| `batch_force_scalar` | native | Pointer/array inputs have no typed exact-number adapter or caller conversion workspace. |
| `apsis_gap_batch` | Pointer/array inputs have no typed exact-number adapter or caller conversion workspace. | Pointer/array inputs have no typed exact-number adapter or caller conversion workspace. |
| `encounter_duration_batch` | Pointer/array inputs have no typed exact-number adapter or caller conversion workspace. | Pointer/array inputs have no typed exact-number adapter or caller conversion workspace. |
| `pc_chan` | native | `_ratio`, `_i64` |
| `mahalanobis_3d` | native | Not in the index: uncertain: to do; ratio: structured real inputs are not supported by the generator; integer: structured real inputs are not supported by the generator |
| `mahalanobis_3d_combined` | native | Not in the index: uncertain: to do; ratio: structured real inputs are not supported by the generator; integer: structured real inputs are not supported by the generator |
| `mahalanobis_3d_batch` | native | Pointer/array inputs have no typed exact-number adapter or caller conversion workspace. |
| `mahalanobis_3d_tail` | native | `_ratio`, `_i64` |
| `encounter_plane` | native | Not in the index: ratio: structured real inputs are not supported by the generator; integer: structured real inputs are not supported by the generator |
| `pc_foster` | native | `_ratio`, `_i64` |
| `principal_2d` | native | `_ratio`, `_i64` |
| `mahalanobis_2d` | native | Not in the index: ratio: structured real inputs are not supported by the generator; integer: structured real inputs are not supported by the generator |
| `pc_small_radius` | native | `_ratio`, `_i64` |
| `pc_monte_carlo` | native | Pointer/array inputs have no typed exact-number adapter or caller conversion workspace. |
| `normal_interval` | native | `_ratio`, `_i64` |
| `normal_centred` | native | `_ratio`, `_i64` |
| `normal_upper_tail` | native | `_ratio`, `_i64` |
| `normal_upper_quantile` | native | `_ratio`, `_i64` |
| `normal_quantile` | native | `_ratio`, `_i64` |
| `apsis_gap` | native | `_ratio`, `_i64` |
| `encounter_duration` | native | `_ratio`, `_i64` |
| `ellipsoid_entry_exit` | native | Not in the index: ratio: structured real inputs are not supported by the generator; integer: structured real inputs are not supported by the generator |
| `ellipsoid_duration` | native | Not in the index: ratio: structured real inputs are not supported by the generator; integer: structured real inputs are not supported by the generator |
| `pc_equal_area_square` | native | `_ratio`, `_i64` |
