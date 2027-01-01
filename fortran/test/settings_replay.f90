! Settings ownership, text, metadata, failure paths, and numerical replay from tests/data.
program settings_replay
  use, intrinsic :: iso_c_binding
  use ricemath_astro_obs
  use replay_dispatch
  implicit none
  integer :: failures = 0, rows = 0
  call settings_operations()
  call replay()
  if (failures /= 0) error stop 'settings replay failed'
  print '(a,i0,a)', 'SETTINGS OK ', rows, ' rows'
contains
  subroutine check(ok, label)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: label
    if (.not. ok) then
      print *, 'FAIL ', label
      failures = failures + 1
    end if
  end subroutine check

  subroutine settings_operations()
    type(astroobs_settings) :: s, copy, empty
    type(astroobs_key_info) :: info
    type(astroobs_error_detail) :: detail
    integer(c_int32_t) :: status, applied
    integer(c_size_t) :: count, length, i
    integer(c_int64_t) :: fingerprint, other
    real(c_double) :: value, original, before, after
    character(len=8192) :: yaml
    character(len=32) :: named
    character(len=1) :: small
    call check(settings_align() > 0 .and. settings_size() > 0, 'size and alignment')
    call settings_default(s, status, detail)
    call check(status == astroobs_ok, 'default')
    call settings_validate(s, status)
    call check(status == astroobs_ok, 'validate')
    call settings_validate(empty, status, detail)
    call check(iand(status, 255_c_int32_t) == astroobs_null_pointer, 'uninitialized block')
    call settings_get(s, 'ab_zero_point', original, status)
    call check(status == astroobs_ok, 'get')
    call ab_magnitude_with(s, 1.0_c_double, before, status)
    call check(status == astroobs_ok, 'magnitude before config')
    call ab_magnitude_with_f64(settings=s, flux_density=1.0_c_double, out=after, status=status)
    call check(status == astroobs_ok .and. transfer(after, 1_c_int64_t) == transfer(before, 1_c_int64_t), &
      'specific f64 name')
    count = settings_key_count()
    call check(count > 0, 'key_count')
    do i = 0, count - 1
      call settings_info(i, info, status, detail)
      call check(status == astroobs_ok .and. info%key(1) /= c_null_char, 'info')
    end do
    call settings_info(count, info, status, detail)
    call check(status /= astroobs_ok, 'info bounds')
    call settings_set_named(s, 'velocity_convention', 'radio', status)
    call check(status == astroobs_ok, 'set_named')
    call settings_get_named(s, 'velocity_convention', named, length, status)
    call check(status == astroobs_ok .and. named == 'radio' .and. length == 5, 'get_named')
    small = '!'
    length = 0
    call settings_get_named(s, 'velocity_convention', small, length, status, detail)
    call check(status /= astroobs_ok .and. small == '!', 'small named buffer')
    call settings_apply_yaml(s, 'astroobs:'//achar(10)//'  ab_zero_point: 49', count, status)
    call check(status == astroobs_ok .and. count == 1, 'apply_yaml')
    call settings_get(s, 'ab_zero_point', value, status)
    call check(status == astroobs_ok .and. abs(value - 49.0_c_double) < epsilon(value), 'yaml value')
    call ab_magnitude_with(s, 1.0_c_double, after, status)
    call check(status == astroobs_ok .and. abs((after-before)-(original-value)) < 16*epsilon(after), &
      'custom settings affect numerical result')
    call settings_apply_env_text(s, 'RICEMATH_ASTROOBS_AB_ZERO_POINT=50', count, status)
    call check(status == astroobs_ok .and. count == 1, 'apply_env_text')
    call settings_apply_env_var(s, 'RICEMATH_ASTROOBS_AB_ZERO_POINT', '51', applied, status)
    call check(status == astroobs_ok .and. applied == 1, 'apply_env_var')
    call settings_apply_env_var(s, 'UNRELATED', '51', applied, status)
    call check(status == astroobs_ok .and. applied == 0, 'unrelated variable')
    call settings_get(s, 'ab_zero_point', value, status)
    call check(status == astroobs_ok .and. abs(value - 51.0_c_double) < epsilon(value), 'env value')
    call settings_set(s, 'ab_zero_point', original, status)
    call check(status == astroobs_ok, 'set')
    call settings_fingerprint(s, fingerprint, status)
    call check(status == astroobs_ok, 'fingerprint')
    call settings_write_yaml(s, yaml, length, status)
    call check(status == astroobs_ok .and. length > 0, 'write_yaml')
    call settings_default(copy, status)
    call settings_apply_yaml(copy, yaml(:length), count, status)
    call check(status == astroobs_ok, 'yaml round trip')
    call settings_fingerprint(copy, other, status)
    call check(status == astroobs_ok .and. other == fingerprint, 'fingerprint round trip')
    copy = s
    call settings_default(s, status)
    call settings_fingerprint(copy, other, status)
    call check(status == astroobs_ok .and. other == fingerprint, 'independent copied storage')
    call settings_apply_yaml(copy, 'astroobs:'//achar(10)//'  unknown: 1', count, status, detail)
    call check(status /= astroobs_ok, 'bad yaml')
    call settings_fingerprint(copy, other, status)
    call check(other == fingerprint, 'bad yaml changes nothing')
    call settings_get(copy, 'unknown', value, status, detail)
    call check(status /= astroobs_ok, 'unknown key')
    call settings_set_named(copy, 'air_index', 'unknown', status, detail)
    call check(status /= astroobs_ok, 'unknown named value')
    small = '!'
    call settings_write_yaml(copy, small, length, status, detail)
    call check(status /= astroobs_ok .and. small == '!', 'small yaml buffer')
  end subroutine settings_operations

  !> Parse only the input columns of the independent gradient oracle.
  subroutine fields(line, name, a)
    character(len=*), intent(in) :: line
    character(len=*), intent(out) :: name
    real(c_double), intent(out) :: a(8)
    integer :: first, i, col
    first = 1
    col = 1
    a = 0
    do i = 1, len_trim(line) + 1
      if (i <= len_trim(line)) then
        if (line(i:i) /= achar(9)) cycle
      end if
      if (col == 1) name = line(first:i-1)
      if (col >= 3 .and. col <= 10 .and. i > first) read(line(first:i-1), *) a(col-2)
      col = col + 1
      first = i + 1
    end do
  end subroutine fields

  subroutine replay()
    type(astroobs_settings) :: settings
    type(astroobs_error_detail) :: detail
    character(len=2048) :: folder, line
    character(len=64) :: name
    real(c_double) :: a(8), got, want(2)
    integer(c_int32_t) :: status, plain_status
    integer :: u, ios, n
    logical :: known
    call get_command_argument(1, folder)
    call settings_default(settings, status)
    open(newunit=u, file=trim(folder)//'/uncertain_reference.tsv', status='old', action='read')
    do
      read(u, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#') cycle
      call fields(line, name, a)
      select case (trim(name))
      case ('ab_magnitude')
        n = 1
        call ab_magnitude_with(settings, a(1), got, status)
      case ('flux_density_from_ab')
        n = 1
        call flux_density_from_ab_with(settings, a(1), got, status)
      case ('st_magnitude')
        n = 1
        call st_magnitude_with(settings, a(1), got, status)
      case ('flux_density_from_st')
        n = 1
        call flux_density_from_st_with(settings, a(1), got, status)
      case ('rayleigh_optical_depth')
        n = 5
        call rayleigh_optical_depth_with(settings, a(1), a(2), a(3), a(4), a(5), got, status)
      case ('dawes_limit')
        n = 1
        call dawes_limit_with(settings, a(1), got, status)
      case ('seeing_fwhm_fried')
        n = 2
        call seeing_fwhm_fried_with(settings, a(1), a(2), got, status)
      case ('seeing_fwhm_power')
        n = 3
        call seeing_fwhm_power_with(settings, a(1), a(2), a(3), got, status)
      case default
        cycle
      end select
      call call_by_name(64, trim(name), n, a, want, plain_status, detail, known)
      call check(known .and. status == astroobs_ok .and. plain_status == astroobs_ok, trim(name)//' statuses')
      call check(abs(got - want(1)) <= 16 * epsilon(got) * abs(want(1)), trim(name)//' default replay')
      call dust_and_measured(settings, a(1))
      rows = rows + 1
    end do
    close(u)
    call check(rows >= 16, 'replay row count')
  end subroutine replay

  subroutine dust_and_measured(settings, input)
    type(astroobs_settings), intent(inout) :: settings
    real(c_double), intent(in) :: input
    type(astroobs_propagated) :: p, q, saved
    type(astroobs_error_detail) :: detail
    integer(c_int32_t) :: status
    real(c_double) :: wavelength, rv, factor, got, expected, k, e, corr(1,1), badcorr(2,2), factor_sd
    wavelength = 0.55_c_double
    e = abs(input) / (1 + abs(input))
    call settings_get(settings, 'dust_curve.r_v', rv, status)
    call check(status == astroobs_ok, 'dust r_v')
    call dust_extinction_ratio(1_c_int32_t, wavelength, rv, expected, status)
    call check(status == astroobs_ok, 'plain dust ratio')
    call dust_extinction_ratio_with(settings, wavelength, got, status)
    call check(status == astroobs_ok .and. abs(got - expected) < 32 * epsilon(got), 'dust ratio')
    call dust_extinction_coefficient(1_c_int32_t, wavelength, rv, k, status)
    call check(status == astroobs_ok, 'plain dust coefficient')
    call dust_extinction_coefficient_with(settings, wavelength, got, status)
    call check(status == astroobs_ok .and. abs(got - k) < 32 * epsilon(got), 'dust coefficient')
    call dust_extinction_magnitude_with(settings, wavelength, e, got, status)
    call check(status == astroobs_ok .and. abs(got - k*e) < 32 * epsilon(got), 'dust magnitude')
    call dust_extinction_magnitude_with_u(settings, wavelength, astroobs_measured(e, e), p, status)
    call check(status == astroobs_ok .and. p%n == 1, 'dust measured')
    corr = 1
    call dust_extinction_magnitude_with_propagate(settings, wavelength, astroobs_measured(e, e), q, status, corr=corr)
    call check(status == astroobs_ok .and. abs(q%value-p%value) < epsilon(got), 'dust propagate')
    call check(abs(q%gradient(1)-k) < 32 * epsilon(k), 'dust gradient')
    call check(abs(p%std_dev - abs(k*e)) < 32 * epsilon(k) * max(1.0_c_double, abs(k*e)), 'dust deviation')
    call settings_get(settings, 'stellar_to_nebular', factor, status)
    call stellar_colour_excess_with(settings, e, got, status)
    call check(status == astroobs_ok .and. abs(got-factor*e) < 32*epsilon(got), 'stellar plain')
    call stellar_colour_excess_with_u(settings, astroobs_measured(e, e), p, status)
    call check(status == astroobs_ok, 'stellar measured')
    call stellar_colour_excess_with_propagate(settings, astroobs_measured(e, e), q, status, corr=corr)
    call check(status == astroobs_ok .and. abs(q%value-p%value) < epsilon(got), 'stellar propagate')
    call check(abs(q%gradient(1)-factor) < 32*epsilon(factor), 'stellar gradient')
    call settings_get(settings, 'stellar_to_nebular_sd', factor_sd, status)
    expected = sqrt((factor*e)**2 + (factor_sd*e)**2)
    call check(status == astroobs_ok .and. abs(q%std_dev-expected) < 32*epsilon(expected), 'constant uncertainty')
    saved = p
    call stellar_colour_excess_with(settings=settings, nebular_colour_excess=astroobs_measured(e, -1.0_c_double), &
      out=p, status=status, detail=detail)
    call check(status /= astroobs_ok .and. astroobs_detail_field(detail) == 'std_dev', 'negative deviation')
    call check(transfer(p%value, 1_c_int64_t) == transfer(saved%value, 1_c_int64_t), 'failed output unchanged')
    badcorr = 0
    call stellar_colour_excess_with(settings, astroobs_exact(e), p, status, corr=badcorr)
    call check(status == astroobs_invalid_input, 'correlation dimensions')
    call rayleigh_optical_depth(0.1_c_double, wavelength, wavelength, 1.0_c_double, 1.0_c_double, &
      expected, status)
    call check(status == astroobs_ok, 'plain rayleigh')
    call rayleigh_optical_depth_with(settings, 0.1_c_double, wavelength, wavelength, 1.0_c_double, &
      1.0_c_double, got, status)
    call check(status == astroobs_ok .and. abs(got-expected) < 32*epsilon(got), 'rayleigh')
  end subroutine dust_and_measured
end program settings_replay
