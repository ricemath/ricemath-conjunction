# Worked examples

These examples show common screening, geometry, and probability tasks. Rust and Python blocks use the same inputs and print the same result.

## Check how long a close pass lasts

Two objects pass 3 m apart at 2 m/s. A screening sphere has radius 5 m.

```rust
use ricemath_conjunction::{Error, encounter_duration};

fn main() -> Result<(), Error> {
    let seconds = encounter_duration(3.0_f64, 2.0, 5.0)?;
    println!("Time inside sphere = {seconds:.1} s");
    Ok(())
}
```

```python
from ricemath_conjunction import encounter_duration

seconds = encounter_duration(3.0, 2.0, 5.0)
print(f"Time inside sphere = {seconds:.1f} s")
```

```text
Time inside sphere = 4.0 s
```

The objects stay inside the screening sphere for 4 seconds.

## Compare two orbit paths

One orbit has a 7,000 km semi-major axis and zero eccentricity. The other has a 7,100 km semi-major axis and zero eccentricity.

```rust
use ricemath_conjunction::{Error, apsis_gap};

fn main() -> Result<(), Error> {
    let gap = apsis_gap(7_000_000.0_f64, 0.0, 7_100_000.0, 0.0)?;
    println!("Radial gap = {gap:.0} m");
    Ok(())
}
```

```python
from ricemath_conjunction import apsis_gap

gap = apsis_gap(7_000_000.0, 0.0, 7_100_000.0, 0.0)
print(f"Radial gap = {gap:.0f} m")
```

```text
Radial gap = 100000 m
```

The orbit radii stay at least 100 km apart in this circular case.

## Measure miss against position uncertainty

An encounter misses by 3 m along one axis. Position variance is 4 m² on that axis and 1 m² on the other, with zero covariance.

```rust
use ricemath_conjunction::{Encounter, Error, mahalanobis_2d};

fn main() -> Result<(), Error> {
    let encounter = Encounter { xm: 3.0_f64, zm: 0.0, sxx: 4.0, sxz: 0.0, szz: 1.0 };
    let distance = mahalanobis_2d(encounter)?;
    println!("Miss in standard deviations = {distance:.1}");
    Ok(())
}
```

```python
from ricemath_conjunction import Encounter, mahalanobis_2d

encounter = Encounter(xm=3.0, zm=0.0, sxx=4.0, sxz=0.0, szz=1.0)
distance = mahalanobis_2d(encounter)
print(f"Miss in standard deviations = {distance:.1f}")
```

```text
Miss in standard deviations = 1.5
```

The miss is 1.5 standard deviations from the uncertainty centre.

