! Replays tests/data/spectrum.tsv (read in place) against the Fortran module at relative 1e-13,
! then checks the dust functions by identity and gives one invalid input to each of the 16 functions.
! Usage: spectrum_replay <tests/data folder>. Exit code 0 when every check agrees.
program spectrum_replay
  use, intrinsic :: iso_c_binding
  use ricemath_astro_obs
  use replay_dispatch
  implicit none
  integer :: bad
  bad = 0
  call replay(bad)
  call identities(bad)
  call invalid_inputs(bad)
  if (bad > 0) error stop 1
contains
  subroutine split(line, cells, nc)
    character(len=*), intent(in) :: line
    character(len=:), allocatable, intent(out) :: cells(:)
    integer, intent(out) :: nc
    integer :: i, s
    allocate (character(len=len(line)) :: cells(12))
    nc = 0
    s = 1
    do i = 1, len_trim(line) + 1
      if (i > len_trim(line) .or. line(i:i) == char(9)) then
        nc = nc + 1
        cells(nc) = line(s:i - 1)
        s = i + 1
      end if
    end do
  end subroutine split

  !> The whole-number identifier of a set or convention name (see the C header).
  function code(name) result(c)
    character(len=*), intent(in) :: name
    real(c_double) :: c
    select case (trim(name))
    case ("radio", "ciddor")
      c = 0
    case ("optical", "peck")
      c = 1
    case ("relativistic", "edlen")
      c = 2
    case default
      c = 3
    end select
  end function code

  subroutine replay(bad)
    integer, intent(inout) :: bad
    character(len=2048) :: line, folder
    character(len=:), allocatable :: cells(:)
    real(c_double) :: a(8), res(2), want
    integer :: u, ios, nc, n, rows, nbad
    integer(c_int32_t) :: status
    type(astroobs_error_detail) :: detail
    logical :: known
    call get_command_argument(1, folder)
    open (newunit=u, file=trim(folder)//"/spectrum.tsv", status="old", action="read")
    rows = 0
    nbad = 0
    do
      read (u, "(a)", iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == "#" .or. line(1:9) == "function"//char(9) .or. len_trim(line) == 0) cycle
      call split(line, cells, nc)
      a = 0
      select case (trim(cells(1)))
      case ("k_correction_power_law")
        n = 2
        read (cells(3), *) a(1)
        read (cells(4), *) a(2)
      case ("log10_nu_l_nu")
        n = 3
        read (cells(3), *) a(1)
        read (cells(4), *) a(2)
        read (cells(5), *) a(3)
      case ("velocity_from_wavelength")
        n = 3
        a(1) = code(cells(2))
        read (cells(3), *) a(2)
        read (cells(4), *) a(3)
      case default
        n = 2
        a(1) = code(cells(2))
        read (cells(3), *) a(2)
      end select
      read (cells(6), *) want
      detail = astroobs_error_detail()
      call call_by_name(64, trim(cells(1)), n, a(1:n), res, status, detail, known)
      call settings_row(trim(cells(1)), trim(cells(2)), a, want, bad)
      rows = rows + 1
      if (.not. known .or. status /= astroobs_ok) then
        nbad = nbad + 1
        print *, "FAIL status ", trim(cells(1)), status
      else if (.not. close(res(1), want, 1.0e-13_c_double)) then
        nbad = nbad + 1
        print *, "FAIL ", trim(cells(1)), res(1), want
      end if
    end do
    close (u)
    print "(a,i0,a,i0)", "spectrum_replay spectrum.tsv: rows=", rows, " failed=", nbad
    if (nbad > 0 .or. rows < 100) bad = bad + 1
  end subroutine replay

  !> Replay the same oracle rows through the settings-selected spectrum exports.
  subroutine settings_row(name, selection, a, want, bad)
    character(len=*), intent(in) :: name, selection
    real(c_double), intent(in) :: a(:), want
    integer, intent(inout) :: bad
    type(astroobs_settings) :: settings
    real(c_double) :: got
    integer(c_int32_t) :: status
    character(len=32) :: chosen
    call settings_default(settings, status)
    if (status /= astroobs_ok) error stop 'settings default'
    select case (selection)
    case ('ciddor')
      chosen = 'ciddor1996'
    case ('peck')
      chosen = 'peck_reeder1972'
    case ('edlen')
      chosen = 'edlen1953'
    case ('iugg')
      chosen = 'iugg1999'
    case default
      chosen = selection
    end select
    select case (name)
    case ('air_refractivity')
      call settings_set_named(settings, 'air_index', trim(chosen), status)
      if (status /= astroobs_ok) error stop 'selection'
      call air_refractivity_with(settings, a(2), got, status)
    case ('air_wavelength_from_vacuum')
      call settings_set_named(settings, 'air_index', trim(chosen), status)
      if (status /= astroobs_ok) error stop 'selection'
      call air_wavelength_from_vacuum_with(settings, a(2), got, status)
    case ('vacuum_wavelength_from_air')
      call settings_set_named(settings, 'air_index', trim(chosen), status)
      if (status /= astroobs_ok) error stop 'selection'
      call vacuum_wavelength_from_air_with(settings, a(2), got, status)
    case ('velocity_from_redshift')
      call settings_set_named(settings, 'velocity_convention', trim(chosen), status)
      if (status /= astroobs_ok) error stop 'selection'
      call velocity_from_redshift_with(settings, a(2), got, status)
    case ('redshift_from_velocity')
      call settings_set_named(settings, 'velocity_convention', trim(chosen), status)
      if (status /= astroobs_ok) error stop 'selection'
      call redshift_from_velocity_with(settings, a(2), got, status)
    case ('velocity_from_wavelength')
      call settings_set_named(settings, 'velocity_convention', trim(chosen), status)
      if (status /= astroobs_ok) error stop 'selection'
      call velocity_from_wavelength_with(settings, a(2), a(3), got, status)
    case default
      return
    end select
    if (status /= astroobs_ok) then
      bad = bad + 1
    else if (.not. close(got, want, 1.0e-13_c_double)) then
      bad = bad + 1
      print *, 'FAIL settings spectrum ', name, got, want
    end if
  end subroutine settings_row

  logical function close(got, want, tol)
    real(c_double), intent(in) :: got, want, tol
    close = abs(got - want) <= tol * max(abs(want), 1.0e-300_c_double) &
      .or. abs(got - want) < 1.0e-12_c_double * epsilon(got)
  end function close

  subroutine identities(bad)
    integer, intent(inout) :: bad
    real(c_double) :: k, m, f, z, v, w, air
    integer(c_int32_t) :: st
    integer :: c
    call dust_extinction_coefficient(0_c_int32_t, 0.55_c_double, 3.1_c_double, k, st)
    if (st /= astroobs_ok) bad = bad + 1
    call dust_extinction_magnitude(0_c_int32_t, 0.55_c_double, 3.1_c_double, 0.1_c_double, m, st)
    if (st /= astroobs_ok .or. .not. close(m, k * 0.1_c_double, 1.0e-13_c_double)) then
      bad = bad + 1
      print *, "FAIL dust magnitude identity"
    end if
    call dust_extinction_ratio(0_c_int32_t, 0.55_c_double, 3.1_c_double, v, st)
    if (st /= astroobs_ok) bad = bad + 1
    call flux_corrected_for_extinction(1.0_c_double, 2.5_c_double, f, st)
    if (st /= astroobs_ok .or. .not. close(f, 10.0_c_double, 1.0e-12_c_double)) then
      bad = bad + 1
      print *, "FAIL flux_corrected_for_extinction", f
    end if
    call colour_excess_from_line_ratio(2.86_c_double, 2.86_c_double, 2.5_c_double, 3.6_c_double, f, st)
    if (st /= astroobs_ok .or. abs(f) > 0.0_c_double) bad = bad + 1
    call stellar_colour_excess(0.5_c_double, 0.44_c_double, f, st)
    if (st /= astroobs_ok .or. .not. close(f, 0.22_c_double, 1.0e-13_c_double)) then
      bad = bad + 1
      print *, "FAIL stellar_colour_excess", f
    end if
    call line_width_intrinsic(5.0_c_double, 3.0_c_double, f, st)
    if (st /= astroobs_ok .or. .not. close(f, 4.0_c_double, 1.0e-13_c_double)) then
      bad = bad + 1
      print *, "FAIL line_width_intrinsic", f
    end if
    call line_width_km_s(1.0_c_double, 5000.0_c_double, f, st)
    if (st /= astroobs_ok .or. .not. close(f, 299792.458_c_double / 5000.0_c_double, 1.0e-13_c_double)) then
      bad = bad + 1
      print *, "FAIL line_width_km_s", f
    end if
    do c = 0, 2
      call velocity_from_redshift(int(c, c_int32_t), 0.1_c_double, v, st)
      call redshift_from_velocity(int(c, c_int32_t), v, z, st)
      if (st /= astroobs_ok .or. .not. close(z, 0.1_c_double, 1.0e-12_c_double)) then
        bad = bad + 1
        print *, "FAIL velocity round trip", c, z
      end if
    end do
    do c = 0, 3
      call air_wavelength_from_vacuum(int(c, c_int32_t), 5000.0_c_double, air, st)
      call vacuum_wavelength_from_air(int(c, c_int32_t), air, w, st)
      if (st /= astroobs_ok .or. .not. close(w, 5000.0_c_double, 1.0e-12_c_double)) then
        bad = bad + 1
        print *, "FAIL air round trip", c, w
      end if
    end do
  end subroutine identities

  subroutine expect_invalid(label, status, detail, field, bad)
    character(len=*), intent(in) :: label, field
    integer(c_int32_t), intent(in) :: status
    type(astroobs_error_detail), intent(in) :: detail
    integer, intent(inout) :: bad
    if (iand(status, 255_c_int32_t) /= astroobs_invalid_input) then
      bad = bad + 1
      print *, "FAIL invalid status ", label, status
    else if (astroobs_detail_field(detail) /= field) then
      bad = bad + 1
      print *, "FAIL invalid field ", label, astroobs_detail_field(detail)
    end if
  end subroutine expect_invalid

  subroutine invalid_inputs(bad)
    integer, intent(inout) :: bad
    real(c_double) :: y, nan
    integer(c_int32_t) :: st
    type(astroobs_error_detail) :: d
    nan = transfer(int(z"7FF8000000000000", c_int64_t), nan)
    d = astroobs_error_detail()
    call dust_extinction_ratio(99_c_int32_t, 0.55_c_double, 3.1_c_double, y, st, d)
    call expect_invalid("dust_extinction_ratio", st, d, "curve", bad)
    call dust_extinction_coefficient(99_c_int32_t, 0.55_c_double, 3.1_c_double, y, st, d)
    call expect_invalid("dust_extinction_coefficient", st, d, "curve", bad)
    call dust_extinction_magnitude(99_c_int32_t, 0.55_c_double, 3.1_c_double, 0.1_c_double, y, st, d)
    call expect_invalid("dust_extinction_magnitude", st, d, "curve", bad)
    call flux_corrected_for_extinction(nan, 1.0_c_double, y, st, d)
    call expect_invalid("flux_corrected_for_extinction", st, d, "flux", bad)
    call colour_excess_from_line_ratio(nan, 2.86_c_double, 2.5_c_double, 3.6_c_double, y, st, d)
    call expect_invalid("colour_excess_from_line_ratio", st, d, "observed_ratio", bad)
    call stellar_colour_excess(nan, 0.44_c_double, y, st, d)
    call expect_invalid("stellar_colour_excess", st, d, "nebular_colour_excess", bad)
    call air_refractivity(99_c_int32_t, 5000.0_c_double, y, st, d)
    call expect_invalid("air_refractivity", st, d, "set", bad)
    call air_wavelength_from_vacuum(99_c_int32_t, 5000.0_c_double, y, st, d)
    call expect_invalid("air_wavelength_from_vacuum", st, d, "set", bad)
    call vacuum_wavelength_from_air(99_c_int32_t, 5000.0_c_double, y, st, d)
    call expect_invalid("vacuum_wavelength_from_air", st, d, "set", bad)
    call velocity_from_redshift(99_c_int32_t, 0.1_c_double, y, st, d)
    call expect_invalid("velocity_from_redshift", st, d, "convention", bad)
    call redshift_from_velocity(99_c_int32_t, 100.0_c_double, y, st, d)
    call expect_invalid("redshift_from_velocity", st, d, "convention", bad)
    call velocity_from_wavelength(99_c_int32_t, 5000.0_c_double, 5000.0_c_double, y, st, d)
    call expect_invalid("velocity_from_wavelength", st, d, "convention", bad)
    call line_width_km_s(nan, 5000.0_c_double, y, st, d)
    call expect_invalid("line_width_km_s", st, d, "width", bad)
    call line_width_intrinsic(nan, 3.0_c_double, y, st, d)
    call expect_invalid("line_width_intrinsic", st, d, "observed_width", bad)
    call k_correction_power_law(nan, 1.0_c_double, y, st, d)
    call expect_invalid("k_correction_power_law", st, d, "redshift", bad)
    call log10_nu_l_nu(nan, 5000.0_c_double, 100.0_c_double, y, st, d)
    call expect_invalid("log10_nu_l_nu", st, d, "flux_density_jy", bad)
  end subroutine invalid_inputs
end program spectrum_replay
