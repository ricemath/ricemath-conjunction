/* Include the optional header and the small types header in either order (define SMALL_FIRST).
 * One measured value crosses both interfaces without a redeclaration error. */
#ifdef SMALL_FIRST
#include "ricemath_measured_types.h"
#include "ricemath_conjunction_uncertain.h"
#else
#include "ricemath_conjunction_uncertain.h"
#include "ricemath_measured_types.h"
#endif
#include <stdio.h>

static int take(rm_measured m, rm_measured_out *out) {
    return rm_conjunction_normal_upper_tail_u(m, out, NULL);
}

int main(void) {
    rm_measured m;
    rm_measured_out o;
    m.value = 0.5;
    m.std_dev = 0.001;
    if (take(m, &o) != 0 || o.note != 0) {
        return 1;
    }
    (void)puts("measured compat: ok");
    return 0;
}
