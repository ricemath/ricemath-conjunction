/* Checks of the uncertain forms: the reference table, blank deviations, bad deviations and notes.
 * Included by harness.c after operand() and same_bits(). */
typedef XLOPER12 *(*UFn1)(double, double);
typedef XLOPER12 *(*UFn2)(double, double, double, double);
typedef XLOPER12 *(*UFn3)(double, double, double, double, double, double);
typedef XLOPER12 *(*UFn4)(double, double, double, double, double, double, double, double);
typedef XLOPER12 *(*UFnE)(XLOPER12 *, double, XLOPER12 *, double);
typedef XLOPER12 *(*UFnK)(XLOPER12 *, double, double, XLOPER12 *, double, double);
static XllSize numbers_of(const char *text, double *out, XllSize capacity) {
    XllSize n = 0; char *end = NULL;
    for (const char *at = text; n < capacity; at = end) {
        const double value = strtod(at, &end);
        if (end == at) { break; }
        out[n++] = value;
    }
    return n;
}
static int close_to(const XLOPER12 *cell, double expected) {
    return cell->xltype == xltypeNum && fabs(cell->val.num - expected) <= 1e-9 * fabs(expected);
}
static XLOPER12 *call_u(XllProc address, const char *shape, const double *v, const double *s, XllSize n) {
    static XLOPER12 vc[5]; static XLOPER12 sc[5];
    static XLOPER12 ev; static XLOPER12 es;
    ev = operand(v, 5, vc); es = operand(s, 5, sc);
    if (strcmp(shape, "UN1") == 0) { UFn1 f = NULL; memcpy((void *)&f, (const void *)&address, sizeof f); return f(v[0], s[0]); }
    if (strcmp(shape, "UN2") == 0) { UFn2 f = NULL; memcpy((void *)&f, (const void *)&address, sizeof f); return f(v[0], v[1], s[0], s[1]); }
    if (strcmp(shape, "UN3") == 0 || strcmp(shape, "UPR") == 0) {
        UFn3 f = NULL; memcpy((void *)&f, (const void *)&address, sizeof f); return f(v[0], v[1], v[2], s[0], s[1], s[2]);
    }
    if (strcmp(shape, "UN4") == 0) {
        UFn4 f = NULL; memcpy((void *)&f, (const void *)&address, sizeof f); return f(v[0], v[1], v[2], v[3], s[0], s[1], s[2], s[3]);
    }
    if (n == 6) { UFnE f = NULL; memcpy((void *)&f, (const void *)&address, sizeof f); return f(&ev, v[5], &es, s[5]); }
    UFnK f = NULL; memcpy((void *)&f, (const void *)&address, sizeof f); return f(&ev, v[5], v[6], &es, s[5], s[6]);
}
/* One reference row; returns 1 when the row names an uncertain function and it disagrees. */
static int replay_row(XllModule dll, char **fields, int *found) {
    for (XllSize i = 0; i < sizeof uncertain_udfs / sizeof uncertain_udfs[0]; ++i) {
        if (strcmp(fields[0], uncertain_udfs[i].proc) != 0) { continue; }
        char symbol[96]; (void)snprintf(symbol, sizeof symbol, "xll_%s", uncertain_udfs[i].proc);
        double v[8] = {0}; double s[8] = {0}; const XllSize n = numbers_of(fields[2], v, 8); (void)numbers_of(fields[3], s, 8);
        const char *slash = strchr(fields[1], '/');
        const XllSize row = slash != NULL && (strcmp(slash + 1, "k") == 0 || strcmp(slash + 1, "hi") == 0) ? 1U : 0U;
        const XLOPER12 *out = call_u(xll_symbol(dll, symbol), uncertain_udfs[i].shape, v, s, n);
        *found = 1;
        if (out == NULL || out->xltype != xltypeMulti || (XllSize)out->val.array.rows <= row || out->val.array.columns != 3) { return 1; }
        const XLOPER12 *cells_out = &out->val.array.lparray[3 * row];
        return !(close_to(&cells_out[0], strtod(fields[6], NULL)) && close_to(&cells_out[1], strtod(fields[5], NULL)));
    }
    return 0;
}
static unsigned uncertain_replay(XllModule dll) {
    FILE *file = fopen("tests/data/uncertain_reference.tsv", "r");
    if (file == NULL) { (void)printf("Missing tests/data/uncertain_reference.tsv\n"); return 1; }
    unsigned errors = 0; unsigned rows = 0; static char line[8192];
    while (fgets(line, sizeof line, file) != NULL) {
        char *fields[8] = {0}; XllSize columns = 0; char *at = line; int found = 0;
        while (line[0] != '#' && columns < 8 && at != NULL) { fields[columns++] = at; at = strchr(at, '\t'); if (at != NULL) { *at++ = 0; } }
        if (columns != 7 || strncmp(fields[1], "independent", 11) != 0) { continue; }
        if (replay_row(dll, fields, &found) != 0 && errors++ < 10) { (void)printf("Uncertain difference: %s %s\n", fields[0], fields[1]); }
        rows += (unsigned)found;
    }
    (void)fclose(file);
    if (rows < 18) { (void)printf("Uncertain rows checked: %u\n", rows); ++errors; }
    return errors;
}
static void uncertain_checks(XllModule dll) {
    typedef XLOPER12 *(*Quantile)(double, double);
    typedef XLOPER12 *(*Radius)(XLOPER12 *, double, XLOPER12 *, double);
    Quantile quantile = NULL; Radius radius = NULL; XllProc address = xll_symbol(dll, "xll_normal_quantile_u");
    memcpy((void *)&quantile, (const void *)&address, sizeof quantile); check(quantile != NULL);
    address = xll_symbol(dll, "xll_pc_small_radius_u"); memcpy((void *)&radius, (const void *)&address, sizeof radius); check(radius != NULL);
    if (quantile == NULL || radius == NULL) { return; }
    num_error(quantile(0.5, -1)); num_error(quantile(0.5, NAN)); num_error(quantile(0.5, INFINITY)); num_error(quantile(1.5, 0));
    const XLOPER12 *warned = quantile(0.01, 0.009);
    check(warned != NULL && warned->xltype == xltypeMulti && warned->val.array.rows == 1 && warned->val.array.columns == 3);
    if (warned != NULL && warned->xltype == xltypeMulti) { check(text_is(&warned->val.array.lparray[2], "near_limit: input p")); }
    /* An empty std_dev range counts as 0: the value has the bits of the plain call and std_dev is 0. */
    const double values[] = {2, 1, 4, 0.5, 3}; XLOPER12 cells[5] = {0}; XLOPER12 blank[5] = {0};
    XLOPER12 e = operand(values, 5, cells); XLOPER12 none = operand(values, 5, blank);
    for (XllSize i = 0; i < 5; ++i) { none.val.array.lparray[i].xltype = xltypeNil; }
    rm_conjunction_encounter plain = {2, 1, 4, 0.5, 3}; double expected = 0;
    check(rm_conjunction_pc_small_radius(&plain, 0.1, &expected, NULL) == 0);
    const XLOPER12 *out = radius(&e, 0.1, &none, 0);
    check(out != NULL && out->xltype == xltypeMulti && out->val.array.columns == 3);
    if (out != NULL && out->xltype == xltypeMulti) {
        check(out->val.array.lparray[0].xltype == xltypeNum && same_bits(out->val.array.lparray[0].val.num, expected));
        check(out->val.array.lparray[1].xltype == xltypeNum && same_bits(out->val.array.lparray[1].val.num, 0));
        check(text_is(&out->val.array.lparray[2], ""));
    }
}
