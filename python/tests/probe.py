import sys, warnings
sys.path[:0] = ["python", "python/tests"]
import pyrmathconjunction as rc
from uncertain_type import Lin

for args in [
    (Lin.var(4.0, 0.01), 0.0, 4.0001),
    (Lin.var(4.0, 0.01), 0.0, Lin.var(4.0001, 0.01)),
    (4.0, Lin.var(0.0, 0.01), 4.0),
    (Lin.var(4.0, 1e-6), 0.0, 4.0),
    (Lin.var(4.0, 0.01), 1e-9, 4.0),
]:
    with warnings.catch_warnings(record=True) as w:
        warnings.simplefilter("always")
        try:
            p = rc.principal_2d(*args)
            print(p.var_major.nominal if p.var_major is not None else None, p.angle, p.unavailable, [str(i.message) for i in w])
        except Exception as e:
            print(type(e), e)
