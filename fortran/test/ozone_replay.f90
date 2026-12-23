! Replays tests/data/ozone.tsv and ozone_f32.tsv (read in place) against the Fortran module.
! Usage: ozone_replay <tests/data folder>. Exit code 0 when every row agrees.
program ozone_replay
  use, intrinsic :: iso_c_binding
  use ricemath_astro_obs
  use replay_dispatch
  implicit none
  integer :: bad
  bad = 0
  call run("ozone.tsv", 64, bad)
  call run("ozone_f32.tsv", 32, bad)
  call mismatch(bad)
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

  subroutine list(cell, vals, m)
    character(len=*), intent(in) :: cell
    real(c_double), intent(inout) :: vals(:)
    integer, intent(inout) :: m
    integer :: i, s
    s = 1
    do i = 1, len_trim(cell) + 1
      if (i > len_trim(cell) .or. cell(i:i) == ',') then
        m = m + 1
        read (cell(s:i - 1), *) vals(m)
        s = i + 1
      end if
    end do
  end subroutine list

  subroutine run(file, lane, bad)
    character(len=*), intent(in) :: file
    integer, intent(in) :: lane
    integer, intent(inout) :: bad
    character(len=2048) :: line, folder
    character(len=64) :: want
    character(len=:), allocatable :: cells(:)
    real(c_double) :: a(64), res(2), o, scale, tol, eps
    integer :: u, ios, nc, n, m1, m2, i, rows, errs, skipped, nbad
    integer(c_int32_t) :: status
    type(astroobs_error_detail) :: detail
    logical :: known
    call get_command_argument(1, folder)
    open (newunit=u, file=trim(folder)//"/"//file, status="old", action="read")
    eps = 2.0_c_double**(-52)
    if (lane == 32) eps = 2.0_c_double**(-23)
    rows = 0
    errs = 0
    skipped = 0
    nbad = 0
    do
      read (u, "(a)", iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == "#" .or. line(1:9) == "function"//char(9) .or. len_trim(line) == 0) cycle
      call split(line, cells, nc)
      a = 0
      n = 0
      m1 = 0
      m2 = 0
      if (trim(cells(1)) == "ozone_cross_section_interpolated" .or. &
          trim(cells(1)) == "ozone_optical_depth_from_table") then
        call list(trim(cells(2)), a, m1)
        n = m1
        call list(trim(cells(3)), a(n + 1:), m2)
        n = n + m2
        if (m1 /= m2) then
          skipped = skipped + 1
          cycle
        end if
        do i = 4, 5
          if (trim(cells(i)) /= "-") then
            n = n + 1
            call scalar(cells(i), a(n))
          end if
        end do
      else
        do i = 2, 5
          if (trim(cells(i)) /= "-") then
            n = n + 1
            call scalar(cells(i), a(n))
          end if
        end do
      end if
      detail = astroobs_error_detail()
      call call_by_name(lane, trim(cells(1)), n, a(1:n), res, status, detail, known)
      rows = rows + 1
      if (.not. known) then
        nbad = nbad + 1
      else if (trim(cells(6)) == "-") then
        read (cells(7), *) o
        read (cells(8), *) scale
        tol = 16.0_c_double * eps * scale
        if (status /= astroobs_ok) then
          nbad = nbad + 1
        else if (abs(res(1) - o) > tol) then
          nbad = nbad + 1
          print *, "FAIL ", trim(cells(1)), res(1), o
        end if
      else
        errs = errs + 1
        want = trim(cells(6))
        if (trim(cells(6)) == "NoValue") then
          if (iand(status, 255_c_int32_t) /= astroobs_no_value) nbad = nbad + 1
        else if (iand(status, 255_c_int32_t) /= astroobs_invalid_input) then
          nbad = nbad + 1
        else if (astroobs_detail_field(detail) /= want(14:)) then
          nbad = nbad + 1
          print *, "FAIL field ", trim(cells(1)), " ", astroobs_detail_field(detail)
        end if
      end if
    end do
    close (u)
    print "(a,a,a,i0,a,i0,a,i0,a,i0)", "ozone_replay ", file, ": rows=", rows, " error-rows=", errs, &
      " skipped=", skipped, " failed=", nbad
    if (nbad > 0 .or. rows == 0) bad = bad + 1
  end subroutine run

  subroutine scalar(cell, v)
    character(len=*), intent(in) :: cell
    real(c_double), intent(out) :: v
    select case (trim(cell))
    case ("nan")
      v = transfer(int(z"7FF8000000000000", c_int64_t), v)
    case ("inf")
      v = transfer(int(z"7FF0000000000000", c_int64_t), v)
    case ("-inf")
      v = transfer(int(z"FFF0000000000000", c_int64_t), v)
    case default
      read (cell, *) v
    end select
  end subroutine scalar

  !> Lists of different length: the wrapper must answer an invalid-input error.
  subroutine mismatch(bad)
    integer, intent(inout) :: bad
    real(c_double) :: w(3), c(2), y
    integer(c_int32_t) :: st
    type(astroobs_error_detail) :: d
    w = [300.0_c_double, 310.0_c_double, 320.0_c_double]
    c = [1.0e-19_c_double, 9.0e-20_c_double]
    call ozone_cross_section_interpolated(w, c, 305.0_c_double, y, st, d)
    if (iand(st, 255_c_int32_t) /= astroobs_invalid_input) then
      bad = bad + 1
      print *, "FAIL mismatch status", st
    end if
  end subroutine mismatch
end program ozone_replay
