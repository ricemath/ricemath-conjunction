import { load } from "../../wasm/js/conjunction.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import * as functions from "./functions.ts";
import * as uncertain_functions from "./uncertain_functions.ts";
declare const Office: { onReady(callback: () => Promise<void>): void };
declare const CustomFunctions: {
  associate(id: string, fn: unknown): void;
  Error: new (code: string, message: string) => Error;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};
export const registrations = {
  PRINCIPAL_2D: functions.principal_2d,
  MAHALANOBIS_2D: functions.mahalanobis_2d,
  PC_SMALL_RADIUS: functions.pc_small_radius,
  PC_MAX_SMALL_RADIUS: functions.pc_max_small_radius,
  PC_ORIENTATION_BOUNDS: functions.pc_orientation_bounds,
  PC_MAX_MAJOR_AXIS: functions.pc_max_major_axis,
  PC_MAX_ORIENTATION_SCALE: functions.pc_max_orientation_scale,
  PC_SMALL_RADIUS_SCALED: functions.pc_small_radius_scaled,
  PC_DILUTION_SCALES: functions.pc_dilution_scales,
  PC_CHAN: functions.pc_chan,
  NORMAL_INTERVAL: functions.normal_interval,
  NORMAL_CENTRED: functions.normal_centred,
  NORMAL_UPPER_TAIL: functions.normal_upper_tail,
  NORMAL_UPPER_QUANTILE: functions.normal_upper_quantile,
  NORMAL_QUANTILE: functions.normal_quantile,
  PC_FOSTER: functions.pc_foster,
  APSIS_GAP: functions.apsis_gap,
  ENCOUNTER_DURATION: functions.encounter_duration,
  ELLIPSOID_ENTRY_EXIT: functions.ellipsoid_entry_exit,
  ELLIPSOID_DURATION: functions.ellipsoid_duration,
  PC_EQUAL_AREA_SQUARE: functions.pc_equal_area_square,
  CLOSEST_APPROACH: functions.closest_approach,
  ENCOUNTER_FRAME: functions.encounter_frame,
  RTN_FRAME: functions.rtn_frame,
  COV_RTN_TO_INERTIAL: functions.cov_rtn_to_inertial,
  COV_INERTIAL_TO_RTN: functions.cov_inertial_to_rtn,
  ENCOUNTER_PLANE_RTN: functions.encounter_plane_rtn,
  RELATIVE_STATE_RTN: functions.relative_state_rtn,
  MISS_VECTOR_RTN: functions.miss_vector_rtn,
  ENCOUNTER_PLANE: functions.encounter_plane,
  PC_MONTE_CARLO: functions.pc_monte_carlo,
  MAHALANOBIS_3D: functions.mahalanobis_3d,
  MAHALANOBIS_3D_COMBINED: functions.mahalanobis_3d_combined,
  MAHALANOBIS_3D_TAIL: functions.mahalanobis_3d_tail,
  PRINCIPAL_2D_U: uncertain_functions.principal_2d_u,
  PC_SMALL_RADIUS_U: uncertain_functions.pc_small_radius_u,
  PC_MAX_SMALL_RADIUS_U: uncertain_functions.pc_max_small_radius_u,
  PC_ORIENTATION_BOUNDS_U: uncertain_functions.pc_orientation_bounds_u,
  PC_MAX_MAJOR_AXIS_U: uncertain_functions.pc_max_major_axis_u,
  PC_MAX_ORIENTATION_SCALE_U: uncertain_functions.pc_max_orientation_scale_u,
  PC_SMALL_RADIUS_SCALED_U: uncertain_functions.pc_small_radius_scaled_u,
  PC_DILUTION_SCALES_U: uncertain_functions.pc_dilution_scales_u,
  PC_CHAN_U: uncertain_functions.pc_chan_u,
  NORMAL_INTERVAL_U: uncertain_functions.normal_interval_u,
  NORMAL_CENTRED_U: uncertain_functions.normal_centred_u,
  NORMAL_UPPER_TAIL_U: uncertain_functions.normal_upper_tail_u,
  NORMAL_UPPER_QUANTILE_U: uncertain_functions.normal_upper_quantile_u,
  NORMAL_QUANTILE_U: uncertain_functions.normal_quantile_u,
  PC_FOSTER_U: uncertain_functions.pc_foster_u,
  APSIS_GAP_U: uncertain_functions.apsis_gap_u,
  ENCOUNTER_DURATION_U: uncertain_functions.encounter_duration_u,
  PC_EQUAL_AREA_SQUARE_U: uncertain_functions.pc_equal_area_square_u,
  CLOSEST_APPROACH_U: uncertain_functions.closest_approach_u,
  ENCOUNTER_FRAME_U: uncertain_functions.encounter_frame_u,
  RTN_FRAME_U: uncertain_functions.rtn_frame_u,
  COV_RTN_TO_INERTIAL_U: uncertain_functions.cov_rtn_to_inertial_u,
  COV_INERTIAL_TO_RTN_U: uncertain_functions.cov_inertial_to_rtn_u,
  ENCOUNTER_PLANE_U: uncertain_functions.encounter_plane_u,
  ENCOUNTER_PLANE_RTN_U: uncertain_functions.encounter_plane_rtn_u,
  RELATIVE_STATE_RTN_U: uncertain_functions.relative_state_rtn_u,
  MISS_VECTOR_RTN_U: uncertain_functions.miss_vector_rtn_u,
  MAHALANOBIS_2D_U: uncertain_functions.mahalanobis_2d_u,
  ELLIPSOID_ENTRY_EXIT_U: uncertain_functions.ellipsoid_entry_exit_u,
  ELLIPSOID_DURATION_U: uncertain_functions.ellipsoid_duration_u,
};
Office.onReady(async (): Promise<void> => {
  const response = await fetch(new URL("./ricemath_conjunction_wasm.wasm", import.meta.url));
  if (!response.ok) throw new Error(`Cannot load conjunction module: ${String(response.status)}`);
  setEngine(await load(await response.arrayBuffer()));
  const codes = {
    "#NUM!": CustomFunctions.ErrorCode.invalidNumber,
    "#N/A": CustomFunctions.ErrorCode.notAvailable,
    "#VALUE!": CustomFunctions.ErrorCode.invalidValue,
  };
  setErrorFactory((code, message): Error => new CustomFunctions.Error(codes[code], message));
  for (const [id, fn] of Object.entries(registrations)) CustomFunctions.associate(id, fn);
});
