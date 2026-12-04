/* Included by the harness; examples call the loaded XLL exports. */
#include "replay.c"
static int docs_scalar(char *line, XllSize capacity, const char *label, const XLOPER12 *value) {
    if (value == NULL || value->xltype != xltypeNum) {
        (void)printf("XLL example: %s did not return a number\n", label); return 0;
    }
    int length = snprintf(line, capacity, "%s: %.12g", label, value->val.num);
    return length >= 0 && (XllSize)length < capacity;
}
static int docs_example(XllModule dll, char lines[4][160]) {
    typedef XLOPER12 *(*Normal)(double, double);
    typedef XLOPER12 *(*Gap)(double, double, double, double);
    typedef XLOPER12 *(*Chan)(XLOPER12 *, double);
    Normal normal = NULL; Gap gap = NULL; Chan chan = NULL;
    XllProc address = xll_symbol(dll, "xll_normal_interval");
    _Static_assert(sizeof normal == sizeof address, "function pointer size");
    _Static_assert(sizeof gap == sizeof address, "function pointer size");
    _Static_assert(sizeof chan == sizeof address, "function pointer size");
    memcpy((void *)&normal, (const void *)&address, sizeof normal);
    address = xll_symbol(dll, "xll_apsis_gap");
    memcpy((void *)&gap, (const void *)&address, sizeof gap);
    address = xll_symbol(dll, "xll_pc_chan");
    memcpy((void *)&chan, (const void *)&address, sizeof chan);
    if (normal == NULL || gap == NULL || chan == NULL) { return 0; }
    const double values[] = {1, 0, 1, 0, 1}; XLOPER12 cells[5] = {0};
    XLOPER12 input = operand(values, 5, cells);
    if (!docs_scalar(lines[0], sizeof lines[0], "NORMAL_INTERVAL(-1,1)", normal(-1, 1)) ||
        !docs_scalar(lines[1], sizeof lines[1], "APSIS_GAP(10,0.1,20,0.2)", gap(10, 0.1, 20, 0.2)) ||
        !docs_scalar(lines[2], sizeof lines[2], "PC_CHAN({1,0,1,0,1},0.5)", chan(&input, 0.5))) { return 0; }
    const XLOPER12 *error = chan(&input, -1);
    if (error == NULL || error->xltype != xltypeErr || error->val.err != xlerrNum) { return 0; }
    (void)snprintf(lines[3], sizeof lines[3], "PC_CHAN invalid radius: #NUM!");
    for (XllSize i = 0; i < 4; ++i) { (void)puts(lines[i]); }
    return 1;
}
static int docs_line(FILE *file, char *line, XllSize capacity, unsigned *number) {
    if (fgets(line, (int)capacity, file) == NULL) { return 0; }
    ++*number; line[strcspn(line, "\r\n")] = '\0'; return 1;
}
static int docs_equal(FILE *file, const char *expected, unsigned *number) {
    char line[1024] = {0};
    int present = docs_line(file, line, sizeof line, number);
    if (present && strcmp(line, expected) == 0) { return 1; }
    (void)printf("docs/excel-xll.md:%u: first differing line\nexpected: %s\nfound: %s\n",
                 *number + (present ? 0U : 1U), expected, present ? line : "<end of file>");
    return 0;
}
static int docs_names(FILE *file) {
    unsigned seen[sizeof names / sizeof names[0]] = {0};
    char line[1024]; unsigned number = 0;
    while (docs_line(file, line, sizeof line, &number)) {
        for (XllSize i = 0; i < sizeof names / sizeof names[0]; ++i) {
            char name[96]; (void)snprintf(name, sizeof name, "`CONJUNCTION.%s`", names[i]);
            if (strstr(line, name) != NULL) { seen[i] = 1; }
        }
    }
    for (XllSize i = 0; i < sizeof names / sizeof names[0]; ++i) {
        if (seen[i] == 0) { (void)printf("docs/excel-xll.md: missing CONJUNCTION.%s\n", names[i]); return 0; }
    }
    return ferror(file) == 0;
}
static int docs_output(FILE *file, char lines[4][160]) {
    const char *marker = "<!-- expected output of the XLL harness example -->";
    char line[1024]; unsigned number = 0;
    while (docs_line(file, line, sizeof line, &number)) {
        if (strcmp(line, marker) != 0) { continue; }
        if (!docs_equal(file, "```text", &number)) { return 0; }
        for (XllSize i = 0; i < 4; ++i) {
            if (!docs_equal(file, lines[i], &number)) { return 0; }
        }
        return docs_equal(file, "```", &number);
    }
    (void)printf("docs/excel-xll.md: missing example marker\n"); return 0;
}
static unsigned docs_check(XllModule dll) {
    char lines[4][160] = {{0}};
    if (!docs_example(dll, lines)) { (void)printf("XLL example calls failed\n"); return 1; }
    FILE *file = fopen("docs/excel-xll.md", "r");
    if (file == NULL) { (void)printf("docs/excel-xll.md: cannot open document\n"); return 1; }
    int ok = docs_names(file);
    if (fseek(file, 0, SEEK_SET) != 0) { ok = 0; }
    if (ok) { ok = docs_output(file, lines); }
    if (fclose(file) != 0) { ok = 0; }
    return ok ? 0U : 1U;
}
