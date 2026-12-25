function test_dust_spectra()
    % test_dust_spectra  Dust curve and spectrum convention wrappers.
    % Run the %!test blocks with run_tests.m.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given the CCM curve at x = 1.82 per micron, when the ratio is taken, then it is 1.
%! r = ricemath.astroobs.dust_extinction_ratio(0, 1 / 1.82, 3.1);
%! assert(abs(r - 1) < 1e-12);

%!test
%! % Given a colour excess, when the magnitude is taken, then it is the coefficient times the excess.
%! k = ricemath.astroobs.dust_extinction_coefficient(0, 0.55, 3.1);
%! m = ricemath.astroobs.dust_extinction_magnitude(0, 0.55, 3.1, 0.3);
%! assert(abs(m - k * 0.3) < 1e-12);

%!test
%! % Given a velocity, when it goes to redshift and back, then it returns.
%! z = ricemath.astroobs.redshift_from_velocity(2, 1000);
%! assert(abs(ricemath.astroobs.velocity_from_redshift(2, z) - 1000) < 1e-9);

%!test
%! % Given a single input, when the call is made, then the result is single.
%! assert(class(ricemath.astroobs.k_correction_power_law(single(0.5), single(-0.7))), 'single');

%!test
%! % Given an unknown curve number, when the call is made, then it gives an invalid input error.
%! [result, err] = ricemath.astroobs.dust_extinction_ratio(99, 0.55, 3.1);
%! assert(isempty(result));
%! assert(err.kind_name, 'invalid_input');
%! assert(err.field, 'curve');
