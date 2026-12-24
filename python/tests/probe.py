import sys, warnings
sys.path[:0] = ["python", "python/tests"]
import pyrmathconjunction as rc
from uncertain_type import Lin

x = Lin.var(0.3, 0.01)
r = rc.normal_quantile(x)
print(r.nominal, r.std_dev, rc.normal_quantile(0.3))
a = rc.normal_quantile(x); b = rc.normal_quantile(x)
print((a - b).std_dev)
with warnings.catch_warnings(record=True) as w:
    warnings.simplefilter("always")
    print(rc.normal_quantile(Lin.var(0.999, 0.001)).std_dev, [str(i.message) for i in w])
try:
    rc.normal_quantile(Lin.var(1.5, 0.1))
except Exception as e:
    print(type(e), e)
with warnings.catch_warnings(record=True) as w:
    warnings.simplefilter("always")
    p = rc.principal_2d(Lin.var(4.0, 0.01), 0.0, Lin.var(4.0, 0.01))
    print(p, [str(i.message) for i in w])
for s in (1e-9, 0.5):
    try:
        print(rc.principal_2d(Lin.var(4.0, s), 0.0, 4.0))
    except Exception as e:
        print(type(e), e)
