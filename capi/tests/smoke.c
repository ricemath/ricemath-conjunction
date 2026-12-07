/* C99 ABI smoke checks for both public floating precisions. */
#include "ricemath_conjunction.h"
#include <math.h>
#include <stdio.h>
#include <string.h>

static unsigned int checks;
static int failed;

static void check(int ok, const char *text)
{
    ++checks;
    if (!ok) {
        (void)fprintf(stderr, "FAILED: %s\n", text);
        failed = 1;
    }
}
#define CHECK(x) check((x), #x)
static int in_range(double value, double lo, double hi)
{
    return value >= lo && value <= hi;
}
#define RANGE(x, lo, hi) CHECK(in_range((double)(x), (double)(lo), (double)(hi)))

static void error_output(int32_t actual, int32_t code, const void *out, size_t size, const char *text)
{
    const unsigned char *bytes = out;
    size_t i = 0;
    check(actual == code, text);
    while (i < size && bytes[i] == 0x5a) { ++i; }
    check(i == size, text);
}
#define ERROR(call, code, out) error_output((call), (code), &(out), sizeof(out), #call)

static int same_bytes(const void *left, const void *right, size_t size)
{
    return memcmp(left, right, size) == 0;
}

static void layouts_f64(void)
{
    CHECK(sizeof(rm_conjunction_state) == 48); CHECK(offsetof(rm_conjunction_state, v) == 24);
    CHECK(sizeof(rm_conjunction_cov3) == 48); CHECK(offsetof(rm_conjunction_cov3, zz) == 40);
    CHECK(sizeof(rm_conjunction_encounter) == 40); CHECK(offsetof(rm_conjunction_encounter, szz) == 32);
    CHECK(sizeof(rm_conjunction_approach) == 24); CHECK(offsetof(rm_conjunction_approach, speed) == 16);
    CHECK(sizeof(rm_conjunction_principal2) == 24); CHECK(offsetof(rm_conjunction_principal2, angle) == 16);
    CHECK(sizeof(rm_conjunction_frame) == 72); CHECK(offsetof(rm_conjunction_frame, z) == 48);
    CHECK(sizeof(rm_conjunction_pc_max) == 16); CHECK(offsetof(rm_conjunction_pc_max, k) == 8);
}

static void valid_geometry_f64(void)
{
    const rm_conjunction_state a1 = {{0, 0, 0}, {0, 0, 0}};
    const rm_conjunction_state a2 = {{10, 3, 0}, {-2, 0, 0}};
    const rm_conjunction_state s = {{7000, 0, 0}, {0, 7.5, 0}};
    const rm_conjunction_cov3 c = {1, 0, 0, 2, 0, 3};
    const rm_conjunction_cov3 identity = {1, 0, 0, 1, 0, 1};
    rm_conjunction_approach a = {0, 0, 0};
    rm_conjunction_frame frame = {{0, 0, 0}, {0, 0, 0}, {0, 0, 0}};
    rm_conjunction_cov3 rotated = {0, 0, 0, 0, 0, 0};
    rm_conjunction_encounter plane = {0, 0, 0, 0, 0};
    CHECK(rm_conjunction_closest_approach(&a1, &a2, &a, NULL) == 0);
    RANGE(a.t, 5, 5); RANGE(a.miss, 3, 3); RANGE(a.speed, 2, 2);
    CHECK(rm_conjunction_encounter_frame(&a1, &a2, &frame, NULL) == 0);
    CHECK(isfinite(frame.x[0]) && isfinite(frame.x[1]) && isfinite(frame.x[2]));
    CHECK(isfinite(frame.y[0]) && isfinite(frame.y[1]) && isfinite(frame.y[2]));
    CHECK(isfinite(frame.z[0]) && isfinite(frame.z[1]) && isfinite(frame.z[2]));
    CHECK(rm_conjunction_rtn_frame(&s, &frame, NULL) == 0);
    RANGE(frame.x[0], 1, 1); RANGE(frame.x[1], 0, 0); RANGE(frame.x[2], 0, 0);
    RANGE(frame.y[0], 0, 0); RANGE(frame.y[1], 1, 1); RANGE(frame.y[2], 0, 0);
    RANGE(frame.z[0], 0, 0); RANGE(frame.z[1], 0, 0); RANGE(frame.z[2], 1, 1);
    CHECK(rm_conjunction_cov_rtn_to_inertial(&s, &c, &rotated, NULL) == 0);
    RANGE(rotated.xx, 1, 1); RANGE(rotated.xy, 0, 0); RANGE(rotated.xz, 0, 0);
    RANGE(rotated.yy, 2, 2); RANGE(rotated.yz, 0, 0); RANGE(rotated.zz, 3, 3);
    CHECK(rm_conjunction_cov_inertial_to_rtn(&s, &c, &rotated, NULL) == 0);
    RANGE(rotated.xx, 1, 1); RANGE(rotated.xy, 0, 0); RANGE(rotated.xz, 0, 0);
    RANGE(rotated.yy, 2, 2); RANGE(rotated.yz, 0, 0); RANGE(rotated.zz, 3, 3);
    CHECK(rm_conjunction_encounter_plane(&a1, &a2, &identity, &identity, &plane, NULL) == 0);
    CHECK(isfinite(plane.xm) && isfinite(plane.zm) && isfinite(plane.sxx));
    CHECK(isfinite(plane.sxz) && isfinite(plane.szz));
}

static void valid_scalars_f64(void)
{
    const rm_conjunction_encounter e = {3, 0, 9, 0, 1};
    const rm_conjunction_encounter f = {0.5, 0, 1, 0, 1};
    rm_conjunction_principal2 principal = {0, 0, 0};
    rm_conjunction_pc_max maximum = {0, 0};
    rm_conjunction_pair pair = {0, 0};
    double value = 0;
    CHECK(rm_conjunction_principal_2d(4, 1, 2, &principal, NULL) == 0);
    CHECK(isfinite(principal.var_major) && isfinite(principal.var_minor) && isfinite(principal.angle));
    CHECK(rm_conjunction_mahalanobis_2d(&e, &value, NULL) == 0);
    RANGE(value, 1, 1);
    CHECK(rm_conjunction_pc_small_radius(&e, 0.3, &value, NULL) == 0); RANGE(value, 0, 1);
    CHECK(rm_conjunction_pc_foster(&f, 0.3, &value, NULL) == 0); RANGE(value, 0, 1);
    CHECK(rm_conjunction_pc_chan(&f, 0.3, &value, NULL) == 0); RANGE(value, 0, 1);
    CHECK(rm_conjunction_pc_equal_area_square(&f, 0.3, &value, NULL) == 0); RANGE(value, 0, 1);
    CHECK(rm_conjunction_normal_interval(-1, 1, &value, NULL) == 0); RANGE(value, 0, 1);
    CHECK(rm_conjunction_normal_centred(0, 1, &value, NULL) == 0); RANGE(value, 0, 1);
    CHECK(rm_conjunction_pc_max_small_radius(&e, 0.3, &maximum, NULL) == 0);
    CHECK(rm_conjunction_pc_orientation_bounds(&e, 0.3, &pair, NULL) == 0); CHECK(pair.lo <= pair.hi);
    CHECK(rm_conjunction_pc_max_major_axis(&e, 0.3, &maximum, NULL) == 0);
    CHECK(rm_conjunction_pc_max_orientation_scale(&e, 0.3, &maximum, NULL) == 0);
    CHECK(rm_conjunction_pc_small_radius_scaled(&e, 0.3, 1, &value, NULL) == 0); RANGE(value, 0, 1);
    CHECK(rm_conjunction_pc_dilution_scales(&e, 0.3, 0.001, &pair, NULL) == 0);
    CHECK(rm_conjunction_normal_upper_tail(0, &value, NULL) == 0); RANGE(value, 0.49, 0.51);
    CHECK(rm_conjunction_normal_upper_quantile(0.5, &value, NULL) == 0); RANGE(value, -0.01, 0.01);
    CHECK(rm_conjunction_normal_quantile(0.5, &value, NULL) == 0); RANGE(value, -0.01, 0.01);
    CHECK(isfinite(maximum.pc) && isfinite(maximum.k));
    CHECK(rm_conjunction_apsis_gap(7000, 0, 7100, 0, &value, NULL) == 0);
    RANGE(value, 100, 100);
    CHECK(rm_conjunction_encounter_duration(2, 7, 1, &value, NULL) == 0);
    RANGE(value, 0, 0);
}

static void errors_geometry_f64(void)
{
    const rm_conjunction_state a1 = {{0, 0, 0}, {0, 0, 0}};
    const rm_conjunction_state a2 = {{10, 3, 0}, {-2, 0, 0}};
    const rm_conjunction_state s = {{7000, 0, 0}, {0, 7.5, 0}};
    const rm_conjunction_state nan_state = {{NAN, 0, 0}, {0, 0, 0}};
    const rm_conjunction_cov3 identity = {1, 0, 0, 1, 0, 1};
    const rm_conjunction_cov3 b = {1, 2, 0, 1, 0, 1};
    const rm_conjunction_cov3 negative = {-1, 0, 0, 1, 0, 1};
    const rm_conjunction_cov3 nan_cov = {NAN, 0, 0, 1, 0, 1};
    rm_conjunction_approach a;
    rm_conjunction_frame frame;
    rm_conjunction_cov3 c;
    rm_conjunction_encounter plane;
    (void)memset(&a, 0x5a, sizeof(a)); (void)memset(&frame, 0x5a, sizeof(frame));
    (void)memset(&c, 0x5a, sizeof(c)); (void)memset(&plane, 0x5a, sizeof(plane));
    ERROR(rm_conjunction_closest_approach(&a1, &a1, &a, NULL), 2, a);
    ERROR(rm_conjunction_closest_approach(&nan_state, &a2, &a, NULL), 257, a);
    ERROR(rm_conjunction_closest_approach(&a1, &nan_state, &a, NULL), 513, a);
    ERROR(rm_conjunction_closest_approach(NULL, NULL, NULL, NULL), 260, a);
    ERROR(rm_conjunction_closest_approach(&a1, NULL, &a, NULL), 516, a);
    ERROR(rm_conjunction_closest_approach(&a1, &a2, NULL, NULL), 772, a);
    ERROR(rm_conjunction_rtn_frame(&a1, &frame, NULL), 2, frame);
    ERROR(rm_conjunction_rtn_frame(&nan_state, &frame, NULL), 257, frame);
    ERROR(rm_conjunction_rtn_frame(NULL, &frame, NULL), 260, frame);
    ERROR(rm_conjunction_rtn_frame(&s, NULL, NULL), 516, frame);
    ERROR(rm_conjunction_cov_rtn_to_inertial(&a1, &identity, &c, NULL), 2, c);
    ERROR(rm_conjunction_cov_rtn_to_inertial(&nan_state, &identity, &c, NULL), 257, c);
    ERROR(rm_conjunction_cov_rtn_to_inertial(&s, &negative, &c, NULL), 513, c);
    ERROR(rm_conjunction_cov_rtn_to_inertial(&s, &nan_cov, &c, NULL), 513, c);
    ERROR(rm_conjunction_cov_rtn_to_inertial(NULL, &identity, &c, NULL), 260, c);
    ERROR(rm_conjunction_cov_rtn_to_inertial(&s, NULL, &c, NULL), 516, c);
    ERROR(rm_conjunction_cov_rtn_to_inertial(&s, &identity, NULL, NULL), 772, c);
    ERROR(rm_conjunction_cov_inertial_to_rtn(&a1, &identity, &c, NULL), 2, c);
    ERROR(rm_conjunction_cov_inertial_to_rtn(&nan_state, &identity, &c, NULL), 257, c);
    ERROR(rm_conjunction_cov_inertial_to_rtn(&s, &negative, &c, NULL), 513, c);
    ERROR(rm_conjunction_cov_inertial_to_rtn(&s, &nan_cov, &c, NULL), 513, c);
    ERROR(rm_conjunction_cov_inertial_to_rtn(NULL, &identity, &c, NULL), 260, c);
    ERROR(rm_conjunction_cov_inertial_to_rtn(&s, NULL, &c, NULL), 516, c);
    ERROR(rm_conjunction_cov_inertial_to_rtn(&s, &identity, NULL, NULL), 772, c);
    ERROR(rm_conjunction_encounter_plane(&a1, &a2, &b, &identity, &plane, NULL), 769, plane);
    ERROR(rm_conjunction_encounter_plane(&a1, &a2, &identity, &b, &plane, NULL), 1025, plane);
    ERROR(rm_conjunction_encounter_plane(&a1, &a2, NULL, &identity, &plane, NULL), 772, plane);
    ERROR(rm_conjunction_encounter_plane(&a1, &a2, &identity, NULL, &plane, NULL), 1028, plane);
    ERROR(rm_conjunction_encounter_plane(&a1, &a2, &identity, &identity, NULL, NULL), 1284, plane);
}

static void errors_scalars_f64(void)
{
    const rm_conjunction_encounter e = {3, 0, 9, 0, 1};
    const rm_conjunction_encounter z = {0, 0, 1, 0, 1};
    const rm_conjunction_encounter singular = {1, 0, 1, 1, 1};
    const rm_conjunction_encounter bad = {3, 0, 0, 0, 1};
    rm_conjunction_principal2 principal;
    rm_conjunction_pc_max maximum;
    double value;
    (void)memset(&principal, 0x5a, sizeof(principal));
    (void)memset(&maximum, 0x5a, sizeof(maximum)); (void)memset(&value, 0x5a, sizeof(value));
    ERROR(rm_conjunction_principal_2d(1, 2, 1, &principal, NULL), 513, principal);
    ERROR(rm_conjunction_principal_2d(1, 0, 1, NULL, NULL), 1028, principal);
    ERROR(rm_conjunction_mahalanobis_2d(&singular, &value, NULL), 257, value);
    ERROR(rm_conjunction_mahalanobis_2d(NULL, &value, NULL), 260, value);
    ERROR(rm_conjunction_mahalanobis_2d(&e, NULL, NULL), 516, value);
    ERROR(rm_conjunction_pc_chan(&bad, 0.3, &value, NULL), 257, value);
    ERROR(rm_conjunction_pc_small_radius(&e, 0, &value, NULL), 513, value);
    ERROR(rm_conjunction_pc_small_radius(&e, 1, NULL, NULL), 772, value);
    ERROR(rm_conjunction_pc_foster(&e, 0, &value, NULL), 513, value);
    ERROR(rm_conjunction_pc_max_small_radius(&z, 1, &maximum, NULL), 2, maximum);
    ERROR(rm_conjunction_normal_interval(1, -1, &value, NULL), 513, value);
    ERROR(rm_conjunction_normal_interval(NAN, 0, &value, NULL), 257, value);
    ERROR(rm_conjunction_normal_centred(0, -1, &value, NULL), 513, value);
    ERROR(rm_conjunction_apsis_gap(7000, 1, 7100, 0, &value, NULL), 513, value);
    ERROR(rm_conjunction_apsis_gap(7000, 0, 7100, 0, NULL, NULL), 1284, value);
    ERROR(rm_conjunction_encounter_duration(1, 0, 1, &value, NULL), 513, value);
}

static void details_f64(void)
{
    const rm_conjunction_encounter bad = {3, 0, 0, 0, 1};
    const rm_conjunction_encounter f = {0.5, 0, 1, 0, 1};
    const rm_conjunction_error_detail zero = {0};
    rm_conjunction_error_detail detail;
    double value = 123;
    (void)memset(&detail, 0x5a, sizeof(detail));
    CHECK(rm_conjunction_pc_chan(&bad, 0.3, &value, &detail) == 257); RANGE(value, 123, 123);
    CHECK(detail.code == 257 && detail.set == 0); CHECK(strcmp(detail.field, "sxx") == 0);
    CHECK(strcmp(detail.reason, "must be finite and greater than 0") == 0);
    CHECK(rm_conjunction_pc_chan(&bad, 0.3, &value, NULL) == 257);
    CHECK(rm_conjunction_pc_chan(&f, 0.3, &value, &detail) == 0);     CHECK(same_bytes(&detail, &zero, sizeof(detail)));
}

static void layouts_f32(void)
{
    CHECK(sizeof(rm_conjunction_state_f32) == 24); CHECK(offsetof(rm_conjunction_state_f32, v) == 12);
    CHECK(sizeof(rm_conjunction_cov3_f32) == 24); CHECK(offsetof(rm_conjunction_cov3_f32, zz) == 20);
    CHECK(sizeof(rm_conjunction_encounter_f32) == 20); CHECK(offsetof(rm_conjunction_encounter_f32, szz) == 16);
    CHECK(sizeof(rm_conjunction_approach_f32) == 12); CHECK(offsetof(rm_conjunction_approach_f32, speed) == 8);
    CHECK(sizeof(rm_conjunction_principal2_f32) == 12); CHECK(offsetof(rm_conjunction_principal2_f32, angle) == 8);
    CHECK(sizeof(rm_conjunction_frame_f32) == 36); CHECK(offsetof(rm_conjunction_frame_f32, z) == 24);
    CHECK(sizeof(rm_conjunction_pc_max_f32) == 8); CHECK(offsetof(rm_conjunction_pc_max_f32, k) == 4);
}

static void valid_geometry_f32(void)
{
    const rm_conjunction_state_f32 a1 = {{0, 0, 0}, {0, 0, 0}};
    const rm_conjunction_state_f32 a2 = {{10, 3, 0}, {-2, 0, 0}};
    const rm_conjunction_state_f32 s = {{7000, 0, 0}, {0, 7.5f, 0}};
    const rm_conjunction_cov3_f32 c = {1, 0, 0, 2, 0, 3};
    const rm_conjunction_cov3_f32 identity = {1, 0, 0, 1, 0, 1};
    rm_conjunction_approach_f32 a = {0, 0, 0};
    rm_conjunction_frame_f32 frame = {{0, 0, 0}, {0, 0, 0}, {0, 0, 0}};
    rm_conjunction_cov3_f32 rotated = {0, 0, 0, 0, 0, 0};
    rm_conjunction_encounter_f32 plane = {0, 0, 0, 0, 0};
    CHECK(rm_conjunction_closest_approach_f32(&a1, &a2, &a, NULL) == 0);
    RANGE(a.t, 5, 5); RANGE(a.miss, 3, 3); RANGE(a.speed, 2, 2);
    CHECK(rm_conjunction_encounter_frame_f32(&a1, &a2, &frame, NULL) == 0);
    CHECK(isfinite(frame.x[0]) && isfinite(frame.x[1]) && isfinite(frame.x[2]));
    CHECK(isfinite(frame.y[0]) && isfinite(frame.y[1]) && isfinite(frame.y[2]));
    CHECK(isfinite(frame.z[0]) && isfinite(frame.z[1]) && isfinite(frame.z[2]));
    CHECK(rm_conjunction_rtn_frame_f32(&s, &frame, NULL) == 0);
    RANGE(frame.x[0], 1, 1); RANGE(frame.x[1], 0, 0); RANGE(frame.x[2], 0, 0);
    RANGE(frame.y[0], 0, 0); RANGE(frame.y[1], 1, 1); RANGE(frame.y[2], 0, 0);
    RANGE(frame.z[0], 0, 0); RANGE(frame.z[1], 0, 0); RANGE(frame.z[2], 1, 1);
    CHECK(rm_conjunction_cov_rtn_to_inertial_f32(&s, &c, &rotated, NULL) == 0);
    RANGE(rotated.xx, 1, 1); RANGE(rotated.xy, 0, 0); RANGE(rotated.xz, 0, 0);
    RANGE(rotated.yy, 2, 2); RANGE(rotated.yz, 0, 0); RANGE(rotated.zz, 3, 3);
    CHECK(rm_conjunction_cov_inertial_to_rtn_f32(&s, &c, &rotated, NULL) == 0);
    RANGE(rotated.xx, 1, 1); RANGE(rotated.xy, 0, 0); RANGE(rotated.xz, 0, 0);
    RANGE(rotated.yy, 2, 2); RANGE(rotated.yz, 0, 0); RANGE(rotated.zz, 3, 3);
    CHECK(rm_conjunction_encounter_plane_f32(&a1, &a2, &identity, &identity, &plane, NULL) == 0);
    CHECK(isfinite(plane.xm) && isfinite(plane.zm) && isfinite(plane.sxx));
    CHECK(isfinite(plane.sxz) && isfinite(plane.szz));
}

static void valid_scalars_f32(void)
{
    const rm_conjunction_encounter_f32 e = {3, 0, 9, 0, 1};
    const rm_conjunction_encounter_f32 f = {0.5f, 0, 1, 0, 1};
    rm_conjunction_principal2_f32 principal = {0, 0, 0};
    rm_conjunction_pc_max_f32 maximum = {0, 0};
    rm_conjunction_pair_f32 pair = {0, 0};
    float value = 0;
    CHECK(rm_conjunction_principal_2d_f32(4, 1, 2, &principal, NULL) == 0);
    CHECK(isfinite(principal.var_major) && isfinite(principal.var_minor) && isfinite(principal.angle));
    CHECK(rm_conjunction_mahalanobis_2d_f32(&e, &value, NULL) == 0);
    RANGE(value, 1, 1);
    CHECK(rm_conjunction_pc_small_radius_f32(&e, 0.3f, &value, NULL) == 0); RANGE(value, 0, 1);
    CHECK(rm_conjunction_pc_foster_f32(&f, 0.3f, &value, NULL) == 0); RANGE(value, 0, 1);
    CHECK(rm_conjunction_pc_chan_f32(&f, 0.3f, &value, NULL) == 0); RANGE(value, 0, 1);
    CHECK(rm_conjunction_pc_equal_area_square_f32(&f, 0.3f, &value, NULL) == 0); RANGE(value, 0, 1);
    CHECK(rm_conjunction_normal_interval_f32(-1, 1, &value, NULL) == 0); RANGE(value, 0, 1);
    CHECK(rm_conjunction_normal_centred_f32(0, 1, &value, NULL) == 0); RANGE(value, 0, 1);
    CHECK(rm_conjunction_pc_max_small_radius_f32(&e, 0.3f, &maximum, NULL) == 0);
    CHECK(rm_conjunction_pc_orientation_bounds_f32(&e, 0.3f, &pair, NULL) == 0); CHECK(pair.lo <= pair.hi);
    CHECK(rm_conjunction_pc_max_major_axis_f32(&e, 0.3f, &maximum, NULL) == 0);
    CHECK(rm_conjunction_pc_max_orientation_scale_f32(&e, 0.3f, &maximum, NULL) == 0);
    CHECK(rm_conjunction_pc_small_radius_scaled_f32(&e, 0.3f, 1.0f, &value, NULL) == 0); RANGE(value, 0, 1);
    CHECK(rm_conjunction_pc_dilution_scales_f32(&e, 0.3f, 0.001f, &pair, NULL) == 0);
    CHECK(rm_conjunction_normal_upper_tail_f32(0.0f, &value, NULL) == 0); RANGE(value, 0.49, 0.51);
    CHECK(rm_conjunction_normal_upper_quantile_f32(0.5f, &value, NULL) == 0); RANGE(value, -0.01, 0.01);
    CHECK(rm_conjunction_normal_quantile_f32(0.5f, &value, NULL) == 0); RANGE(value, -0.01, 0.01);
    CHECK(isfinite(maximum.pc) && isfinite(maximum.k));
    CHECK(rm_conjunction_apsis_gap_f32(7000, 0, 7100, 0, &value, NULL) == 0);
    RANGE(value, 100, 100);
    CHECK(rm_conjunction_encounter_duration_f32(2, 7, 1, &value, NULL) == 0);
    RANGE(value, 0, 0);
}

static void errors_geometry_f32(void)
{
    const rm_conjunction_state_f32 a1 = {{0, 0, 0}, {0, 0, 0}};
    const rm_conjunction_state_f32 a2 = {{10, 3, 0}, {-2, 0, 0}};
    const rm_conjunction_state_f32 s = {{7000, 0, 0}, {0, 7.5f, 0}};
    const rm_conjunction_state_f32 nan_state = {{NAN, 0, 0}, {0, 0, 0}};
    const rm_conjunction_cov3_f32 identity = {1, 0, 0, 1, 0, 1};
    const rm_conjunction_cov3_f32 b = {1, 2, 0, 1, 0, 1};
    const rm_conjunction_cov3_f32 negative = {-1, 0, 0, 1, 0, 1};
    const rm_conjunction_cov3_f32 nan_cov = {NAN, 0, 0, 1, 0, 1};
    rm_conjunction_approach_f32 a;
    rm_conjunction_frame_f32 frame;
    rm_conjunction_cov3_f32 c;
    rm_conjunction_encounter_f32 plane;
    (void)memset(&a, 0x5a, sizeof(a)); (void)memset(&frame, 0x5a, sizeof(frame));
    (void)memset(&c, 0x5a, sizeof(c)); (void)memset(&plane, 0x5a, sizeof(plane));
    ERROR(rm_conjunction_closest_approach_f32(&a1, &a1, &a, NULL), 2, a);
    ERROR(rm_conjunction_closest_approach_f32(&nan_state, &a2, &a, NULL), 257, a);
    ERROR(rm_conjunction_closest_approach_f32(&a1, &nan_state, &a, NULL), 513, a);
    ERROR(rm_conjunction_closest_approach_f32(NULL, NULL, NULL, NULL), 260, a);
    ERROR(rm_conjunction_closest_approach_f32(&a1, NULL, &a, NULL), 516, a);
    ERROR(rm_conjunction_closest_approach_f32(&a1, &a2, NULL, NULL), 772, a);
    ERROR(rm_conjunction_rtn_frame_f32(&a1, &frame, NULL), 2, frame);
    ERROR(rm_conjunction_rtn_frame_f32(&nan_state, &frame, NULL), 257, frame);
    ERROR(rm_conjunction_rtn_frame_f32(NULL, &frame, NULL), 260, frame);
    ERROR(rm_conjunction_rtn_frame_f32(&s, NULL, NULL), 516, frame);
    ERROR(rm_conjunction_cov_rtn_to_inertial_f32(&a1, &identity, &c, NULL), 2, c);
    ERROR(rm_conjunction_cov_rtn_to_inertial_f32(&nan_state, &identity, &c, NULL), 257, c);
    ERROR(rm_conjunction_cov_rtn_to_inertial_f32(&s, &negative, &c, NULL), 513, c);
    ERROR(rm_conjunction_cov_rtn_to_inertial_f32(&s, &nan_cov, &c, NULL), 513, c);
    ERROR(rm_conjunction_cov_rtn_to_inertial_f32(NULL, &identity, &c, NULL), 260, c);
    ERROR(rm_conjunction_cov_rtn_to_inertial_f32(&s, NULL, &c, NULL), 516, c);
    ERROR(rm_conjunction_cov_rtn_to_inertial_f32(&s, &identity, NULL, NULL), 772, c);
    ERROR(rm_conjunction_cov_inertial_to_rtn_f32(&a1, &identity, &c, NULL), 2, c);
    ERROR(rm_conjunction_cov_inertial_to_rtn_f32(&nan_state, &identity, &c, NULL), 257, c);
    ERROR(rm_conjunction_cov_inertial_to_rtn_f32(&s, &negative, &c, NULL), 513, c);
    ERROR(rm_conjunction_cov_inertial_to_rtn_f32(&s, &nan_cov, &c, NULL), 513, c);
    ERROR(rm_conjunction_cov_inertial_to_rtn_f32(NULL, &identity, &c, NULL), 260, c);
    ERROR(rm_conjunction_cov_inertial_to_rtn_f32(&s, NULL, &c, NULL), 516, c);
    ERROR(rm_conjunction_cov_inertial_to_rtn_f32(&s, &identity, NULL, NULL), 772, c);
    ERROR(rm_conjunction_encounter_plane_f32(&a1, &a2, &b, &identity, &plane, NULL), 769, plane);
    ERROR(rm_conjunction_encounter_plane_f32(&a1, &a2, &identity, &b, &plane, NULL), 1025, plane);
    ERROR(rm_conjunction_encounter_plane_f32(&a1, &a2, NULL, &identity, &plane, NULL), 772, plane);
    ERROR(rm_conjunction_encounter_plane_f32(&a1, &a2, &identity, NULL, &plane, NULL), 1028, plane);
    ERROR(rm_conjunction_encounter_plane_f32(&a1, &a2, &identity, &identity, NULL, NULL), 1284, plane);
}

static void errors_scalars_f32(void)
{
    const rm_conjunction_encounter_f32 e = {3, 0, 9, 0, 1};
    const rm_conjunction_encounter_f32 z = {0, 0, 1, 0, 1};
    const rm_conjunction_encounter_f32 singular = {1, 0, 1, 1, 1};
    const rm_conjunction_encounter_f32 bad = {3, 0, 0, 0, 1};
    rm_conjunction_principal2_f32 principal;
    rm_conjunction_pc_max_f32 maximum;
    float value;
    (void)memset(&principal, 0x5a, sizeof(principal));
    (void)memset(&maximum, 0x5a, sizeof(maximum)); (void)memset(&value, 0x5a, sizeof(value));
    ERROR(rm_conjunction_principal_2d_f32(1, 2, 1, &principal, NULL), 513, principal);
    ERROR(rm_conjunction_principal_2d_f32(1, 0, 1, NULL, NULL), 1028, principal);
    ERROR(rm_conjunction_mahalanobis_2d_f32(&singular, &value, NULL), 257, value);
    ERROR(rm_conjunction_mahalanobis_2d_f32(NULL, &value, NULL), 260, value);
    ERROR(rm_conjunction_mahalanobis_2d_f32(&e, NULL, NULL), 516, value);
    ERROR(rm_conjunction_pc_chan_f32(&bad, 0.3f, &value, NULL), 257, value);
    ERROR(rm_conjunction_pc_small_radius_f32(&e, 0, &value, NULL), 513, value);
    ERROR(rm_conjunction_pc_small_radius_f32(&e, 1, NULL, NULL), 772, value);
    ERROR(rm_conjunction_pc_foster_f32(&e, 0, &value, NULL), 513, value);
    ERROR(rm_conjunction_pc_max_small_radius_f32(&z, 1, &maximum, NULL), 2, maximum);
    ERROR(rm_conjunction_normal_interval_f32(1, -1, &value, NULL), 513, value);
    ERROR(rm_conjunction_normal_interval_f32(NAN, 0, &value, NULL), 257, value);
    ERROR(rm_conjunction_normal_centred_f32(0, -1, &value, NULL), 513, value);
    ERROR(rm_conjunction_apsis_gap_f32(7000, 1, 7100, 0, &value, NULL), 513, value);
    ERROR(rm_conjunction_apsis_gap_f32(7000, 0, 7100, 0, NULL, NULL), 1284, value);
    ERROR(rm_conjunction_encounter_duration_f32(1, 0, 1, &value, NULL), 513, value);
}

static void details_f32(void)
{
    const rm_conjunction_encounter_f32 bad = {3, 0, 0, 0, 1};
    const rm_conjunction_encounter_f32 f = {0.5f, 0, 1, 0, 1};
    const rm_conjunction_error_detail zero = {0};
    rm_conjunction_error_detail detail;
    float value = 123;
    (void)memset(&detail, 0x5a, sizeof(detail));
    CHECK(rm_conjunction_pc_chan_f32(&bad, 0.3f, &value, &detail) == 257); RANGE(value, 123, 123);
    CHECK(detail.code == 257 && detail.set == 0); CHECK(strcmp(detail.field, "sxx") == 0);
    CHECK(strcmp(detail.reason, "must be finite and greater than 0") == 0);
    CHECK(rm_conjunction_pc_chan_f32(&bad, 0.3f, &value, NULL) == 257);
    CHECK(rm_conjunction_pc_chan_f32(&f, 0.3f, &value, &detail) == 0);     CHECK(same_bytes(&detail, &zero, sizeof(detail)));
}

static void rtn_and_ellipsoid_exports(void)
{
    const rm_conjunction_state s1 = {{7000, 0, 0}, {0, 7.5, 0}};
    const rm_conjunction_state s2 = {{7010, 3, 0}, {-2, 7.5, 0}};
    const rm_conjunction_cov3 identity = {1, 0, 0, 1, 0, 1};
    const rm_conjunction_vec3 dr = {10, 0, 0};
    const rm_conjunction_vec3 dv = {-1, 0, 0};
    const rm_conjunction_vec3 axes = {2, 2, 2};
    rm_conjunction_state rel = {{0, 0, 0}, {0, 0, 0}};
    rm_conjunction_encounter plane = {0, 0, 0, 0, 0};
    rm_conjunction_vec3 miss = {0, 0, 0};
    rm_conjunction_pair pair = {0, 0};
    double value = 0;
    CHECK(sizeof(rm_conjunction_vec3) == 24);
    CHECK(offsetof(rm_conjunction_vec3, y) == sizeof(double));
    CHECK(offsetof(rm_conjunction_vec3, z) == 2 * sizeof(double));
    CHECK(sizeof(rm_conjunction_pair) == 2 * sizeof(double));
    CHECK(offsetof(rm_conjunction_pair, hi) == sizeof(double));
    CHECK(rm_conjunction_ellipsoid_entry_exit(&dr, &dv, &axes, &pair, NULL) == 0); RANGE(pair.lo, 7.9, 8.1); RANGE(pair.hi, 11.9, 12.1);
    CHECK(rm_conjunction_ellipsoid_duration(&dr, &dv, &axes, &value, NULL) == 0); RANGE(value, 3.9, 4.1);
    CHECK(rm_conjunction_encounter_plane_rtn(&s1, &s2, &identity, &identity, &plane, NULL) == 0);
    CHECK(isfinite(plane.xm) && isfinite(plane.zm) && isfinite(plane.sxx));
    CHECK(rm_conjunction_relative_state_rtn(&s1, &s2, &rel, NULL) == 0); RANGE(rel.r[0], 10, 10); RANGE(rel.v[0], -2, -2);
    CHECK(rm_conjunction_miss_vector_rtn(&s1, &s2, &miss, NULL) == 0); CHECK(isfinite(miss.x) && isfinite(miss.y) && isfinite(miss.z));
    CHECK(rm_conjunction_miss_vector_rtn(NULL, &s2, &miss, NULL) == 4 + 256);
}

static void rtn_and_ellipsoid_exports_f32(void)
{
    const rm_conjunction_state_f32 s1 = {{7000, 0, 0}, {0, 7.5f, 0}};
    const rm_conjunction_state_f32 s2 = {{7010, 3, 0}, {-2, 7.5f, 0}};
    const rm_conjunction_cov3_f32 identity = {1, 0, 0, 1, 0, 1};
    const rm_conjunction_vec3_f32 dr = {10, 0, 0};
    const rm_conjunction_vec3_f32 dv = {-1, 0, 0};
    const rm_conjunction_vec3_f32 axes = {2, 2, 2};
    rm_conjunction_state_f32 rel = {{0, 0, 0}, {0, 0, 0}};
    rm_conjunction_encounter_f32 plane = {0, 0, 0, 0, 0};
    rm_conjunction_vec3_f32 miss = {0, 0, 0};
    rm_conjunction_pair_f32 pair = {0, 0};
    float value = 0;
    CHECK(sizeof(rm_conjunction_vec3_f32) == 12);
    CHECK(offsetof(rm_conjunction_vec3_f32, y) == sizeof(float));
    CHECK(offsetof(rm_conjunction_vec3_f32, z) == 2 * sizeof(float));
    CHECK(sizeof(rm_conjunction_pair_f32) == 2 * sizeof(float));
    CHECK(offsetof(rm_conjunction_pair_f32, hi) == sizeof(float));
    CHECK(rm_conjunction_ellipsoid_entry_exit_f32(&dr, &dv, &axes, &pair, NULL) == 0); RANGE(pair.lo, 7.9, 8.1); RANGE(pair.hi, 11.9, 12.1);
    CHECK(rm_conjunction_ellipsoid_duration_f32(&dr, &dv, &axes, &value, NULL) == 0); RANGE(value, 3.9, 4.1);
    CHECK(rm_conjunction_encounter_plane_rtn_f32(&s1, &s2, &identity, &identity, &plane, NULL) == 0);
    CHECK(isfinite(plane.xm) && isfinite(plane.zm) && isfinite(plane.sxx));
    CHECK(rm_conjunction_relative_state_rtn_f32(&s1, &s2, &rel, NULL) == 0); RANGE(rel.r[0], 10, 10); RANGE(rel.v[0], -2, -2);
    CHECK(rm_conjunction_miss_vector_rtn_f32(&s1, &s2, &miss, NULL) == 0); CHECK(isfinite(miss.x) && isfinite(miss.y) && isfinite(miss.z));
}

static void fixed_exports(void)
{
    CHECK(sizeof(rm_conjunction_error_detail) == 208); CHECK(offsetof(rm_conjunction_error_detail, code) == 0);
    CHECK(offsetof(rm_conjunction_error_detail, set) == 4); CHECK(offsetof(rm_conjunction_error_detail, expected) == 8);
    CHECK(offsetof(rm_conjunction_error_detail, found) == 16); CHECK(offsetof(rm_conjunction_error_detail, index) == 24);
    CHECK(offsetof(rm_conjunction_error_detail, expected_value) == 32); CHECK(offsetof(rm_conjunction_error_detail, found_value) == 40);
    CHECK(offsetof(rm_conjunction_error_detail, field) == 48); CHECK(offsetof(rm_conjunction_error_detail, reason) == 80);
    CHECK(rm_conjunction_error_kind(769) == 1);
    CHECK(strcmp(rm_conjunction_error_kind_name(0), "ok") == 0);
    CHECK(strcmp(rm_conjunction_error_kind_name(769), "invalid_input") == 0);
    CHECK(strcmp(rm_conjunction_error_kind_name(2), "no_value") == 0);
    CHECK(strcmp(rm_conjunction_error_kind_name(3), "no_convergence") == 0);
    CHECK(strcmp(rm_conjunction_error_kind_name(260), "null_pointer") == 0);
    CHECK(strcmp(rm_conjunction_error_kind_name(5), "panic") == 0);
    CHECK(strcmp(rm_conjunction_error_kind_name(6), "unknown_error") == 0);
    CHECK(strcmp(rm_conjunction_error_kind_name(99), "unknown") == 0);
    CHECK(rm_conjunction_version() != NULL);
    CHECK(rm_conjunction_version()[0] != '\0');
}

int main(void)
{
    fixed_exports();
    rtn_and_ellipsoid_exports(); rtn_and_ellipsoid_exports_f32();
    layouts_f64(); valid_geometry_f64(); valid_scalars_f64();
    errors_geometry_f64(); errors_scalars_f64(); details_f64();
    layouts_f32(); valid_geometry_f32(); valid_scalars_f32();
    errors_geometry_f32(); errors_scalars_f32(); details_f32();
    (void)printf("%u checks\n", checks);
    return failed;
}
