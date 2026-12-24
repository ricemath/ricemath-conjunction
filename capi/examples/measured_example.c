/* Measured calls: a value with its standard deviation in, a value, a deviation and a note out.
 * Units: km. Build: cc -std=c99 -I capi/include measured_example.c libricemath_conjunction_capi.a */
#include "ricemath_conjunction_uncertain.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    const rm_measured_encounter e = {{0.5, 0.01}, {0, 0.01}, {1, 0.01}, {0, 0.001}, {1, 0.01}};
    const rm_measured radius = {0.3, 0.01};
    const rm_measured near_one = {0.9995, 0.001};
    rm_measured_out result;
    int32_t status = rm_conjunction_pc_foster_u(&e, radius, &result, NULL);
    if (status != RM_CONJUNCTION_OK) { return 1; }
    /* Read note also when the status is zero: zero is a clean result. */
    (void)printf("pc_foster_u: %.6g %.3g note %" PRId32 "\n", result.value, result.std_dev, result.note);
    status = rm_conjunction_normal_quantile_u(near_one, &result, NULL);
    if (status != RM_CONJUNCTION_OK) { return 1; }
    (void)printf("normal_quantile_u: note %" PRId32 " %s\n", result.note,
                 rm_conjunction_note_text(result.note));
    return result.note == 1 + 256 ? 0 : 1;
}
