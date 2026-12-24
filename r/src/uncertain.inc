/* Included twice by uncertain.c: once for double and once for float.
 * The includer defines T (the number type), SUF (empty or _f32) and DISPATCH_U (the function name).
 * b holds the flat measured inputs, value then std_dev for each; o gets note-carrying outputs. */
#define CAT_(a, b) a##b
#define CAT(a, b) CAT_(a, b)
#define FNU(n) CAT(CAT(CAT(rm_conjunction_, n), SUF), _u)
#define MT CAT(rm_measured, SUF)
#define MO CAT(rm_measured_out, SUF)
#define ME CAT(rm_measured_encounter, SUF)
#define ERR rm_conjunction_error_detail *d

/* Encounter and radius arguments (the last k measured inputs follow the five encounter fields). */
#define CASE_E1(N, name) \
  case N: return FNU(name)((const ME *)b, b[5], (void *)o, d);
#define CASE_E2(N, name) \
  case N: return FNU(name)((const ME *)b, b[5], b[6], (void *)o, d);
#define CASE_M1(N, name) case N: return FNU(name)(b[0], (void *)o, d);
#define CASE_M2(N, name) case N: return FNU(name)(b[0], b[1], (void *)o, d);
#define CASE_M3(N, name) case N: return FNU(name)(b[0], b[1], b[2], (void *)o, d);
#define CASE_M4(N, name) case N: return FNU(name)(b[0], b[1], b[2], b[3], (void *)o, d);

/* b: measured inputs in the plain order; o: up to three measured outputs. */
static int32_t DISPATCH_U(int fn, const MT *b, MO *o, ERR) {
  switch (fn) {
    CASE_M3(0, principal_2d)
    CASE_E1(1, pc_small_radius)
    CASE_E1(2, pc_max_small_radius)
    CASE_E1(3, pc_orientation_bounds)
    CASE_E1(4, pc_max_major_axis)
    CASE_E1(5, pc_max_orientation_scale)
    CASE_E2(6, pc_small_radius_scaled)
    CASE_E2(7, pc_dilution_scales)
    CASE_E1(8, pc_chan)
    CASE_E1(9, pc_foster)
    CASE_E1(10, pc_equal_area_square)
    CASE_M2(11, normal_interval)
    CASE_M2(12, normal_centred)
    CASE_M1(13, normal_upper_tail)
    CASE_M1(14, normal_upper_quantile)
    CASE_M1(15, normal_quantile)
    CASE_M4(16, apsis_gap)
    CASE_M3(17, encounter_duration)
    default: return RM_CONJUNCTION_INVALID_INPUT;
  }
}

#undef CAT_
#undef CAT
#undef FNU
#undef MT
#undef MO
#undef ME
#undef ERR
#undef CASE_E1
#undef CASE_E2
#undef CASE_M1
#undef CASE_M2
#undef CASE_M3
#undef CASE_M4
