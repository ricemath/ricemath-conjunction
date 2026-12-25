/* C99 test of the geometry propagation forms (f64 and f32).
 * Usage: geometry tests/data/uncertain_geometry.tsv
 * Each row of the file is a reference row with a correlated case (rho 0.5) and an independent
 * case (rho 0). The f64 form must agree with the row; the f32 form must agree within the
 * tolerance that its 24-bit inputs allow. The full output covariance is J S J^T from the
 * gradient (the Jacobian) and the input deviations and correlation. */
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "ricemath_conjunction_uncertain.h"

#define MAXN 24
#define MAXM 9

typedef int32_t (*fn64)(const double *, const double *, const double *, double *, double *,
                        double *, int32_t *, rm_conjunction_error_detail *);
typedef int32_t (*fn32)(const float *, const float *, const float *, float *, float *, float *,
                        int32_t *, rm_conjunction_error_detail *);

typedef struct {
    const char *name;
    fn64 wide;
    fn32 narrow;
    int n;
    int m;
} entry;

static const entry TABLE[] = {
    {"closest_approach", rm_conjunction_closest_approach_propagate, rm_conjunction_closest_approach_propagate_f32, 12, 3},
    {"encounter_frame", rm_conjunction_encounter_frame_propagate, rm_conjunction_encounter_frame_propagate_f32, 12, 9},
    {"rtn_frame", rm_conjunction_rtn_frame_propagate, rm_conjunction_rtn_frame_propagate_f32, 6, 9},
    {"cov_rtn_to_inertial", rm_conjunction_cov_rtn_to_inertial_propagate, rm_conjunction_cov_rtn_to_inertial_propagate_f32, 12, 6},
    {"cov_inertial_to_rtn", rm_conjunction_cov_inertial_to_rtn_propagate, rm_conjunction_cov_inertial_to_rtn_propagate_f32, 12, 6},
    {"encounter_plane_rtn", rm_conjunction_encounter_plane_rtn_propagate, rm_conjunction_encounter_plane_rtn_propagate_f32, 24, 5},
    {"encounter_plane", rm_conjunction_encounter_plane_propagate, rm_conjunction_encounter_plane_propagate_f32, 24, 5},
    {"relative_state_rtn", rm_conjunction_relative_state_rtn_propagate, rm_conjunction_relative_state_rtn_propagate_f32, 12, 6},
    {"miss_vector_rtn", rm_conjunction_miss_vector_rtn_propagate, rm_conjunction_miss_vector_rtn_propagate_f32, 12, 3},
    {"mahalanobis_2d", rm_conjunction_mahalanobis_2d_propagate, rm_conjunction_mahalanobis_2d_propagate_f32, 5, 1},
    {"ellipsoid_entry_exit", rm_conjunction_ellipsoid_entry_exit_propagate, rm_conjunction_ellipsoid_entry_exit_propagate_f32, 9, 2},
    {"ellipsoid_duration", rm_conjunction_ellipsoid_duration_propagate, rm_conjunction_ellipsoid_duration_propagate_f32, 9, 1},
};
#define TABLE_LEN (sizeof TABLE / sizeof TABLE[0])

static int failures = 0;
static void check(int ok, const char *what, const char *name) {
    if (!ok) {
        failures++;
        (void)fprintf(stderr, "FAIL: %s (%s)\n", what, name);
    }
}
static size_t numbers(const char *text, double *out, size_t cap) {
    size_t k = 0;
    char *end;
    while (k < cap) {
        double x = strtod(text, &end);
        if (end == text) {
            break;
        }
        out[k++] = x;
        text = end;
    }
    return k;
}
/* Agreement against the largest magnitude of the reference vector, as the Rust tests do. */
static int agree(const double *got, const double *want, int count, double tol) {
    double top = 0.0;
    int i;
    for (i = 0; i < count; i++) {
        top = fmax(top, fabs(want[i]));
    }
    for (i = 0; i < count; i++) {
        if (!(fabs(got[i] - want[i]) <= tol * top + 1e-300)) {
            return 0;
        }
    }
    return 1;
}
/* Covariance J D R D J^T from a Jacobian (m x n), deviations and correlation. */
static void covariance(const double *jac, const double *sd, const double *corr, int n, int m,
                       double *cov) {
    int a;
    int b;
    int i;
    int j;
    for (a = 0; a < m; a++) {
        for (b = 0; b < m; b++) {
            double sum = 0.0;
            for (i = 0; i < n; i++) {
                for (j = 0; j < n; j++) {
                    sum += jac[a * n + i] * sd[i] * corr[i * n + j] * sd[j] * jac[b * n + j];
                }
            }
            cov[a * m + b] = sum;
        }
    }
}
static const entry *find(const char *name) {
    size_t i;
    for (i = 0; i < TABLE_LEN; i++) {
        if (strcmp(TABLE[i].name, name) == 0) {
            return &TABLE[i];
        }
    }
    return NULL;
}

static void run_row(char **cell) {
    const entry *e = find(cell[0]);
    double v[MAXN] = {0};
    double s[MAXN] = {0};
    double rho = 0.0;
    double corr[MAXN * MAXN] = {0};
    double want_v[MAXM] = {0};
    double want_j[MAXM * MAXN] = {0};
    double want_c[MAXM * MAXM] = {0};
    double want_s[MAXM] = {0};
    double ov[MAXM] = {0};
    double os[MAXM] = {0};
    double gr[MAXM * MAXN] = {0};
    double cov[MAXM * MAXM] = {0};
    float fv[MAXN] = {0};
    float fs[MAXN] = {0};
    float fcorr[MAXN * MAXN] = {0};
    float fov[MAXM] = {0};
    float fos[MAXM] = {0};
    float fgr[MAXM * MAXN] = {0};
    double back_v[MAXM] = {0};
    double back_s[MAXM] = {0};
    double back_g[MAXM * MAXN] = {0};
    int32_t note[MAXM];
    size_t jac_count;
    size_t cov_count;
    int i;
    int j;
    check(e != NULL, "the row has a C function", cell[0]);
    if (e == NULL) {
        return;
    }
    (void)numbers(cell[1], &rho, 1);
    jac_count = (size_t)e->m * (size_t)e->n;
    cov_count = (size_t)e->m * (size_t)e->m;
    check(numbers(cell[2], v, MAXN) == (size_t)e->n, "value count", e->name);
    check(numbers(cell[3], s, MAXN) == (size_t)e->n, "std_dev count", e->name);
    check(numbers(cell[4], want_v, MAXM) == (size_t)e->m, "output count", e->name);
    check(numbers(cell[5], want_j, sizeof want_j / sizeof want_j[0]) == jac_count, "jacobian count", e->name);
    check(numbers(cell[6], want_c, sizeof want_c / sizeof want_c[0]) == cov_count, "covariance count", e->name);
    check(numbers(cell[7], want_s, MAXM) == (size_t)e->m, "std_dev_out count", e->name);
    for (i = 0; i < e->n; i++) {
        for (j = 0; j < e->n; j++) {
            corr[i * e->n + j] = (i == j) ? 1.0 : pow(rho, abs(i - j));
        }
    }
    check(e->wide(v, s, rho > 0.0 ? corr : NULL, ov, os, gr, note, NULL) == 0, "f64 status", e->name);
    check(agree(ov, want_v, e->m, 1e-12), "f64 value", e->name);
    check(agree(gr, want_j, e->m * e->n, 1e-6), "f64 jacobian", e->name);
    check(agree(os, want_s, e->m, 1e-6), "f64 std_dev", e->name);
    covariance(gr, s, corr, e->n, e->m, cov);
    check(agree(cov, want_c, e->m * e->m, 1e-6), "f64 full covariance", e->name);
    /* f32: the same row, inputs rounded to float; tolerance for 24-bit inputs and f64 maths. */
    for (i = 0; i < e->n; i++) {
        fv[i] = (float)v[i];
        fs[i] = (float)s[i];
        for (j = 0; j < e->n; j++) {
            fcorr[i * e->n + j] = (float)corr[i * e->n + j];
        }
    }
    check(e->narrow(fv, fs, rho > 0.0 ? fcorr : NULL, fov, fos, fgr, note, NULL) == 0, "f32 status",
          e->name);
    for (i = 0; i < e->m; i++) {
        back_v[i] = (double)fov[i];
        back_s[i] = (double)fos[i];
    }
    for (i = 0; i < e->m * e->n; i++) {
        back_g[i] = (double)fgr[i];
    }
    check(agree(back_v, want_v, e->m, 1e-3), "f32 value", e->name);
    check(agree(back_g, want_j, e->m * e->n, 1e-3), "f32 jacobian", e->name);
    check(agree(back_s, want_s, e->m, 1e-3), "f32 std_dev", e->name);
}

/* Scenario: the seam. A zero miss uses a fallback axis, so a frame has no derivative (status 7);
 * the miss itself is a corner and carries the near_limit note, as in the Rust form. */
static void seam(void) {
    static const double v[12] = {0, 0, 0, 0, 0, 0, 1, 0, 0, 1, 0, 0};
    static const double s[12] = {0};
    double ov[9];
    double os[9];
    double gr[9 * 12];
    int32_t note[9];
    float fv[12];
    static const float fs[12] = {0};
    float fov[9];
    float fos[9];
    float fgr[9 * 12];
    int i;
    check(rm_conjunction_encounter_frame_propagate(v, s, NULL, ov, os, gr, note, NULL) ==
              RM_CONJUNCTION_UNAVAILABLE,
          "f64 frame at zero miss is unavailable", "encounter_frame");
    for (i = 0; i < 12; i++) {
        fv[i] = (float)v[i];
    }
    check(rm_conjunction_encounter_frame_propagate_f32(fv, fs, NULL, fov, fos, fgr, note, NULL) ==
              RM_CONJUNCTION_UNAVAILABLE,
          "f32 frame at zero miss is unavailable", "encounter_frame");
    check(rm_conjunction_closest_approach_propagate(v, s, NULL, ov, os, gr, note, NULL) == 0,
          "f64 miss at zero status", "closest_approach");
    check((note[1] & 255) == RM_CONJUNCTION_NOTE_NEAR_LIMIT, "f64 miss at zero is near_limit",
          "closest_approach");
    check(rm_conjunction_closest_approach_propagate_f32(fv, fs, NULL, fov, fos, fgr, note, NULL) == 0,
          "f32 miss at zero status", "closest_approach");
    check((note[1] & 255) == RM_CONJUNCTION_NOTE_NEAR_LIMIT, "f32 miss at zero is near_limit",
          "closest_approach");
}

int main(int argc, char **argv) {
    static char line[16384];
    FILE *f;
    int rows = 0;
    f = argc < 2 ? NULL : fopen(argv[1], "r");
    if (f == NULL) {
        (void)fprintf(stderr, "usage: geometry reference.tsv\n");
        return 2;
    }
    while (fgets(line, (int)sizeof line, f) != NULL) {
        char *cell[8];
        char *p = line;
        int c = 0;
        if (line[0] == '#') {
            continue;
        }
        cell[c++] = p;
        while (*p != '\0' && c < 8) {
            if (*p == '\t') {
                *p = '\0';
                cell[c++] = p + 1;
            }
            p++;
        }
        if (c == 8) {
            run_row(cell);
            rows++;
        }
    }
    (void)fclose(f);
    check(rows == 2 * (int)TABLE_LEN, "every function has an independent and a correlated row", "all");
    seam();
    if (failures != 0) {
        return 1;
    }
    (void)printf("geometry C test: %d rows ok\n", rows);
    return 0;
}
