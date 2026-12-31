// Copyright (c) 2026 Kevin J. Rice
// Made by tools/gen_keep.py from the C headers. Do not edit by hand.
//! Keeps every exported C function in the module file, for the ctypes layer.

use core::sync::atomic::AtomicPtr;

/// One pointer to each exported C function; the linker keeps the exports because of it.
#[used]
pub(crate) static KEEP: [AtomicPtr<()>; 168] = [
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_apsis_gap as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_apsis_gap_f32 as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_apsis_gap_f32_u as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_apsis_gap_propagate as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_apsis_gap_propagate_f32 as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_apsis_gap_u as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_closest_approach as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_closest_approach_f32 as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_closest_approach_propagate as *mut ()),
    AtomicPtr::new(
        ricemath_conjunction_capi::rm_conjunction_closest_approach_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_cov_inertial_to_rtn as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_cov_inertial_to_rtn_f32 as *mut ()),
    AtomicPtr::new(
        ricemath_conjunction_capi::rm_conjunction_cov_inertial_to_rtn_propagate as *mut (),
    ),
    AtomicPtr::new(
        ricemath_conjunction_capi::rm_conjunction_cov_inertial_to_rtn_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_cov_rtn_to_inertial as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_cov_rtn_to_inertial_f32 as *mut ()),
    AtomicPtr::new(
        ricemath_conjunction_capi::rm_conjunction_cov_rtn_to_inertial_propagate as *mut (),
    ),
    AtomicPtr::new(
        ricemath_conjunction_capi::rm_conjunction_cov_rtn_to_inertial_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_ellipsoid_duration as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_ellipsoid_duration_f32 as *mut ()),
    AtomicPtr::new(
        ricemath_conjunction_capi::rm_conjunction_ellipsoid_duration_propagate as *mut (),
    ),
    AtomicPtr::new(
        ricemath_conjunction_capi::rm_conjunction_ellipsoid_duration_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_ellipsoid_entry_exit as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_ellipsoid_entry_exit_f32 as *mut ()),
    AtomicPtr::new(
        ricemath_conjunction_capi::rm_conjunction_ellipsoid_entry_exit_propagate as *mut (),
    ),
    AtomicPtr::new(
        ricemath_conjunction_capi::rm_conjunction_ellipsoid_entry_exit_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_encounter_duration as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_encounter_duration_f32 as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_encounter_duration_f32_u as *mut ()),
    AtomicPtr::new(
        ricemath_conjunction_capi::rm_conjunction_encounter_duration_propagate as *mut (),
    ),
    AtomicPtr::new(
        ricemath_conjunction_capi::rm_conjunction_encounter_duration_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_encounter_duration_u as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_encounter_frame as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_encounter_frame_f32 as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_encounter_frame_propagate as *mut ()),
    AtomicPtr::new(
        ricemath_conjunction_capi::rm_conjunction_encounter_frame_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_encounter_plane as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_encounter_plane_f32 as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_encounter_plane_propagate as *mut ()),
    AtomicPtr::new(
        ricemath_conjunction_capi::rm_conjunction_encounter_plane_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_encounter_plane_rtn as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_encounter_plane_rtn_f32 as *mut ()),
    AtomicPtr::new(
        ricemath_conjunction_capi::rm_conjunction_encounter_plane_rtn_propagate as *mut (),
    ),
    AtomicPtr::new(
        ricemath_conjunction_capi::rm_conjunction_encounter_plane_rtn_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_error_kind as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_error_kind_name as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_mahalanobis_2d as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_mahalanobis_2d_f32 as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_mahalanobis_2d_propagate as *mut ()),
    AtomicPtr::new(
        ricemath_conjunction_capi::rm_conjunction_mahalanobis_2d_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_mahalanobis_3d as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_mahalanobis_3d_combined as *mut ()),
    AtomicPtr::new(
        ricemath_conjunction_capi::rm_conjunction_mahalanobis_3d_combined_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_mahalanobis_3d_f32 as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_mahalanobis_3d_tail as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_mahalanobis_3d_tail_f32 as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_miss_vector_rtn as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_miss_vector_rtn_f32 as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_miss_vector_rtn_propagate as *mut ()),
    AtomicPtr::new(
        ricemath_conjunction_capi::rm_conjunction_miss_vector_rtn_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_normal_centred as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_normal_centred_f32 as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_normal_centred_f32_u as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_normal_centred_propagate as *mut ()),
    AtomicPtr::new(
        ricemath_conjunction_capi::rm_conjunction_normal_centred_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_normal_centred_u as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_normal_interval as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_normal_interval_f32 as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_normal_interval_f32_u as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_normal_interval_propagate as *mut ()),
    AtomicPtr::new(
        ricemath_conjunction_capi::rm_conjunction_normal_interval_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_normal_interval_u as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_normal_quantile as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_normal_quantile_f32 as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_normal_quantile_f32_u as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_normal_quantile_propagate as *mut ()),
    AtomicPtr::new(
        ricemath_conjunction_capi::rm_conjunction_normal_quantile_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_normal_quantile_u as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_normal_upper_quantile as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_normal_upper_quantile_f32 as *mut ()),
    AtomicPtr::new(
        ricemath_conjunction_capi::rm_conjunction_normal_upper_quantile_f32_u as *mut (),
    ),
    AtomicPtr::new(
        ricemath_conjunction_capi::rm_conjunction_normal_upper_quantile_propagate as *mut (),
    ),
    AtomicPtr::new(
        ricemath_conjunction_capi::rm_conjunction_normal_upper_quantile_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_normal_upper_quantile_u as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_normal_upper_tail as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_normal_upper_tail_f32 as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_normal_upper_tail_f32_u as *mut ()),
    AtomicPtr::new(
        ricemath_conjunction_capi::rm_conjunction_normal_upper_tail_propagate as *mut (),
    ),
    AtomicPtr::new(
        ricemath_conjunction_capi::rm_conjunction_normal_upper_tail_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_normal_upper_tail_u as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_note_text as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_pc_chan as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_pc_chan_f32 as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_pc_chan_f32_u as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_pc_chan_propagate as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_pc_chan_propagate_f32 as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_pc_chan_u as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_pc_dilution_scales as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_pc_dilution_scales_f32 as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_pc_dilution_scales_f32_u as *mut ()),
    AtomicPtr::new(
        ricemath_conjunction_capi::rm_conjunction_pc_dilution_scales_propagate as *mut (),
    ),
    AtomicPtr::new(
        ricemath_conjunction_capi::rm_conjunction_pc_dilution_scales_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_pc_dilution_scales_u as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_pc_equal_area_square as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_pc_equal_area_square_f32 as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_pc_equal_area_square_f32_u as *mut ()),
    AtomicPtr::new(
        ricemath_conjunction_capi::rm_conjunction_pc_equal_area_square_propagate as *mut (),
    ),
    AtomicPtr::new(
        ricemath_conjunction_capi::rm_conjunction_pc_equal_area_square_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_pc_equal_area_square_u as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_pc_foster as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_pc_foster_f32 as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_pc_foster_f32_u as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_pc_foster_propagate as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_pc_foster_propagate_f32 as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_pc_foster_u as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_pc_max_major_axis as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_pc_max_major_axis_f32 as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_pc_max_major_axis_f32_u as *mut ()),
    AtomicPtr::new(
        ricemath_conjunction_capi::rm_conjunction_pc_max_major_axis_propagate as *mut (),
    ),
    AtomicPtr::new(
        ricemath_conjunction_capi::rm_conjunction_pc_max_major_axis_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_pc_max_major_axis_u as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_pc_max_orientation_scale as *mut ()),
    AtomicPtr::new(
        ricemath_conjunction_capi::rm_conjunction_pc_max_orientation_scale_f32 as *mut (),
    ),
    AtomicPtr::new(
        ricemath_conjunction_capi::rm_conjunction_pc_max_orientation_scale_f32_u as *mut (),
    ),
    AtomicPtr::new(
        ricemath_conjunction_capi::rm_conjunction_pc_max_orientation_scale_propagate as *mut (),
    ),
    AtomicPtr::new(
        ricemath_conjunction_capi::rm_conjunction_pc_max_orientation_scale_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_pc_max_orientation_scale_u as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_pc_max_small_radius as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_pc_max_small_radius_f32 as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_pc_max_small_radius_f32_u as *mut ()),
    AtomicPtr::new(
        ricemath_conjunction_capi::rm_conjunction_pc_max_small_radius_propagate as *mut (),
    ),
    AtomicPtr::new(
        ricemath_conjunction_capi::rm_conjunction_pc_max_small_radius_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_pc_max_small_radius_u as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_pc_monte_carlo as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_pc_monte_carlo_f32 as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_pc_orientation_bounds as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_pc_orientation_bounds_f32 as *mut ()),
    AtomicPtr::new(
        ricemath_conjunction_capi::rm_conjunction_pc_orientation_bounds_f32_u as *mut (),
    ),
    AtomicPtr::new(
        ricemath_conjunction_capi::rm_conjunction_pc_orientation_bounds_propagate as *mut (),
    ),
    AtomicPtr::new(
        ricemath_conjunction_capi::rm_conjunction_pc_orientation_bounds_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_pc_orientation_bounds_u as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_pc_small_radius as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_pc_small_radius_f32 as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_pc_small_radius_f32_u as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_pc_small_radius_propagate as *mut ()),
    AtomicPtr::new(
        ricemath_conjunction_capi::rm_conjunction_pc_small_radius_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_pc_small_radius_scaled as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_pc_small_radius_scaled_f32 as *mut ()),
    AtomicPtr::new(
        ricemath_conjunction_capi::rm_conjunction_pc_small_radius_scaled_f32_u as *mut (),
    ),
    AtomicPtr::new(
        ricemath_conjunction_capi::rm_conjunction_pc_small_radius_scaled_propagate as *mut (),
    ),
    AtomicPtr::new(
        ricemath_conjunction_capi::rm_conjunction_pc_small_radius_scaled_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_pc_small_radius_scaled_u as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_pc_small_radius_u as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_principal_2d as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_principal_2d_f32 as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_principal_2d_f32_u as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_principal_2d_propagate as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_principal_2d_propagate_f32 as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_principal_2d_u as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_relative_state_rtn as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_relative_state_rtn_f32 as *mut ()),
    AtomicPtr::new(
        ricemath_conjunction_capi::rm_conjunction_relative_state_rtn_propagate as *mut (),
    ),
    AtomicPtr::new(
        ricemath_conjunction_capi::rm_conjunction_relative_state_rtn_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_rtn_frame as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_rtn_frame_f32 as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_rtn_frame_propagate as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_rtn_frame_propagate_f32 as *mut ()),
    AtomicPtr::new(ricemath_conjunction_capi::rm_conjunction_version as *mut ()),
];
