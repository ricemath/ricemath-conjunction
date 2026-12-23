/* Units: km and seconds; covariance entries are in km squared. */
#include "ricemath_conjunction_uncertain.h"
#include <inttypes.h>
#include <stdio.h>

static int checked(int32_t code)
{
    if (code == RM_CONJUNCTION_OK) { return 1; }
    (void)fprintf(stderr, "unexpected status: %" PRId32 "\n", code);
    return 0;
}

int main(void)
{
    const rm_conjunction_state s1 = {{7000, 0, 0}, {0, 7.5, 0}};
    const rm_conjunction_state s2 = {{7000.1, 0.5, -0.2}, {0, -7.4, 0.3}};
    const rm_conjunction_cov3 c = {1, 0, 0, 1, 0, 1};
    const rm_conjunction_encounter e = {0.5, 0, 1, 0, 1};
    const rm_conjunction_encounter_f32 ef = {0.5f, 0, 1, 0, 1};
    rm_conjunction_approach a;
    rm_conjunction_encounter plane;
    rm_conjunction_frame frame;
    rm_conjunction_pc_max maximum;
    rm_conjunction_error_detail detail;
    const rm_measured_encounter me = {{0.5, 0.01}, {0, 0.01}, {1, 0.01}, {0, 0.001}, {1, 0.01}};
    rm_measured_out measured;
    double pc;
    float pcf;
    int32_t code;
    if (!checked(rm_conjunction_closest_approach(&s1, &s2, &a, NULL))) { return 1; }
    (void)printf("closest_approach: %.12g %.12g %.12g\n", a.t, a.miss, a.speed);
    if (!checked(rm_conjunction_encounter_plane(&s1, &s2, &c, &c, &plane, NULL))) { return 1; }
    (void)printf("encounter_plane: %.12g %.12g %.12g %.12g %.12g\n",
                 plane.xm, plane.zm, plane.sxx, plane.sxz, plane.szz);
    if (!checked(rm_conjunction_rtn_frame(&s1, &frame, NULL))) { return 1; }
    (void)printf("rtn_frame y: %.12g %.12g %.12g\n", frame.y[0], frame.y[1], frame.y[2]);
    if (!checked(rm_conjunction_pc_foster(&e, 0.3, &pc, NULL))) { return 1; }
    (void)printf("pc_foster: %.12g\n", pc);
    if (!checked(rm_conjunction_pc_chan(&e, 0.3, &pc, NULL))) { return 1; }
    (void)printf("pc_chan: %.12g\n", pc);
    if (!checked(rm_conjunction_pc_equal_area_square(&e, 0.3, &pc, NULL))) { return 1; }
    (void)printf("pc_equal_area_square: %.12g\n", pc);
    if (!checked(rm_conjunction_pc_max_small_radius(&e, 0.3, &maximum, NULL))) { return 1; }
    (void)printf("pc_max_small_radius: %.12g %.12g\n", maximum.pc, maximum.k);
    if (!checked(rm_conjunction_pc_foster_f32(&ef, 0.3f, &pcf, NULL))) { return 1; }
    (void)printf("pc_foster_f32: %.6g\n", (double)pcf);
    if (!checked(rm_conjunction_pc_foster_u(&me, (rm_measured){0.3, 0.01}, &measured, NULL))) { return 1; }
    /* Inspect note, also when the status is zero: zero is a clean result. */
    (void)printf("pc_foster_u: %.6g %.3g note %" PRId32 "\n", measured.value, measured.std_dev, measured.note);
    code = rm_conjunction_pc_foster(&e, 0, &pc, &detail);
    (void)printf("error: %" PRId32 " %" PRId32 " %s %" PRId32 " %s\n",
                 code, rm_conjunction_error_kind(code), rm_conjunction_error_kind_name(code),
                 code / 256 - 1, detail.field);
    return code == 513 && rm_conjunction_error_kind(code) == 1 && detail.field[0] == 'r' ? 0 : 1;
}
