/* C99 test of the rm_conjunction_*_u and rm_conjunction_*_f32_u interface.
 * Usage: measured tests/data/uncertain_reference.tsv */
#include <math.h>
#include <pthread.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "ricemath_conjunction_uncertain.h"
#include "ricemath_measured_types.h"

typedef int32_t (*adapter)(const double *, const double *, double *, double *, int32_t *);
typedef int32_t (*prop_fn)(const double *, const double *, const double *, double *, double *, double *,
                           int32_t *, rm_conjunction_error_detail *);
typedef int32_t (*prop32_fn)(const float *, const float *, const float *, float *, float *, float *,
                             int32_t *, rm_conjunction_error_detail *);

static int failures = 0;
static void check(int ok, const char *what) {
    if (!ok) {
        failures++;
        (void)fprintf(stderr, "FAIL: %s\n", what);
    }
}
static int same_bits(double a, double b) {
    uint64_t x;
    uint64_t y;
    memcpy(&x, &a, sizeof x);
    memcpy(&y, &b, sizeof y);
    return x == y;
}
static int same_bits32(float a, float b) {
    uint32_t x;
    uint32_t y;
    memcpy(&x, &a, sizeof x);
    memcpy(&y, &b, sizeof y);
    return x == y;
}
static int close_to(double got, double want) {
    return fabs(got - want) <= 1e-9 * fabs(want) + (want == 0.0 ? 1e-300 : 0.0);
}

/* Adapters: unpack plain arrays into the measured argument list of one function and back. */
#define COPY_OUT(O, NO)                                                                          \
    do {                                                                                         \
        const SUFFIXED_OUT *p_ = (const SUFFIXED_OUT *)&(O);                                     \
        int k_;                                                                                  \
        for (k_ = 0; k_ < (NO); k_++) {                                                          \
            ov[k_] = (double)p_[k_].value;                                                       \
            os[k_] = (double)p_[k_].std_dev;                                                     \
            nt[k_] = p_[k_].note;                                                                \
        }                                                                                        \
    } while (0)
#define ENC(R) {{(R)v[0], (R)u[0]}, {(R)v[1], (R)u[1]}, {(R)v[2], (R)u[2]}, {(R)v[3], (R)u[3]}, {(R)v[4], (R)u[4]}}
#define MEAS(R, I) {(R)v[I], (R)u[I]}

#define DEF_ENC1(NAME, SUF, R, OUT, NO)                                                          \
    static int32_t NAME##SUF##_ad(const double *v, const double *u, double *ov, double *os,      \
                                  int32_t *nt) {                                                 \
        rm_measured_encounter##SUF e = ENC(R);                                                   \
        rm_measured##SUF r = MEAS(R, 5);                                                         \
        OUT##SUF o;                                                                              \
        int32_t s = rm_conjunction_##NAME##SUF##_u(&e, r, &o, NULL);                             \
        if (s == 0) {                                                                            \
            COPY_OUT(o, NO);                                                                     \
        }                                                                                        \
        return s;                                                                                \
    }
#define DEF_ENC2(NAME, SUF, R, OUT, NO)                                                          \
    static int32_t NAME##SUF##_ad(const double *v, const double *u, double *ov, double *os,      \
                                  int32_t *nt) {                                                 \
        rm_measured_encounter##SUF e = ENC(R);                                                   \
        rm_measured##SUF r = MEAS(R, 5);                                                         \
        rm_measured##SUF x = MEAS(R, 6);                                                         \
        OUT##SUF o;                                                                              \
        int32_t s = rm_conjunction_##NAME##SUF##_u(&e, r, x, &o, NULL);                          \
        if (s == 0) {                                                                            \
            COPY_OUT(o, NO);                                                                     \
        }                                                                                        \
        return s;                                                                                \
    }
#define DEF_P1(NAME, SUF, R, OUT, NO)                                                            \
    static int32_t NAME##SUF##_ad(const double *v, const double *u, double *ov, double *os,      \
                                  int32_t *nt) {                                                 \
        rm_measured##SUF a = MEAS(R, 0);                                                         \
        OUT##SUF o;                                                                              \
        int32_t s = rm_conjunction_##NAME##SUF##_u(a, &o, NULL);                                 \
        if (s == 0) {                                                                            \
            COPY_OUT(o, NO);                                                                     \
        }                                                                                        \
        return s;                                                                                \
    }
#define DEF_P2(NAME, SUF, R, OUT, NO)                                                            \
    static int32_t NAME##SUF##_ad(const double *v, const double *u, double *ov, double *os,      \
                                  int32_t *nt) {                                                 \
        rm_measured##SUF a = MEAS(R, 0);                                                         \
        rm_measured##SUF b = MEAS(R, 1);                                                         \
        OUT##SUF o;                                                                              \
        int32_t s = rm_conjunction_##NAME##SUF##_u(a, b, &o, NULL);                              \
        if (s == 0) {                                                                            \
            COPY_OUT(o, NO);                                                                     \
        }                                                                                        \
        return s;                                                                                \
    }
#define DEF_P3(NAME, SUF, R, OUT, NO)                                                            \
    static int32_t NAME##SUF##_ad(const double *v, const double *u, double *ov, double *os,      \
                                  int32_t *nt) {                                                 \
        rm_measured##SUF a = MEAS(R, 0);                                                         \
        rm_measured##SUF b = MEAS(R, 1);                                                         \
        rm_measured##SUF c = MEAS(R, 2);                                                         \
        OUT##SUF o;                                                                              \
        int32_t s = rm_conjunction_##NAME##SUF##_u(a, b, c, &o, NULL);                           \
        if (s == 0) {                                                                            \
            COPY_OUT(o, NO);                                                                     \
        }                                                                                        \
        return s;                                                                                \
    }
#define DEF_P4(NAME, SUF, R, OUT, NO)                                                            \
    static int32_t NAME##SUF##_ad(const double *v, const double *u, double *ov, double *os,      \
                                  int32_t *nt) {                                                 \
        rm_measured##SUF a = MEAS(R, 0);                                                         \
        rm_measured##SUF b = MEAS(R, 1);                                                         \
        rm_measured##SUF c = MEAS(R, 2);                                                         \
        rm_measured##SUF d = MEAS(R, 3);                                                         \
        OUT##SUF o;                                                                              \
        int32_t s = rm_conjunction_##NAME##SUF##_u(a, b, c, d, &o, NULL);                        \
        if (s == 0) {                                                                            \
            COPY_OUT(o, NO);                                                                     \
        }                                                                                        \
        return s;                                                                                \
    }

/* Each function is defined for both precisions; the function name carries the suffix before _u. */
/* Double precision adapters. */
#define SUFFIXED_OUT rm_measured_out
DEF_ENC1(pc_foster, , double, rm_measured_out, 1)
DEF_ENC1(pc_chan, , double, rm_measured_out, 1)
DEF_ENC1(pc_small_radius, , double, rm_measured_out, 1)
DEF_ENC1(pc_equal_area_square, , double, rm_measured_out, 1)
DEF_ENC1(pc_max_small_radius, , double, rm_measured_pc_max_out, 2)
DEF_ENC1(pc_max_major_axis, , double, rm_measured_pc_max_out, 2)
DEF_ENC1(pc_max_orientation_scale, , double, rm_measured_pc_max_out, 2)
DEF_ENC1(pc_orientation_bounds, , double, rm_measured_pair_out, 2)
DEF_ENC2(pc_small_radius_scaled, , double, rm_measured_out, 1)
DEF_ENC2(pc_dilution_scales, , double, rm_measured_pair_out, 2)
DEF_P3(principal_2d, , double, rm_measured_principal2_out, 3)
DEF_P2(normal_interval, , double, rm_measured_out, 1)
DEF_P2(normal_centred, , double, rm_measured_out, 1)
DEF_P1(normal_upper_tail, , double, rm_measured_out, 1)
DEF_P1(normal_upper_quantile, , double, rm_measured_out, 1)
DEF_P1(normal_quantile, , double, rm_measured_out, 1)
DEF_P4(apsis_gap, , double, rm_measured_out, 1)
DEF_P3(encounter_duration, , double, rm_measured_out, 1)
#undef SUFFIXED_OUT
/* Single precision adapters. */
#define SUFFIXED_OUT rm_measured_out_f32
DEF_ENC1(pc_foster, _f32, float, rm_measured_out, 1)
DEF_ENC1(pc_chan, _f32, float, rm_measured_out, 1)
DEF_ENC1(pc_small_radius, _f32, float, rm_measured_out, 1)
DEF_ENC1(pc_equal_area_square, _f32, float, rm_measured_out, 1)
DEF_ENC1(pc_max_small_radius, _f32, float, rm_measured_pc_max_out, 2)
DEF_ENC1(pc_max_major_axis, _f32, float, rm_measured_pc_max_out, 2)
DEF_ENC1(pc_max_orientation_scale, _f32, float, rm_measured_pc_max_out, 2)
DEF_ENC1(pc_orientation_bounds, _f32, float, rm_measured_pair_out, 2)
DEF_ENC2(pc_small_radius_scaled, _f32, float, rm_measured_out, 1)
DEF_ENC2(pc_dilution_scales, _f32, float, rm_measured_pair_out, 2)
DEF_P3(principal_2d, _f32, float, rm_measured_principal2_out, 3)
DEF_P2(normal_interval, _f32, float, rm_measured_out, 1)
DEF_P2(normal_centred, _f32, float, rm_measured_out, 1)
DEF_P1(normal_upper_tail, _f32, float, rm_measured_out, 1)
DEF_P1(normal_upper_quantile, _f32, float, rm_measured_out, 1)
DEF_P1(normal_quantile, _f32, float, rm_measured_out, 1)
DEF_P4(apsis_gap, _f32, float, rm_measured_out, 1)
DEF_P3(encounter_duration, _f32, float, rm_measured_out, 1)
#undef SUFFIXED_OUT

typedef struct {
    const char *name;
    adapter wide;
    adapter narrow;
    int n;
    int m;
    const char *outputs[3];
    prop_fn prop;
    prop32_fn prop32;
} entry;

#define ROW(NAME, N, M, O0, O1, O2)                                                              \
    {#NAME, NAME##_ad, NAME##_f32_ad, N, M, {O0, O1, O2}, rm_conjunction_##NAME##_propagate,    \
     rm_conjunction_##NAME##_propagate_f32}
static const entry TABLE[] = {
    ROW(pc_foster, 6, 1, "", "", ""),
    ROW(pc_chan, 6, 1, "", "", ""),
    ROW(pc_small_radius, 6, 1, "", "", ""),
    {"pc_equal_area_square", pc_equal_area_square_ad, pc_equal_area_square_f32_ad, 6, 1, {"", "", ""}, NULL, NULL},
    ROW(pc_max_small_radius, 6, 2, "pc", "k", ""),
    ROW(pc_max_major_axis, 6, 2, "pc", "k", ""),
    ROW(pc_max_orientation_scale, 6, 2, "pc", "k", ""),
    ROW(pc_orientation_bounds, 6, 2, "lo", "hi", ""),
    ROW(pc_small_radius_scaled, 7, 1, "", "", ""),
    ROW(pc_dilution_scales, 7, 2, "lo", "hi", ""),
    ROW(principal_2d, 3, 3, "var_major", "var_minor", "angle"),
    ROW(normal_interval, 2, 1, "", "", ""),
    ROW(normal_centred, 2, 1, "", "", ""),
    ROW(normal_upper_tail, 1, 1, "", "", ""),
    ROW(normal_upper_quantile, 1, 1, "", "", ""),
    ROW(normal_quantile, 1, 1, "", "", ""),
    ROW(apsis_gap, 4, 1, "", "", ""),
    ROW(encounter_duration, 3, 1, "", "", ""),
};
#define TABLE_LEN (sizeof TABLE / sizeof TABLE[0])

static const entry *find(const char *name) {
    size_t i;
    for (i = 0; i < TABLE_LEN; i++) {
        if (strcmp(TABLE[i].name, name) == 0) {
            return &TABLE[i];
        }
    }
    return NULL;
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
static int split_row(char *line, char **cell) {
    char *p = line;
    int c = 0;
    cell[c++] = p;
    while (*p != '\0' && c < 7) {
        if (*p == '\t') {
            *p = '\0';
            cell[c++] = p + 1;
        }
        p++;
    }
    return c == 7;
}

/* Scenario: Freeze measured layouts. */
static void layouts(void) {
    check(sizeof(rm_measured) == 16 && offsetof(rm_measured, value) == 0 && offsetof(rm_measured, std_dev) == 8,
          "rm_measured layout");
    check(sizeof(rm_measured_out) == 24 && offsetof(rm_measured_out, value) == 0 &&
              offsetof(rm_measured_out, std_dev) == 8 && offsetof(rm_measured_out, note) == 16,
          "rm_measured_out layout");
    check(sizeof(rm_measured_f32) == 8 && offsetof(rm_measured_f32, std_dev) == 4, "rm_measured_f32 layout");
    check(sizeof(rm_measured_out_f32) == 12 && offsetof(rm_measured_out_f32, std_dev) == 4 &&
              offsetof(rm_measured_out_f32, note) == 8,
          "rm_measured_out_f32 layout");
    check(sizeof(((rm_measured_out *)0)->note) == 4, "note is 32 bits");
    check(sizeof(rm_measured_encounter) == 5 * sizeof(rm_measured) &&
              offsetof(rm_measured_encounter, szz) == 4 * sizeof(rm_measured),
          "encounter layout");
    check(sizeof(rm_measured_pc_max_out) == 2 * sizeof(rm_measured_out) &&
              offsetof(rm_measured_pair_out, hi) == sizeof(rm_measured_out) &&
              sizeof(rm_measured_principal2_out_f32) == 3 * sizeof(rm_measured_out_f32),
          "output struct layouts");
}

/* Scenario: Replay measured references, and compare nominal values and deviations with propagation. */
static void same_as_propagation(const entry *e, const double *v, const double *u) {
    double ov[3];
    double os[3];
    int32_t nt[3];
    double pv[3];
    double ps[3];
    double gr[24];
    int32_t pn[3];
    float fv[8];
    float fu[8];
    float fov[3];
    float fos[3];
    float fgr[24];
    int i;
    double wv[3];
    double ws[3];
    int32_t wn[3];
    check(e->wide(v, u, wv, ws, wn) == 0, "measured double status");
    check(e->prop == NULL || e->prop(v, u, NULL, pv, ps, gr, pn, NULL) == 0, "propagate double status");
    for (i = 0; e->prop != NULL && i < e->m; i++) {
        check(same_bits(wv[i], pv[i]) && same_bits(ws[i], ps[i]) && wn[i] == pn[i], e->name);
    }
    for (i = 0; i < e->n; i++) {
        fv[i] = (float)v[i];
        fu[i] = (float)u[i];
    }
    check(e->narrow(v, u, ov, os, nt) == 0, "measured single status");
    check(e->prop32 == NULL || e->prop32(fv, fu, NULL, fov, fos, fgr, pn, NULL) == 0, "propagate single status");
    for (i = 0; e->prop32 != NULL && i < e->m; i++) {
        check(same_bits32((float)ov[i], fov[i]) && same_bits32((float)os[i], fos[i]) && nt[i] == pn[i], e->name);
    }
}
static void replay(const char *path) {
    static char line[16384];
    FILE *f = fopen(path, "r");
    int rows = 0;
    if (f == NULL) {
        check(0, "open the reference file");
        return;
    }
    while (fgets(line, (int)sizeof line, f) != NULL) {
        char *cell[7];
        char base[64];
        const entry *e;
        const char *suffix;
        size_t len;
        double v[8] = {0};
        double u[8] = {0};
        double want_u = 0;
        double want_v = 0;
        double ov[3];
        double os[3];
        int32_t nt[3];
        int out = 0;
        int i;
        if (line[0] == '#' || line[0] == '\n' || !split_row(line, cell)) {
            continue;
        }
        len = strlen(cell[0]);
        if (len < 3 || strcmp(cell[0] + len - 2, "_u") != 0) {
            continue;
        }
        (void)snprintf(base, sizeof base, "%.*s", (int)(len - 2), cell[0]);
        e = find(base);
        check(e != NULL, "reference row has a measured C function");
        if (e == NULL) {
            continue;
        }
        suffix = strchr(cell[1], '/');
        for (i = 0; suffix != NULL && i < e->m; i++) {
            if (strcmp(suffix + 1, e->outputs[i]) == 0) {
                out = i;
            }
        }
        check(numbers(cell[2], v, 8) == (size_t)e->n && numbers(cell[3], u, 8) == (size_t)e->n, "row counts");
        (void)numbers(cell[5], &want_u, 1);
        (void)numbers(cell[6], &want_v, 1);
        check(e->wide(v, u, ov, os, nt) == 0, "replay status");
        check(close_to(ov[out], want_v), "replay value");
        check(close_to(os[out], want_u), "replay std_dev");
        same_as_propagation(e, v, u);
        {
            double zero[8] = {0};
            double xv[3];
            double xs[3];
            int32_t xn[3];
            check(e->wide(v, zero, xv, xs, xn) == 0 && same_bits(xv[out], ov[out]) && xs[out] == 0.0,
                  "exact inputs: same value, zero std_dev");
        }
        rows++;
    }
    (void)fclose(f);
    check(rows >= 20, "replayed at least 20 rows");
}

/* Scenario: Inspect measured result notes. */
static void notes(void) {
    rm_measured_out o = {7, 7, 7};
    rm_measured_out_f32 of = {7, 7, 7};
    rm_measured_pc_max_out m;
    rm_measured_encounter e = {{0.5, 0.01}, {0, 0.01}, {1, 0.01}, {0, 0.001}, {1, 0.01}};
    rm_measured_encounter ex = {{0.5, 0}, {0, 0}, {1, 0}, {0, 0}, {1, 0}};
    rm_measured r = {0.3, 0.001};
    check(rm_conjunction_normal_upper_tail_u((rm_measured){0.5, 0.001}, &o, NULL) == 0 && o.note == 0 &&
              o.std_dev > 0.0,
          "ordinary note is zero");
    check(rm_conjunction_normal_quantile_u((rm_measured){0.9995, 0.001}, &o, NULL) == 0, "near-limit status is zero");
    check(o.note == 1 + 256 * 1 && isfinite(o.value) && isfinite(o.std_dev), "note kind 1 names input 1");
    check(strstr(rm_conjunction_note_text(o.note), "near_limit") != NULL, "note text");
    check(rm_conjunction_normal_quantile_f32_u((rm_measured_f32){0.9995f, 0.001f}, &of, NULL) == 0 &&
              of.note == 1 + 256 * 1,
          "single precision note");
    check(rm_conjunction_pc_max_small_radius_u(&e, r, &m, NULL) == 0 && m.pc.note == 0 && m.k.note == 0, "pc_max notes");
    check(rm_conjunction_pc_foster_u(&ex, (rm_measured){0.3, 0}, &o, NULL) == 0 && o.std_dev == 0.0 && o.note == 0, "exact inputs");
    {
        /* A nearby seam: apsis perigees equal. */
        rm_measured_out g;
        check(rm_conjunction_apsis_gap_u((rm_measured){2.0, 0}, (rm_measured){0.1, 0}, (rm_measured){3.0, 0.01},
                                         (rm_measured){0.4, 0}, &g, NULL) == 0 &&
                  (g.note & 255) == 1 && g.std_dev > 0.0,
              "corner reports near_limit");
    }
}

static int unchanged(const rm_measured_out *a, const rm_measured_out *b, int n) {
    int i;
    for (i = 0; i < n; i++) {
        if (!same_bits(a[i].value, b[i].value) || !same_bits(a[i].std_dev, b[i].std_dev) || a[i].note != b[i].note) {
            return 0;
        }
    }
    return 1;
}

static int principal_unchanged(const rm_measured_principal2_out *a, const rm_measured_principal2_out *b) {
    return unchanged(&a->var_major, &b->var_major, 1) && unchanged(&a->var_minor, &b->var_minor, 1) &&
           unchanged(&a->angle, &b->angle, 1);
}
static int unchanged32(const rm_measured_out_f32 *a, const rm_measured_out_f32 *b) {
    return same_bits32(a->value, b->value) && same_bits32(a->std_dev, b->std_dev) && a->note == b->note;
}

/* Scenario: Protect measured outputs. Sentinels stay unchanged after every failure. */
static void errors(void) {
    rm_measured_out o;
    rm_measured_out keep;
    rm_measured_principal2_out p;
    rm_measured_principal2_out pkeep;
    rm_measured_principal2_out_f32 pf;
    rm_measured_principal2_out_f32 pfkeep;
    rm_conjunction_error_detail d;
    const double specials[3] = {-0.5, INFINITY, NAN};
    rm_measured_encounter e = {{0.5, 0.01}, {0, 0.01}, {1, 0.01}, {0, 0.001}, {1, 0.01}};
    int k;
    int32_t s;
    memset(&o, 0x5a, sizeof o);
    keep = o;
    memset(&p, 0x5a, sizeof p);
    pkeep = p;
    memset(&pf, 0x5a, sizeof pf);
    pfkeep = pf;
    for (k = 0; k < 3; k++) {
        s = rm_conjunction_normal_interval_u((rm_measured){-1, 0}, (rm_measured){2, specials[k]}, &o, &d);
        check(s == 1 + 256 * 2 && strcmp(d.field, "std_dev") == 0, "invalid std_dev names its argument");
        check(unchanged(&o, &keep, 1), "output unchanged after bad std_dev");
    }
    s = rm_conjunction_normal_quantile_u((rm_measured){2.0, 0.1}, &o, &d);
    check(s == 1 + 256 * 1 && strcmp(d.field, "p") == 0 && unchanged(&o, &keep, 1), "nominal out of range");
    s = rm_conjunction_normal_interval_u((rm_measured){2, 0}, (rm_measured){1, 0}, &o, NULL);
    check(s != 0 && unchanged(&o, &keep, 1), "invalid interval");
    s = rm_conjunction_pc_foster_u(&e, (rm_measured){0.3, -1.0}, &o, &d);
    check(s == 1 + 256 * 2 && unchanged(&o, &keep, 1), "bad std_dev of the second argument");
    s = rm_conjunction_pc_foster_u(&e, (rm_measured){0.0, 0.0}, &o, &d);
    check(s == 1 + 256 * 2 && strcmp(d.field, "r") == 0 && unchanged(&o, &keep, 1), "r is zero");
    s = rm_conjunction_pc_foster_u(NULL, (rm_measured){0.3, 0}, &o, &d);
    check(s == 4 + 256 * 1 && strcmp(d.field, "e") == 0 && unchanged(&o, &keep, 1), "NULL e");
    s = rm_conjunction_pc_foster_u(&e, (rm_measured){0.3, 0}, NULL, &d);
    check(s == 4 + 256 * 3, "NULL out");
    s = rm_conjunction_normal_quantile_u((rm_measured){0.5, 0}, NULL, NULL);
    check(s == 4 + 256 * 2, "NULL out and NULL detail");
    /* A jump that leaves no usable output. */
    s = rm_conjunction_principal_2d_u((rm_measured){1.0, 0}, (rm_measured){0.0, 0}, (rm_measured){1.0, 0}, &p, &d);
    check(s == RM_CONJUNCTION_UNAVAILABLE && principal_unchanged(&p, &pkeep), "complete jump");
    s = rm_conjunction_principal_2d_f32_u((rm_measured_f32){1.0f, 0}, (rm_measured_f32){0.0f, 0},
                                          (rm_measured_f32){1.0f, 0}, &pf, NULL);
    check(s == RM_CONJUNCTION_UNAVAILABLE && unchanged32(&pf.var_major, &pfkeep.var_major) && unchanged32(&pf.var_minor, &pfkeep.var_minor) &&
              unchanged32(&pf.angle, &pfkeep.angle),
          "complete jump, single");
}

/* Scenario: Call concurrently with valid and invalid inputs. */
typedef struct {
    double x;
    rm_measured_out want;
    int ok;
} job;
static void *worker(void *arg) {
    job *j = (job *)arg;
    int i;
    j->ok = 1;
    for (i = 0; i < 2000; i++) {
        rm_measured_out o = {0, 0, 0};
        rm_measured_out bad = {1, 2, 3};
        rm_conjunction_error_detail d;
        if (rm_conjunction_normal_upper_tail_u((rm_measured){j->x, 0.001}, &o, NULL) != 0 ||
            !same_bits(o.value, j->want.value) || !same_bits(o.std_dev, j->want.std_dev) || o.note != j->want.note ||
            rm_conjunction_normal_upper_tail_u((rm_measured){j->x, -1.0}, &bad, &d) != 1 + 256 ||
            bad.value != 1.0 || bad.note != 3) {
            j->ok = 0;
        }
    }
    return NULL;
}
static void concurrent(void) {
    pthread_t t[4];
    job jobs[4];
    int i;
    for (i = 0; i < 4; i++) {
        jobs[i].x = 0.5 + (double)i;
        check(rm_conjunction_normal_upper_tail_u((rm_measured){jobs[i].x, 0.001}, &jobs[i].want, NULL) == 0, "reference call");
    }
    for (i = 0; i < 4; i++) {
        check(pthread_create(&t[i], NULL, worker, &jobs[i]) == 0, "thread start");
    }
    for (i = 0; i < 4; i++) {
        (void)pthread_join(t[i], NULL);
        check(jobs[i].ok, "thread results are consistent");
    }
}

/* Scenario: Cover measured C signatures (the table above links all 36 functions) and the plain
 * nominal value. */
static void plain_value(void) {
    rm_conjunction_encounter pe = {0.5, 0, 1, 0, 1};
    rm_measured_encounter me = {{0.5, 0.01}, {0, 0.01}, {1, 0.01}, {0, 0.001}, {1, 0.01}};
    rm_measured_out o;
    double pc;
    check(rm_conjunction_pc_foster(&pe, 0.3, &pc, NULL) == 0, "plain call");
    check(rm_conjunction_pc_foster_u(&me, (rm_measured){0.3, 0.01}, &o, NULL) == 0 && same_bits(o.value, pc),
          "nominal equals the plain result bits");
}

int main(int argc, char **argv) {
    layouts();
    replay(argc > 1 ? argv[1] : "tests/data/uncertain_reference.tsv");
    notes();
    errors();
    concurrent();
    plain_value();
    if (failures != 0) {
        (void)fprintf(stderr, "%d failures\n", failures);
        return 1;
    }
    (void)puts("measured: ok");
    return 0;
}
