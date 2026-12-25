# Methods of src/uncertain.rs

Each section says what the function does, the steps of the code, the range and the errors, and the definition. `Measured<T>` is a pair of a nominal value and a standard deviation; it is the input type of the `_u` functions.

## Measured::new

- What it calculates: a `Measured` from a value and a standard deviation.
- Equation: none; the pair (value, std_dev) with std_dev finite and >= 0.
- Steps in the code: returns the pair when `std_dev` is finite and >= 0, else `UncertainError::BadStdDev`. The value is not checked here: the function that receives it checks its range.
- Range and errors: `UncertainError::BadStdDev` for a standard deviation that is negative, infinite or NaN.
- **Definition**: a standard deviation is the square root of a variance, so it is not negative; the code adds that it is finite.

## Measured::exact

- What it calculates: a `Measured` with the standard deviation 0.
- Equation: none.
- Steps in the code: returns the pair (value, 0).
- Range and errors: none; there is no check.
- **Definition**: an exact number has no spread, so its standard deviation is 0.

## Measured::value

- What it calculates: the nominal value of the pair.
- Equation: none.
- Steps in the code: returns the stored value.
- Range and errors: none.
- **Definition**: the accessor of the first member of the pair.

## Measured::std_dev

- What it calculates: the standard deviation of the pair.
- Equation: none.
- Steps in the code: returns the stored standard deviation.
- Range and errors: none.
- **Definition**: the accessor of the second member of the pair.
