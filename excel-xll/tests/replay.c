/* Included by the harness so the gate builds replay in the same executable. */
#include <stdlib.h>
static const char *const fixture_functions[] = {
    "closest_approach", "encounter_frame", "rtn_frame", "cov_rtn_to_inertial", "cov_inertial_to_rtn",
    "encounter_plane", "principal_2d", "mahalanobis_2d", "pc_small_radius", "normal_interval",
    "normal_centred", "pc_foster", "pc_chan", "pc_equal_area_square", "pc_max_small_radius",
    "apsis_gap", "encounter_duration", "pc_orientation_bounds", "pc_max_major_axis",
    "pc_max_orientation_scale", "pc_small_radius_scaled", "pc_dilution_scales", "normal_upper_tail",
    "normal_upper_quantile", "normal_quantile", "ellipsoid_entry_exit", "ellipsoid_duration",
    "encounter_plane_rtn", "relative_state_rtn", "miss_vector_rtn"
};
static XLOPER12 operand(const double *values, XllSize count, XLOPER12 *cells) {
    for (XllSize i = 0; i < count; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = values[i]; }
    XLOPER12 v = {0}; v.xltype = xltypeMulti; v.val.array.lparray = cells;
    v.val.array.rows = 1; v.val.array.columns = (int32_t)count; return v;
}
/* The native C call independently verifies the ABI packing as well as fixture bits. */
#define ADAPT(name, signature, outtype, n, setup, xargs, ...) \
static XLOPER12 *invoke_##name(XllProc address, const double *a, double *native, int32_t *status) { \
    typedef XLOPER12 *(*Call) signature; Call call = NULL; \
    _Static_assert(sizeof call == sizeof address, "function pointer size"); memcpy((void *)&call,(const void *)&address,sizeof call); \
    outtype out = {0}; setup \
    *status = rm_conjunction_##name(__VA_ARGS__,&out,NULL); memcpy(native,&out,(n)*sizeof(double)); return call xargs; }
#define ARG(type,obj,offset,count) rm_conjunction_##type obj = {0}; memcpy(&(obj),a+(offset),sizeof(obj)); \
    static XLOPER12 obj##_cells[count]; static XLOPER12 obj##_xl; obj##_xl = operand(a+(offset),count,obj##_cells);
#define SIMPLE1(name) ADAPT(name,(double),double,1,;, (a[0]),a[0])
#define SIMPLE2(name) ADAPT(name,(double,double),double,1,;, (a[0],a[1]),a[0],a[1])
#define SIMPLE3(name) ADAPT(name,(double,double,double),double,1,;, (a[0],a[1],a[2]),a[0],a[1],a[2])
#define SIMPLE4(name) ADAPT(name,(double,double,double,double),double,1,;, (a[0],a[1],a[2],a[3]),a[0],a[1],a[2],a[3])
#define TEST_ONE(name) SIMPLE1(name)
#define TEST_TWO(name) SIMPLE2(name)
#define TEST_THREE(name) SIMPLE3(name)
#define TEST_FOUR(name) SIMPLE4(name)
#define TEST_PRINCIPAL(name) ADAPT(name,(double,double,double),rm_conjunction_principal2,3,;,(a[0],a[1],a[2]),a[0],a[1],a[2])
#define TEST_DISTANCE(name) ADAPT(name,(XLOPER12 *),double,1,ARG(encounter,e,0,5),(&e_xl),&e)
#define ER(name,type,n) ADAPT(name,(XLOPER12 *,double),type,n,ARG(encounter,e,0,5),(&e_xl,a[5]),&e,a[5])
#define TEST_SMALL(name) ER(name,double,1)
#define TEST_MAXIMUM(name) ER(name,rm_conjunction_pc_max,2)
#define TEST_PAIR(name) ER(name,rm_conjunction_pair,2)
#define ERK(name,type,n) ADAPT(name,(XLOPER12 *,double,double),type,n,ARG(encounter,e,0,5),(&e_xl,a[5],a[6]),&e,a[5],a[6])
#define TEST_SCALED(name) ERK(name,double,1)
#define TEST_DILUTION(name) ERK(name,rm_conjunction_pair,2)
#define SS(name,type,n) ADAPT(name,(XLOPER12 *,XLOPER12 *),rm_conjunction_##type,n,ARG(state,s1,0,6) ARG(state,s2,6,6),(&s1_xl,&s2_xl),&s1,&s2)
#define TEST_APPROACH(name) SS(name,approach,3)
#define TEST_FRAME(name) SS(name,frame,9)
#define TEST_RELSTATE(name) SS(name,state,6)
#define TEST_MISS(name) SS(name,vec3,3)
#define TEST_RTN(name) ADAPT(name,(XLOPER12 *),rm_conjunction_frame,9,ARG(state,s,0,6),(&s_xl),&s)
#define TEST_COV(name) ADAPT(name,(XLOPER12 *,XLOPER12 *),rm_conjunction_cov3,6,ARG(state,s,0,6) ARG(cov3,c,6,6),(&s_xl,&c_xl),&s,&c)
#define TEST_PLANE(name) ADAPT(name,(XLOPER12 *,XLOPER12 *,XLOPER12 *,XLOPER12 *),rm_conjunction_encounter,5, \
    ARG(state,s1,0,6) ARG(state,s2,6,6) ARG(cov3,c1,12,6) ARG(cov3,c2,18,6),(&s1_xl,&s2_xl,&c1_xl,&c2_xl),&s1,&s2,&c1,&c2)
#define ELL(name,type,n) ADAPT(name,(XLOPER12 *,XLOPER12 *,XLOPER12 *),type,n, \
    ARG(vec3,dr,0,3) ARG(vec3,dv,3,3) ARG(vec3,axes,6,3),(&dr_xl,&dv_xl,&axes_xl),&dr,&dv,&axes)
#define TEST_DIST3(name) ADAPT(name,(XLOPER12 *,XLOPER12 *,XLOPER12 *,XLOPER12 *),double,1, \
    ARG(vec3,r1,0,3) ARG(vec3,r2,3,3) ARG(cov3,c1,6,6) ARG(cov3,c2,12,6),(&r1_xl,&r2_xl,&c1_xl,&c2_xl),&r1,&r2,&c1,&c2)
#define TEST_DIST3C(name) ADAPT(name,(XLOPER12 *,XLOPER12 *),double,1, \
    ARG(vec3,r,0,3) ARG(cov3,c,3,6),(&r_xl,&c_xl),&r,&c)
#define TEST_ENTRY(name) ELL(name,rm_conjunction_pair,2)
#define TEST_DURATION(name) ELL(name,double,1)
#define UDF(name,id,shape,args,help) TEST_##shape(name)
#include "udf_list.h"
#undef UDF
static const struct { const char *name; XLOPER12 *(*invoke)(XllProc,const double *,double *,int32_t *); } replay_udfs[] = {
#define UDF(name,id,shape,args,help) {#name,invoke_##name},
#include "udf_list.h"
#undef UDF
};
static XllSize decode(char *text, double *values, XllSize capacity) {
    XllSize n = 0; char *end = text;
    if (strcmp(text,"-") == 0 || *text == '\0') { return 0; }
    while (*text != '\0' && n < capacity) {
        uint64_t bits = strtoull(text,&end,16);
        if (end - text != 16 || (*end != ' ' && *end != '\0')) { return capacity + 1; }
        memcpy(&values[n],&bits,sizeof bits); ++n; text = *end == ' ' ? end + 1 : end;
    }
    return *text == '\0' ? n : capacity + 1;
}
static int result_matches(const XLOPER12 *v, const double *expected, XllSize n, int32_t status) {
    if (v == NULL) { return 0; }
    if (status != 0) {
        int32_t kind = status & 255;
        return v->xltype == xltypeErr && v->val.err == (kind == 1 || kind == 2 ? xlerrNum : xlerrValue);
    }
    if (n == 1) { return v->xltype == xltypeNum && same_bits(v->val.num,expected[0]); }
    if (v->xltype != xltypeMulti || v->val.array.rows != 1 || v->val.array.columns != (int32_t)n || v->val.array.lparray == NULL) { return 0; }
    for (XllSize i = 0; i < n; ++i) {
        if (v->val.array.lparray[i].xltype != xltypeNum || !same_bits(v->val.array.lparray[i].val.num,expected[i])) { return 0; }
    }
    return n > 0;
}
static unsigned replay_record(XllModule dll, char **fields, unsigned *skipped, unsigned *valid) {
    if (strcmp(fields[1],"f32") == 0) { return 0; }
    unsigned long id = strtoul(fields[2],NULL,10);
    if (strcmp(fields[1],"f64") != 0) { return 1; }
    /* Functions that the C library does not offer yet (the 3D miss distance) are not replayed. */
    if (id >= sizeof fixture_functions / sizeof fixture_functions[0]) { ++*skipped; return 0; }
    XllSize row = 0;
    while (row < sizeof replay_udfs / sizeof replay_udfs[0] && strcmp(replay_udfs[row].name,fixture_functions[id]) != 0) { ++row; }
    if (row == sizeof replay_udfs / sizeof replay_udfs[0]) { ++*skipped; return 0; }
    char symbol[96]; (void)snprintf(symbol,sizeof symbol,"xll_%s",fixture_functions[id]);
    XllProc address = xll_symbol(dll,symbol);
    double args[24] = {0}; double expected[9] = {0}; double native[9] = {0};
    XllSize argc = decode(fields[4],args,24); XllSize n = decode(fields[5],expected,9);
    int32_t status = (int32_t)strtol(fields[6],NULL,10); int32_t native_status = 0;
    if (address == NULL || argc > 24 || n > 9) { return 1; }
    const XLOPER12 *actual = replay_udfs[row].invoke(address,args,native,&native_status);
    if (status == 0) { ++valid[row]; }
    return !result_matches(actual,expected,n,status) || !result_matches(actual,native,n,native_status);
}
static unsigned export_coverage(void) {
    FILE *header = fopen("capi/include/ricemath_conjunction.h","r");
    if (header == NULL) { (void)printf("Missing C export header\n"); return 1; }
    unsigned errors = 0; char line[2048]; char name[96];
    while (fgets(line,sizeof line,header) != NULL) {
        if (sscanf(line,"int32_t rm_conjunction_%95[^(](",name) != 1 || strstr(name,"_f32") != NULL || strcmp(name,"error_kind") == 0) { continue; }
        XllSize row = 0;
        while (row < sizeof replay_udfs / sizeof replay_udfs[0] && strcmp(name,replay_udfs[row].name) != 0) { ++row; }
        if (row == sizeof replay_udfs / sizeof replay_udfs[0]) { (void)printf("Missing UDF row: rm_conjunction_%s\n",name); ++errors; }
    }
    errors += (unsigned)(ferror(header) != 0); (void)fclose(header); return errors;
}
static XllSize split_record(char *line, char **fields) {
    line[strcspn(line,"\r\n")] = '\0'; fields[0] = line; XllSize columns = 1;
    for (char *p = line; *p != '\0'; ++p) { if (*p == '\t' && columns < 8) { *p = '\0'; fields[columns++] = p + 1; } }
    return columns;
}
static unsigned replay(XllModule dll, const char *path) {
    FILE *file = fopen(path,"r");
    if (file == NULL) { (void)printf("Missing results file: %s\n",path); return 1; }
    unsigned errors = export_coverage(); unsigned records = 0; unsigned skipped = 0; unsigned valid[30] = {0}; unsigned f64 = 0;
    unsigned end = 0; int ended = 0; char line[4096];
    while (fgets(line,sizeof line,file) != NULL) {
        if (strncmp(line,"END ",4) == 0) { end = (unsigned)strtoul(line+4,NULL,10); errors += (unsigned)ended; ended = 1; continue; }
        char *fields[8] = {0}; XllSize columns = split_record(line,fields);
        unsigned different = 1;
        if (!ended && columns == 8 && strcmp(fields[0],"R") == 0) {
            ++records; if (strcmp(fields[1],"f64") == 0) { ++f64; }
            different = replay_record(dll,fields,&skipped,valid);
        }
        if (different != 0 && errors++ < 10) { (void)printf("Replay difference: %s\n",columns > 3 ? fields[3] : line); }
    }
    errors += (unsigned)(ferror(file) != 0 || !ended || records != end); (void)fclose(file);
    for (XllSize i = 0; i < sizeof replay_udfs / sizeof replay_udfs[0]; ++i) {
        if (valid[i] == 0) { (void)printf("Missing valid C comparison: %s\n",replay_udfs[i].name); ++errors; }
    }
    (void)printf("XLL replay: %u f64 rows, %u unregistered, %u total records; %u differences\n",f64,skipped,records,errors);
    return errors;
}
