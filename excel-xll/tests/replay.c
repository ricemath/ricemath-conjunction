/* Included by the harness so the gate builds replay in the same executable. */
#include <stdlib.h>
#include <inttypes.h>
static const char *const fixture_functions[] = {
    "closest_approach", "encounter_frame", "rtn_frame", "cov_rtn_to_inertial", "cov_inertial_to_rtn",
    "encounter_plane", "principal_2d", "mahalanobis_2d", "pc_small_radius", "normal_interval",
    "normal_centred", "pc_foster", "pc_chan", "pc_equal_area_square", "pc_max_small_radius",
    "apsis_gap", "encounter_duration", "pc_orientation_bounds", "pc_max_major_axis",
    "pc_max_orientation_scale", "pc_small_radius_scaled", "pc_dilution_scales", "normal_upper_tail",
    "normal_upper_quantile", "normal_quantile", "ellipsoid_entry_exit", "ellipsoid_duration",
    "encounter_plane_rtn", "relative_state_rtn", "miss_vector_rtn"
};
static unsigned replay(XllModule dll, const char *path) {
    FILE *file = fopen(path, "r");
    if (file == NULL) { (void)printf("Missing results file: %s\n", path); return 1; }
    unsigned errors = 0;
    for (XllSize i = 0; i < sizeof fixture_functions / sizeof fixture_functions[0]; ++i) {
        char symbol[96]; (void)snprintf(symbol, sizeof symbol, "xll_%s", fixture_functions[i]);
        if (xll_symbol(dll, symbol) == NULL) { (void)printf("Missing UDF: rm_conjunction_%s\n", fixture_functions[i]); ++errors; }
    }
    (void)fclose(file); return errors;
}
