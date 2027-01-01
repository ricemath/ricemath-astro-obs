# C library

The [C API page](../docs/c-api.md) describes the interface and error details.

## Number types

`double` is the plain form. For example, `rm_astroobs_plate_scale(2.0, &d, NULL)` writes `0.5` to a `double d`.
The `_f32` form takes and returns `float`: `rm_astroobs_plate_scale_f32(2.0f, &f, NULL)` writes `0.5f` to `float f`.

The `_ratio` form takes `rm_ratio`, a pair of signed 64-bit integers named `num` and `den`.
A denominator of zero is an error. Exact formulas return a reduced `rm_ratio`; a result whose numerator or denominator does not fit is an error.
For example, with `rm_ratio r`, `rm_astroobs_plate_scale_ratio((rm_ratio){2, 1}, &r, NULL)` writes `{1, 2}`.
Other formulas round each fraction once to `double` and return `double`. An integer that `double` cannot hold exactly is refused, including an integer-valued fraction.

The `_i64` form takes `int64_t` for each real input and has the same output type as `_ratio`.
For example, `rm_astroobs_plate_scale_i64(2, &r, NULL)` writes `{1, 2}`.
This form is necessary because C silently converts `int64_t` to `double`, including integers above 2^53.
An `int32_t` converts to `_i64` without loss. Rounded formulas refuse 2^53 + 1; exact formulas retain it when the result fits.

All calls above return status 0. On failure the output is unchanged and the optional error detail reports the cause.
The existing native float forms retain their methods; newly added float forms round their double calculation once and reject finite results above the float range.
Array lengths use `size_t`; status codes use `int32_t`.
The line-fit structures hold `slope` and `intercept` in their respective precision.

[Number form omissions](../docs/c-number-form-omissions.md) names the functions whose list, structure or array binding cannot carry a form without library allocation, and the functions without a scalar C entry point.
The [C number-form table](../docs/c-number-forms.tsv) checks every entry of the shared index.

