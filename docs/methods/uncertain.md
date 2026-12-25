# Methods of src/uncertain.rs

What each public function calculates and how the code does it. Functions of the forms `_u`, `_propagate` and `_batch` are `same-as` entries and have no section here.

## Measured::exact

Builds a value with standard deviation zero.

## Measured::new

Builds a value with a standard deviation. The value must be finite and the standard deviation finite and not negative; otherwise it returns an UncertainError.

## Measured::std_dev

Returns the stored standard deviation.

## Measured::value

Returns the stored value.
