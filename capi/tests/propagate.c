/* C99 test of the rm_conjunction_*_propagate interface.
 * Usage: propagate tests/data/uncertain_reference.tsv */
#define _POSIX_C_SOURCE 200809L
#include <math.h>
#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "ricemath_conjunction_uncertain.h"

typedef int32_t (*prop_fn)(const double *, const double *, const double *, double *, double *,
                           double *, int32_t *, rm_conjunction_error_detail *);

typedef struct {
    const char *name;
    prop_fn fn;
    int n;
    int m;
    const char *outputs[3];
} entry;

static const entry TABLE[] = {
    {"pc_foster", rm_conjunction_pc_foster_propagate, 6, 1, {"", "", ""}},
    {"pc_chan", rm_conjunction_pc_chan_propagate, 6, 1, {"", "", ""}},
    {"pc_small_radius", rm_conjunction_pc_small_radius_propagate, 6, 1, {"", "", ""}},
    {"principal_2d", rm_conjunction_principal_2d_propagate, 3, 3, {"var_major", "var_minor", "angle"}},
    {"normal_interval", rm_conjunction_normal_interval_propagate, 2, 1, {"", "", ""}},
    {"normal_centred", rm_conjunction_normal_centred_propagate, 2, 1, {"", "", ""}},
    {"normal_upper_tail", rm_conjunction_normal_upper_tail_propagate, 1, 1, {"", "", ""}},
    {"normal_upper_quantile", rm_conjunction_normal_upper_quantile_propagate, 1, 1, {"", "", ""}},
    {"normal_quantile", rm_conjunction_normal_quantile_propagate, 1, 1, {"", "", ""}},
    {"apsis_gap", rm_conjunction_apsis_gap_propagate, 4, 1, {"", "", ""}},
    {"encounter_duration", rm_conjunction_encounter_duration_propagate, 3, 1, {"", "", ""}},
    {"pc_max_small_radius", rm_conjunction_pc_max_small_radius_propagate, 6, 2, {"pc", "k", ""}},
    {"pc_max_major_axis", rm_conjunction_pc_max_major_axis_propagate, 6, 2, {"pc", "k", ""}},
    {"pc_max_orientation_scale", rm_conjunction_pc_max_orientation_scale_propagate, 6, 2, {"pc", "k", ""}},
    {"pc_orientation_bounds", rm_conjunction_pc_orientation_bounds_propagate, 6, 2, {"lo", "hi", ""}},
    {"pc_small_radius_scaled", rm_conjunction_pc_small_radius_scaled_propagate, 7, 1, {"", "", ""}},
    {"pc_dilution_scales", rm_conjunction_pc_dilution_scales_propagate, 7, 2, {"lo", "hi", ""}},
};
#define TABLE_LEN (sizeof TABLE / sizeof TABLE[0])

static int failures = 0;
static void check(int ok, const char *what) {
    if (!ok) {
        failures++;
        (void)fprintf(stderr, "FAIL: %s\n", what);
    }
}
static int close_to(double got, double want) {
    return fabs(got - want) <= 1e-9 * fabs(want) + (want == 0.0 ? 1e-300 : 0.0);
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

/* Scenario: Replay propagation references. */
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
        char *p = line;
        int c = 0;
        char base[64];
        const char *suffix;
        const entry *e;
        double v[8], u[8], g[8], want_u = 0, want_v = 0, corr[64];
        double ov[3], os[3], gr[24];
        int32_t note[3];
        int out = 0, i, j;
        size_t len;
        if (line[0] == '#' || line[0] == '\n') {
            continue;
        }
        cell[c++] = p;
        while (*p != '\0' && c < 7) {
            if (*p == '\t') {
                *p = '\0';
                cell[c++] = p + 1;
            }
            p++;
        }
        if (c < 7) {
            continue;
        }
        len = strlen(cell[0]);
        if (len < 10 || strcmp(cell[0] + len - 10, "_propagate") != 0) {
            continue;
        }
        (void)snprintf(base, sizeof base, "%.*s", (int)(len - 10), cell[0]);
        e = find(base);
        check(e != NULL, "reference row has a C function");
        if (e == NULL) {
            continue;
        }
        suffix = strchr(cell[1], '/');
        for (i = 0; suffix != NULL && i < e->m; i++) {
            if (strcmp(suffix + 1, e->outputs[i]) == 0) {
                out = i;
            }
        }
        check(numbers(cell[2], v, 8) == (size_t)e->n, "value count");
        check(numbers(cell[3], u, 8) == (size_t)e->n, "std_dev count");
        check(numbers(cell[4], g, 8) == (size_t)e->n, "gradient count");
        (void)numbers(cell[5], &want_u, 1);
        (void)numbers(cell[6], &want_v, 1);
        for (i = 0; i < e->n; i++) {
            for (j = 0; j < e->n; j++) {
                corr[i * e->n + j] = 1.0;
            }
        }
        check(e->fn(v, u, strncmp(cell[1], "linked", 6) == 0 ? corr : NULL, ov, os, gr, note, NULL) == 0,
              "replay status");
        check(close_to(ov[out], want_v), "replay value");
        check(close_to(os[out], want_u), "replay std_dev");
        for (i = 0; i < e->n; i++) {
            check(close_to(gr[out * e->n + i], g[i]), "replay gradient");
        }
        rows++;
    }
    (void)fclose(f);
    check(rows >= 30, "replayed at least 30 rows");
}

/* Scenario: Propagate linked and exact inputs. */
static void linked_and_exact(void) {
    const double v[6] = {1, 0.5, 4, 0.5, 2, 1.5};
    const double u[6] = {0.01, 0.01, 0.01, 0.001, 0.01, 0.01};
    const double zero[6] = {0, 0, 0, 0, 0, 0};
    double corr[36], ov, os, gr[6], ov2, os2, gr2[6], sum = 0.0;
    int32_t note;
    int i, j;
    for (i = 0; i < 6; i++) {
        for (j = 0; j < 6; j++) {
            corr[i * 6 + j] = i == j ? 1.0 : 0.25;
        }
    }
    check(rm_conjunction_pc_foster_propagate(v, u, corr, &ov, &os, gr, &note, NULL) == 0, "linked status");
    for (i = 0; i < 6; i++) {
        for (j = 0; j < 6; j++) {
            sum += gr[i] * gr[j] * corr[i * 6 + j] * u[i] * u[j];
        }
    }
    check(fabs(os * os - sum) <= 1e-9 * sum, "variance equals the full gradient sum");
    check(rm_conjunction_pc_foster_propagate(v, u, corr, &ov2, &os2, NULL, &note, NULL) == 0 &&
              memcmp(&ov, &ov2, sizeof ov) == 0 && memcmp(&os, &os2, sizeof os) == 0,
          "NULL gradient leaves the other results unchanged");
    check(rm_conjunction_pc_foster_propagate(v, zero, NULL, &ov2, &os2, gr2, &note, NULL) == 0, "exact status");
    check(os2 == 0.0 && memcmp(&ov, &ov2, sizeof ov) == 0, "exact inputs: zero std_dev, same value");
    for (i = 0; i < 6; i++) {
        check(close_to(gr2[i], gr[i]), "exact inputs keep their derivatives");
    }
}

/* Scenario: Warn at input limits. */
static void near_limit(void) {
    const double v[1] = {0.9995};
    const double u[1] = {0.001};
    double ov, os, gr[1];
    int32_t note = -1;
    check(rm_conjunction_normal_quantile_propagate(v, u, NULL, &ov, &os, gr, &note, NULL) == 0, "near limit status");
    check(note == 1 + 256 * 1, "note kind 1 at position 1");
    check(strstr(rm_conjunction_note_text(note), "near_limit") != NULL, "note text names near_limit");
    check(isfinite(ov) && isfinite(os) && isfinite(gr[0]), "full result returned");
    check(rm_conjunction_note_text(0)[0] == '\0' && rm_conjunction_note_text(999) != NULL, "note text never NULL");
}

/* Scenario: Resolve correlated corners. A nearby seam: apsis perigees equal (q1 = q2). */
static void corners(void) {
    const double v[4] = {2.0, 0.1, 3.0, 0.4};
    const double u[4] = {0.0, 0.0, 0.01, 0.0};
    double ov, os, gr[4];
    int32_t note = -1;
    int i;
    check(rm_conjunction_apsis_gap_propagate(v, u, NULL, &ov, &os, gr, &note, NULL) == 0, "corner status");
    check((note & 255) == 1 && strstr(rm_conjunction_note_text(note), "near_limit") != NULL, "corner reports near_limit");
    check(isfinite(os) && os > 0.0, "corner std_dev is finite and positive");
    for (i = 0; i < 4; i++) {
        check(isfinite(gr[i]), "corner gradient is one complete finite side");
    }
}

static void probe(void) {
    const char *names[4] = {"pc_max_orientation_scale", "pc_max_major_axis", "pc_orientation_bounds", "pc_max_small_radius"};
    int a, k;
    for (a = 0; a < 4; a++) {
        const entry *e = find(names[a]);
        const double v[6] = {1, 0, 1, 0, 1, 0.1};
        const double u[6] = {0, 0, 0.01, 0, 0.01, 0};
        const double ex[6] = {0, 0, 0, 0, 0, 0};
        double ov[2], os[2], gr[12];
        int32_t note[2] = {-1, -1};
        int32_t st = e->fn(v, u, NULL, ov, os, gr, note, NULL);
        (void)fprintf(stderr, "PROBE %s st=%d notes=%d %d\n", names[a], (int)st, (int)note[0], (int)note[1]);
        st = e->fn(v, ex, NULL, ov, os, gr, note, NULL);
        (void)fprintf(stderr, "PROBE exact %s st=%d notes=%d %d\n", names[a], (int)st, (int)note[0], (int)note[1]);
        (void)k;
    }
}
/* Scenario: Handle partial and complete jumps. */
static void jumps(void) {
    const double v[3] = {1.0, 0.0, 1.0};
    const double u[3] = {0.01, 0.0, 0.01};
    const double exact[3] = {0.0, 0.0, 0.0};
    double ov[3] = {7, 7, 7}, os[3] = {7, 7, 7}, gr[9], keep[3] = {7, 7, 7};
    int32_t note[3] = {-1, -1, -1};
    int32_t status = rm_conjunction_principal_2d_propagate(v, u, NULL, ov, os, gr, note, NULL);
    int valid = 0, gone = 0, k;
    check(status == 0, "a partial jump has status zero");
    {
        for (k = 0; k < 3; k++) {
            if ((note[k] & 255) == 2) {
                gone++;
                check(isnan(ov[k]) && isnan(os[k]), "unavailable output is NaN");
            } else {
                valid++;
            }
        }
        check(valid > 0 && gone > 0, "a partial jump keeps valid outputs");
    }
    status = rm_conjunction_principal_2d_propagate(v, exact, NULL, ov, os, gr, note, NULL);
    check(status == RM_CONJUNCTION_UNAVAILABLE, "no valid output: reason-specific error");
    check(ov[0] == 7 && os[0] == 7 && note[0] == -1 && memcmp(ov, keep, sizeof keep) == 0,
          "no output written after a complete jump");
}

/* Scenario: Reject invalid propagation inputs atomically. */
static void invalid(void) {
    const double v[2] = {-1.0, 2.0};
    double bad[2][2] = {{-0.1, 0.0}, {0.0, 0.0}};
    double ov = 5, os = 5, gr[2] = {5, 5};
    int32_t note = 9, status;
    rm_conjunction_error_detail d;
    int k;
    const double specials[3] = {-0.5, INFINITY, NAN};
    check(RM_CONJUNCTION_INVALID_INPUT == 1 && RM_CONJUNCTION_NO_VALUE == 2 && RM_CONJUNCTION_NO_CONVERGENCE == 3 &&
              RM_CONJUNCTION_NULL_POINTER == 4 && RM_CONJUNCTION_PANIC == 5 && RM_CONJUNCTION_UNKNOWN_ERROR == 6 &&
              RM_CONJUNCTION_UNAVAILABLE == 7,
          "error numbers");
    for (k = 0; k < 3; k++) {
        bad[0][0] = 0.0;
        bad[0][1] = specials[k];
        status = rm_conjunction_normal_interval_propagate(v, bad[0], NULL, &ov, &os, gr, &note, &d);
        check(status == 1 + 256 * 2 && strcmp(d.field, "std_dev") == 0, "invalid std_dev names std_dev");
        check(ov == 5 && os == 5 && gr[0] == 5 && gr[1] == 5 && note == 9, "buffers keep their bytes");
    }
    {
        const double lo_hi[2] = {2.0, 1.0};
        status = rm_conjunction_normal_interval_propagate(lo_hi, bad[1], NULL, &ov, &os, gr, &note, &d);
        check((status & 255) == 1 && (status >> 8) == 1, "invalid nominal value is reported");
        check(ov == 5 && os == 5 && gr[0] == 5 && note == 9, "buffers keep their bytes after invalid value");
    }
    status = rm_conjunction_normal_interval_propagate(NULL, bad[1], NULL, &ov, &os, gr, &note, &d);
    check(status == 4 + 256 * 1, "NULL value");
    status = rm_conjunction_normal_interval_propagate(v, bad[1], NULL, &ov, NULL, gr, &note, &d);
    check(status == 4 + 256 * 5, "NULL out_std_dev");
    status = rm_conjunction_normal_interval_propagate(v, bad[1], NULL, &ov, &os, gr, NULL, NULL);
    check(status == 4 + 256 * 7, "NULL note, NULL detail allowed");
    check(ov == 5 && os == 5 && gr[0] == 5 && note == 9, "buffers keep their bytes after NULL pointers");
}

/* Scenario: Propagate concurrently. */
typedef struct {
    double x;
    double want_v;
    double want_s;
    int ok;
} job;
static void *worker(void *arg) {
    job *j = (job *)arg;
    const double u[1] = {0.001};
    int i;
    j->ok = 1;
    for (i = 0; i < 2000; i++) {
        double v[1], ov, os, gr[1];
        int32_t note;
        v[0] = j->x;
        if (rm_conjunction_normal_upper_tail_propagate(v, u, NULL, &ov, &os, gr, &note, NULL) != 0 ||
            ov != j->want_v || os != j->want_s || strcmp(rm_conjunction_note_text(1 + 256), "near_limit: input 1") != 0) {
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
        const double u[1] = {0.001};
        double v[1], gr[1];
        int32_t note;
        v[0] = 0.5 + (double)i;
        jobs[i].x = v[0];
        check(rm_conjunction_normal_upper_tail_propagate(v, u, NULL, &jobs[i].want_v, &jobs[i].want_s, gr, &note, NULL) == 0,
              "reference call");
    }
    for (i = 0; i < 4; i++) {
        check(pthread_create(&t[i], NULL, worker, &jobs[i]) == 0, "thread start");
    }
    for (i = 0; i < 4; i++) {
        (void)pthread_join(t[i], NULL);
        check(jobs[i].ok, "thread results are independent and stable");
    }
}

int main(int argc, char **argv) {
    replay(argc > 1 ? argv[1] : "tests/data/uncertain_reference.tsv");
    linked_and_exact();
    near_limit();
    corners();
    probe();
    jumps();
    invalid();
    concurrent();
    if (failures != 0) {
        (void)fprintf(stderr, "%d failures\n", failures);
        return 1;
    }
    (void)puts("propagate: ok");
    return 0;
}
