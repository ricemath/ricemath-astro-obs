! Checks the measured generic interfaces against tests/data/uncertain_reference.tsv and the
! rules of the owner (covariance, exact inputs, errors, limits). Usage: uncertain_conformance <tsv>
program uncertain_conformance
  use, intrinsic :: iso_c_binding
  use ricemath_astro_obs
  use uncertain_dispatch
  implicit none
  integer :: failures = 0, rows = 0

  call replay_table()
  call plain_and_specifics()
  call covariance_rules()
  call input_errors()
  call limit_note()
  call corner_and_failure()
  if (failures == 0) then
    print '(a,i0,a)', 'CONFORMANCE OK ', rows, ' rows'
  else
    print '(a,i0)', 'CONFORMANCE FAILED ', failures
    stop 1
  end if

contains

  subroutine check(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    if (.not. ok) then
      failures = failures + 1
      print '(2a)', 'FAIL: ', what
    end if
  end subroutine check

  !> Relative 1e-9 plus tiny, as in the replay of the Rust tests (the quadrature of
  !> airmass_exponential is the weakest); tiny is 1e-14 of the largest derivative of the row.
  logical function near(a, b, tiny)
    real(c_double), intent(in) :: a, b
    real(c_double), intent(in), optional :: tiny
    real(c_double) :: t
    t = 1.0d-300
    if (present(tiny)) t = tiny
    near = abs(a - b) <= 1.0d-9 * abs(b) + t
  end function near

  !> Split a tab separated line into the name, the count and fields 3 to 18 (blank ones stay zero).
  subroutine fields(line, name, n, f)
    character(len=*), intent(in) :: line
    character(len=64), intent(out) :: name
    integer, intent(out) :: n
    real(c_double), intent(out) :: f(16)
    integer :: col, first, i, last, ios
    col = 1
    first = 1
    f = 0
    n = 0
    name = ' '
    do i = 1, len_trim(line) + 1
      if (i == len_trim(line) + 1 .or. line(i:i) == achar(9)) then
        last = i - 1
        if (col == 1) name = line(first:last)
        if (col == 2) read (line(first:last), *) n
        if (col >= 3 .and. col <= 18 .and. last >= first) then
          read (line(first:last), *, iostat=ios) f(col - 2)
        end if
        col = col + 1
        first = i + 1
      end if
    end do
  end subroutine fields

  subroutine replay_table()
    character(len=1024) :: path, line
    character(len=64) :: name
    integer :: u, ios, n, i
    real(c_double) :: f(16), s(8), pv, sd
    real(c_double), allocatable :: no_corr(:,:)
    type(astroobs_propagated) :: mo
    integer(c_int32_t) :: st, pst
    logical :: known
    call get_command_argument(1, path)
    open (newunit=u, file=trim(path), status='old', action='read')
    read (u, '(a)') line
    do
      read (u, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (len_trim(line) == 0) cycle
      call fields(line, name, n, f)
      s = 1
      call measured_by_name(trim(name), f(1:n), s(1:n), no_corr, mo, st, pv, pst, known)
      if (.not. known) cycle
      rows = rows + 1
      call check(st == astroobs_ok .and. pst == astroobs_ok, trim(name)//' status')
      if (st /= astroobs_ok) cycle
      sd = 0
      do i = 1, n
        call check(near(mo%gradient(i), f(8 + i), 1.0d-14 * maxval(abs(f(9:8 + n))) + 1.0d-30), trim(name)//' gradient')
        sd = sd + f(8 + i)**2
      end do
      call check(mo%n == n, trim(name)//' gradient size')
      call check(near(mo%std_dev, sqrt(sd), 1.0d-14 * sqrt(sd) + 1.0d-30), trim(name)//' std_dev')
      call check(transfer(mo%value, 1_c_int64_t) == transfer(pv, 1_c_int64_t), trim(name)//' value bits')
    end do
    close (u)
  end subroutine replay_table

  subroutine plain_and_specifics()
    real(c_double) :: pv
    real(c_float) :: pf
    integer(c_int32_t) :: st
    call airmass_spherical(0.5_c_double, 758.0_c_double, pv, st)
    call check(st == astroobs_ok, 'plain f64 still available')
    call airmass_spherical(0.5_c_float, 758.0_c_float, pf, st)
    call check(st == astroobs_ok, 'plain f32 still available')
    call airmass_spherical_f64(0.5_c_double, 758.0_c_double, pv, st)
    call check(st == astroobs_ok, 'specific name still available')
    call airmass_spherical(-1.0_c_double, 758.0_c_double, pv, st)
    call check(iand(st, 255_c_int32_t) == astroobs_invalid_input, 'plain error status unchanged')
  end subroutine plain_and_specifics

  subroutine covariance_rules()
    type(astroobs_propagated) :: p, q
    integer(c_int32_t) :: st
    real(c_double) :: r(3, 3), g(3), u(3), var
    integer :: i, j
    type(astroobs_measured) :: m1, m2, m3
    u = [0.1_c_double, 0.01_c_double, 0.05_c_double]
    m1 = astroobs_measured(10.0_c_double, u(1))
    m2 = astroobs_measured(0.2_c_double, u(2))
    m3 = astroobs_measured(1.5_c_double, u(3))
    call observed_magnitude(m1, m2, m3, p, st)
    call check(st == astroobs_ok, 'covariance base call')
    g = p%gradient(1:3)
    var = sum((g * u)**2)
    call check(near(p%std_dev, sqrt(var)), 'omitted matrix is identity')
    r = 0
    do i = 1, 3
      r(i, i) = 1
    end do
    call observed_magnitude(m1, m2, m3, q, st, corr=r)
    call check(near(q%std_dev, p%std_dev), 'identity matrix equals omission')
    r(1, 2) = 0.5_c_double
    r(2, 1) = 0.5_c_double
    r(1, 3) = -0.25_c_double
    r(3, 1) = -0.25_c_double
    call observed_magnitude(m1, m2, m3, q, st, corr=r)
    var = 0
    do i = 1, 3
      do j = 1, 3
        var = var + g(i) * g(j) * u(i) * u(j) * r(i, j)
      end do
    end do
    call check(near(q%std_dev, sqrt(var)), 'correlated variance is the double sum')
    call observed_magnitude(astroobs_exact(10.0_c_double), m2, astroobs_exact(1.5_c_double), q, st)
    call check(near(q%std_dev, abs(g(2)) * u(2)), 'exact inputs contribute zero')
    call observed_magnitude(astroobs_exact(10.0_c_double), astroobs_exact(0.2_c_double), &
      astroobs_exact(1.5_c_double), q, st)
    call check(abs(q%std_dev) <= 0 .and. st == astroobs_ok, 'all exact gives zero deviation')
    call observed_magnitude(m1, m2, m3, q, st, corr=r(1:2, 1:2))
    call check(st == astroobs_invalid_input, 'wrong matrix shape is invalid input')
  end subroutine covariance_rules

  subroutine input_errors()
    type(astroobs_propagated) :: p
    type(astroobs_error_detail) :: d
    integer(c_int32_t) :: st
    real(c_double) :: bad(3)
    integer :: i
    bad(1) = -1.0_c_double
    bad(2) = transfer(9218868437227405312_c_int64_t, 1.0_c_double)
    bad(3) = transfer(9221120237041090560_c_int64_t, 1.0_c_double)
    do i = 1, 3
      call plate_scale(astroobs_measured(1000.0_c_double, bad(i)), p, st, d)
      call check(iand(st, 255_c_int32_t) == astroobs_invalid_input, 'bad std_dev status')
      call check(astroobs_detail_field(d) == 'std_dev', 'bad std_dev names the field')
    end do
    call plate_scale(astroobs_measured(-1.0_c_double, 0.0_c_double), p, st, d)
    call check(iand(st, 255_c_int32_t) == astroobs_invalid_input, 'invalid nominal value')
    call check(astroobs_detail_field(d) == 'focal_length', 'invalid nominal names the input')
  end subroutine input_errors

  subroutine limit_note()
    type(astroobs_propagated) :: p
    integer(c_int32_t) :: st
    call plate_scale(astroobs_measured(1.0_c_double, 0.8_c_double), p, st)
    call check(st == astroobs_ok, 'near limit still succeeds')
    call check(iand(p%note, 255_c_int32_t) == astroobs_note_near_limit, 'near_limit kind')
    call check(astroobs_note_text(p) == 'near_limit: focal_length', 'near_limit text names the input')
    call plate_scale(astroobs_measured(1000.0_c_double, 1.0_c_double), p, st)
    call check(p%note == 0 .and. astroobs_note_kind_text(p%note) == 'no report', 'no note far from limit')
  end subroutine limit_note

  !> A seam within two deviations is a corner: status ok, a note, a finite deviation. A failed
  !> call leaves the result unchanged, as a call with no usable output must.
  subroutine corner_and_failure()
    type(astroobs_propagated) :: p, keep
    integer(c_int32_t) :: st
    call airmass_spherical(astroobs_measured(1.5707963267948966_c_double, 1.0d-6), &
      astroobs_exact(758.0_c_double), p, st)
    call check(st == astroobs_ok, 'corner at the seam succeeds')
    call check(iand(p%note, 255_c_int32_t) == astroobs_note_near_limit, 'corner reports near_limit')
    call check(astroobs_note_text(p) == 'near_limit: zenith', 'corner text names the input')
    call check(p%std_dev > 0 .and. p%std_dev < huge(1.0_c_double), 'corner deviation is finite')
    call magnitude_sum(astroobs_measured(5.0_c_double, 0.01_c_double), &
      astroobs_measured(5.0_c_double, 0.01_c_double), p, st)
    call check(st == astroobs_ok .and. p%std_dev > 0, 'equal slopes at the seam give a deviation')
    keep = p
    call airmass_spherical(astroobs_measured(-1.0_c_double, 0.0_c_double), &
      astroobs_exact(758.0_c_double), p, st)
    call check(st /= astroobs_ok, 'failing call reports a status')
    call check(abs(p%value - keep%value) <= 0 .and. p%note == keep%note, 'failed call leaves out unchanged')
  end subroutine corner_and_failure

end program uncertain_conformance
