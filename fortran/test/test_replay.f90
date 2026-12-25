! Given the results of the C library for every f64 fixture case (one line per case), when each case is
! called from Fortran, then the status, the field and every result bit agree.
program test_replay
  use, intrinsic :: iso_c_binding, only: c_int64_t
  use ricemath_conjunction
  implicit none
  integer, parameter :: i8 = c_int64_t
  character(len=:), allocatable :: path
  character(len=8192) :: line
  integer :: unit, ios, plen, ncase, nbad, nend, nrows
  integer :: tabs(8), nt, i, fn, want_status, nargs, nres
  real(dp) :: a(1024), want(16), out(16)
  type(rm_error) :: err
  logical :: seen(0:30), same
  character(len=64) :: field_want

  call get_environment_variable('RICEMATH_CONJUNCTION_RESULTS', length=plen)
  if (plen == 0) then
    print '(a)', 'FAIL: RICEMATH_CONJUNCTION_RESULTS is not set'
    error stop 1
  end if
  allocate (character(len=plen) :: path)
  call get_environment_variable('RICEMATH_CONJUNCTION_RESULTS', path)
  open (newunit=unit, file=path, status='old', action='read', iostat=ios)
  if (ios /= 0) error stop 'cannot open the results file'

  ncase = 0; nbad = 0; nend = -1; nrows = 0; seen = .false.
  do
    read (unit, '(a)', iostat=ios) line
    if (ios /= 0) exit
    if (line(1:4) == 'END ') then
      read (line(5:), *) nend
      cycle
    end if
    if (line(1:1) /= 'R') cycle
    nrows = nrows + 1
    if (line(3:5) /= 'f64') cycle
    nt = 0
    do i = 1, len_trim(line)
      if (line(i:i) == achar(9)) then
        nt = nt + 1
        if (nt <= 8) tabs(nt) = i
      end if
    end do
    if (nt < 7) error stop 'bad line'
    read (line(tabs(2) + 1:tabs(3) - 1), *) fn
    ! Functions that this package does not offer yet (the 3D miss distance) are not replayed.
    if (fn > 30) cycle
    call words(line(tabs(4) + 1:tabs(5) - 1), a, nargs)
    call words(line(tabs(5) + 1:tabs(6) - 1), want, nres)
    read (line(tabs(6) + 1:tabs(7) - 1), *) want_status
    if (nt >= 8) then
      field_want = line(tabs(7) + 1:len_trim(line))
    else
      field_want = line(tabs(7) + 1:len_trim(line))
    end if
    if (trim(field_want) == '-') field_want = ''
    call run(fn, a(:nargs), out, err)
    ncase = ncase + 1
    seen(fn) = .true.
    same = err%status == want_status
    if (same .and. want_status == 0) then
      do i = 1, nres
        if (transfer(out(i), 0_i8) /= transfer(want(i), 0_i8)) same = .false.
      end do
    end if
    if (same .and. want_status /= 0) same = trim(err%field) == trim(field_want)
    if (.not. same) then
      nbad = nbad + 1
      print '(a,i0,a,i0,a,i0)', 'mismatch: function ', fn, ' status ', err%status, ' wanted ', want_status
    end if
  end do
  close (unit)

  if (nend /= nrows) error stop 'the END count differs from the number of rows'
  if (.not. all(seen)) error stop 'a function has no f64 case'
  if (nbad /= 0) error stop 'replay mismatch'
  print '(a,i0,a)', 'replay: ', ncase, ' cases agree with the C library'

contains

  subroutine words(s, v, n)
    character(len=*), intent(in) :: s
    real(dp), intent(out) :: v(:)
    integer, intent(out) :: n
    integer :: p, q
    n = 0
    p = 1
    do while (p <= len(s))
      if (s(p:p) == ' ') then
        p = p + 1
        cycle
      end if
      q = p
      do while (q <= len(s))
        if (s(q:q) == ' ') exit
        q = q + 1
      end do
      n = n + 1
      v(n) = hex_double(s(p:q - 1))
      p = q
    end do
  end subroutine words

  function hex_double(h) result(x)
    character(len=*), intent(in) :: h
    real(dp) :: x
    integer(i8) :: bits
    integer :: i, d
    bits = 0_i8
    do i = 1, len(h)
      d = index('0123456789abcdef', h(i:i)) - 1
      bits = ior(ishft(bits, 4), int(d, i8))
    end do
    x = transfer(bits, x)
  end function hex_double

  subroutine run(fn, a, o, err)
    integer, intent(in) :: fn
    real(dp), intent(in) :: a(:)
    real(dp), intent(out) :: o(:)
    type(rm_error), intent(out) :: err
    type(rm_monte_carlo) :: mc
    o = 0.0_dp
    select case (fn)
    case (0); call closest_approach(a(1:6), a(7:12), o(1:3), err)
    case (1); call encounter_frame(a(1:6), a(7:12), o(1:9), err)
    case (2); call rtn_frame(a(1:6), o(1:9), err)
    case (3); call cov_rtn_to_inertial(a(1:6), a(7:12), o(1:6), err)
    case (4); call cov_inertial_to_rtn(a(1:6), a(7:12), o(1:6), err)
    case (5); call encounter_plane(a(1:6), a(7:12), a(13:18), a(19:24), o(1:5), err)
    case (6); call principal_2d(a(1), a(2), a(3), o(1:3), err)
    case (7); call mahalanobis_2d(a(1:5), o(1), err)
    case (8); call pc_small_radius(a(1:5), a(6), o(1), err)
    case (9); call normal_interval(a(1), a(2), o(1), err)
    case (10); call normal_centred(a(1), a(2), o(1), err)
    case (11); call pc_foster(a(1:5), a(6), o(1), err)
    case (12); call pc_chan(a(1:5), a(6), o(1), err)
    case (13); call pc_equal_area_square(a(1:5), a(6), o(1), err)
    case (14); call pc_max_small_radius(a(1:5), a(6), o(1:2), err)
    case (15); call apsis_gap(a(1), a(2), a(3), a(4), o(1), err)
    case (16); call encounter_duration(a(1), a(2), a(3), o(1), err)
    case (17); call pc_orientation_bounds(a(1:5), a(6), o(1:2), err)
    case (18); call pc_max_major_axis(a(1:5), a(6), o(1:2), err)
    case (19); call pc_max_orientation_scale(a(1:5), a(6), o(1:2), err)
    case (20); call pc_small_radius_scaled(a(1:5), a(6), a(7), o(1), err)
    case (21); call pc_dilution_scales(a(1:5), a(6), a(7), o(1:2), err)
    case (22); call normal_upper_tail(a(1), o(1), err)
    case (23); call normal_upper_quantile(a(1), o(1), err)
    case (24); call normal_quantile(a(1), o(1), err)
    case (25); call ellipsoid_entry_exit(a(1:3), a(4:6), a(7:9), o(1:2), err)
    case (26); call ellipsoid_duration(a(1:3), a(4:6), a(7:9), o(1), err)
    case (27); call encounter_plane_rtn(a(1:6), a(7:12), a(13:18), a(19:24), o(1:5), err)
    case (28); call relative_state_rtn(a(1:6), a(7:12), o(1:6), err)
    case (29); call miss_vector_rtn(a(1:6), a(7:12), o(1:3), err)
    case (30)
      call pc_monte_carlo(a(1:6), a(7:42), a(43), a(45:), a(44), mc, err)
      o(1:5) = [real(mc%hits, dp), real(mc%samples, dp), mc%pc, mc%lo, mc%hi]
    case default
      err%status = -1
    end select
  end subroutine run

end program test_replay
