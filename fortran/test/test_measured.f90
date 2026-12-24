! Given the measured generic interfaces, when they run on the 50-digit references of
! tests/data/uncertain_reference.tsv, on invalid deviations, on exact inputs, near a limit and at a jump,
! then values, deviations and gradients agree and the notes and errors are as the guide says.
program test_measured
  use, intrinsic :: iso_c_binding, only: c_int64_t
  use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_quiet_nan, ieee_positive_inf, ieee_is_nan
  use ricemath_conjunction
  implicit none
  integer :: nfail = 0, nrows = 0
  real(dp), parameter :: e5(5) = [1.0_dp, 0.5_dp, 4.0_dp, 0.5_dp, 2.0_dp]

  call replay_reference()
  call exact_and_invalid()
  call limits_and_jumps()
  call plain_unchanged()
  if (nrows < 40) call fail('too few reference rows replayed')
  if (nfail /= 0) error stop 1
  print '(a,i0,a)', 'test_measured: ok, ', nrows, ' reference rows'

contains

  subroutine fail(msg)
    character(len=*), intent(in) :: msg
    nfail = nfail + 1
    print '(2a)', 'FAIL: ', msg
  end subroutine fail

  subroutine near(a, b, tol, msg)
    real(dp), intent(in) :: a, b, tol
    character(len=*), intent(in) :: msg
    if (.not. (abs(a - b) <= tol * max(abs(b), 1.0e-300_dp))) then
      print '(a,2es24.15)', msg // ': ', a, b
      call fail(msg)
    end if
  end subroutine near

  subroutine parse(text, x, n)
    character(len=*), intent(in) :: text
    real(dp), intent(out) :: x(:)
    integer, intent(out) :: n
    integer :: i, start
    logical :: inside
    n = 0
    inside = .false.
    start = 1
    do i = 1, len(text) + 1
      if (i > len(text)) then
        if (inside) then
          n = n + 1
          read (text(start:i - 1), *) x(n)
        end if
      else if (text(i:i) == ' ') then
        if (inside) then
          n = n + 1
          read (text(start:i - 1), *) x(n)
          inside = .false.
        end if
      else if (.not. inside) then
        inside = .true.
        start = i
      end if
    end do
  end subroutine parse

  subroutine split_tabs(line, cells, ncell)
    character(len=*), intent(in) :: line
    integer, intent(out) :: cells(2, 8), ncell
    integer :: i, start
    ncell = 0
    start = 1
    do i = 1, len_trim(line) + 1
      if (i > len_trim(line) .or. line(i:i) == achar(9)) then
        ncell = ncell + 1
        cells(1, ncell) = start
        cells(2, ncell) = i - 1
        start = i + 1
      end if
    end do
  end subroutine split_tabs

  !> Calls the measured form of a function by name; res(1:m) get the results.
  subroutine call_measured(name, v, s, corr, m, res, err)
    character(len=*), intent(in) :: name
    real(dp), intent(in) :: v(:), s(:)
    real(dp), intent(in), optional :: corr(:, :)
    integer, intent(out) :: m
    type(measured_result), intent(out) :: res(3)
    type(rm_error), intent(out) :: err
    type(measured) :: x(7)
    integer :: i
    do i = 1, size(v)
      x(i) = measured(v(i), s(i))
    end do
    m = 1
    select case (name)
    case ('pc_foster'); call pc_foster(x(1:5), x(6), res(1), err, corr)
    case ('pc_chan'); call pc_chan(x(1:5), x(6), res(1), err, corr)
    case ('pc_small_radius'); call pc_small_radius(x(1:5), x(6), res(1), err, corr)
    case ('pc_equal_area_square'); call pc_equal_area_square(x(1:5), x(6), res(1), err, corr)
    case ('pc_small_radius_scaled'); call pc_small_radius_scaled(x(1:5), x(6), x(7), res(1), err, corr)
    case ('pc_max_small_radius'); m = 2; call pc_max_small_radius(x(1:5), x(6), res(1:2), err, corr)
    case ('pc_max_major_axis'); m = 2; call pc_max_major_axis(x(1:5), x(6), res(1:2), err, corr)
    case ('pc_max_orientation_scale'); m = 2; call pc_max_orientation_scale(x(1:5), x(6), res(1:2), err, corr)
    case ('pc_orientation_bounds'); m = 2; call pc_orientation_bounds(x(1:5), x(6), res(1:2), err, corr)
    case ('pc_dilution_scales'); m = 2; call pc_dilution_scales(x(1:5), x(6), x(7), res(1:2), err, corr)
    case ('principal_2d'); m = 3; call principal_2d(x(1), x(2), x(3), res(1:3), err, corr)
    case ('normal_interval'); call normal_interval(x(1), x(2), res(1), err, corr)
    case ('normal_centred'); call normal_centred(x(1), x(2), res(1), err, corr)
    case ('normal_upper_tail'); call normal_upper_tail(x(1), res(1), err, corr)
    case ('normal_upper_quantile'); call normal_upper_quantile(x(1), res(1), err, corr)
    case ('normal_quantile'); call normal_quantile(x(1), res(1), err, corr)
    case ('apsis_gap'); call apsis_gap(x(1), x(2), x(3), x(4), res(1), err, corr)
    case ('encounter_duration'); call encounter_duration(x(1), x(2), x(3), res(1), err, corr)
    case default
      call fail('unknown function ' // name)
      err%status = -1
    end select
  end subroutine call_measured

  !> Plain nominal value of the same call, to compare the bits.
  subroutine plain_value(name, v, out1, ok)
    character(len=*), intent(in) :: name
    real(dp), intent(in) :: v(:)
    real(dp), intent(out) :: out1
    logical, intent(out) :: ok
    real(dp) :: o2(2), o3(3)
    type(rm_error) :: err
    ok = .true.
    out1 = 0.0_dp
    select case (name)
    case ('pc_foster'); call pc_foster(v(1:5), v(6), out1, err)
    case ('pc_chan'); call pc_chan(v(1:5), v(6), out1, err)
    case ('pc_small_radius'); call pc_small_radius(v(1:5), v(6), out1, err)
    case ('pc_equal_area_square'); call pc_equal_area_square(v(1:5), v(6), out1, err)
    case ('pc_small_radius_scaled'); call pc_small_radius_scaled(v(1:5), v(6), v(7), out1, err)
    case ('pc_max_small_radius'); call pc_max_small_radius(v(1:5), v(6), o2, err); out1 = o2(1)
    case ('pc_max_major_axis'); call pc_max_major_axis(v(1:5), v(6), o2, err); out1 = o2(1)
    case ('pc_max_orientation_scale'); call pc_max_orientation_scale(v(1:5), v(6), o2, err); out1 = o2(1)
    case ('pc_orientation_bounds'); call pc_orientation_bounds(v(1:5), v(6), o2, err); out1 = o2(1)
    case ('pc_dilution_scales'); call pc_dilution_scales(v(1:5), v(6), v(7), o2, err); out1 = o2(1)
    case ('principal_2d'); call principal_2d(v(1), v(2), v(3), o3, err); out1 = o3(1)
    case ('normal_interval'); call normal_interval(v(1), v(2), out1, err)
    case ('normal_centred'); call normal_centred(v(1), v(2), out1, err)
    case ('normal_upper_tail'); call normal_upper_tail(v(1), out1, err)
    case ('normal_upper_quantile'); call normal_upper_quantile(v(1), out1, err)
    case ('normal_quantile'); call normal_quantile(v(1), out1, err)
    case ('apsis_gap'); call apsis_gap(v(1), v(2), v(3), v(4), out1, err)
    case ('encounter_duration'); call encounter_duration(v(1), v(2), v(3), out1, err)
    case default; ok = .false.
    end select
  end subroutine plain_value

  subroutine replay_reference()
    character(len=:), allocatable :: path, fname, variant
    character(len=8192) :: line
    integer :: plen, unit, ios, cells(2, 8), ncell, n, ng, m, i, sel
    real(dp) :: v(16), s(16), g(64), want(2), corr(7, 7), plain
    logical :: ok
    type(measured_result) :: res(3)
    type(rm_error) :: err

    call get_environment_variable('RICEMATH_UNCERTAIN_REFERENCE', length=plen)
    if (plen == 0) then
      call fail('RICEMATH_UNCERTAIN_REFERENCE is not set')
      return
    end if
    allocate (character(len=plen) :: path)
    call get_environment_variable('RICEMATH_UNCERTAIN_REFERENCE', path)
    open (newunit=unit, file=path, status='old', action='read', iostat=ios)
    if (ios /= 0) then
      call fail('cannot open the reference file')
      return
    end if
    do
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#') cycle
      call split_tabs(line, cells, ncell)
      if (ncell < 7) cycle
      fname = line(cells(1, 1):cells(2, 1))
      if (len(fname) < 11) cycle
      if (fname(len(fname) - 9:) /= '_propagate') cycle
      fname = fname(1:len(fname) - 10)
      variant = line(cells(1, 2):cells(2, 2))
      call parse(line(cells(1, 3):cells(2, 3)), v, n)
      call parse(line(cells(1, 4):cells(2, 4)), s, n)
      call parse(line(cells(1, 5):cells(2, 5)), g, ng)
      read (line(cells(1, 6):cells(2, 6)), *) want(1)
      read (line(cells(1, 7):cells(2, 7)), *) want(2)
      sel = 1
      if (index(variant, '/') > 0) then
        select case (variant(index(variant, '/') + 1:))
        case ('hi', 'k'); sel = 2
        end select
      end if
      corr = 0.0_dp
      do i = 1, n
        corr(i, i) = 1.0_dp
      end do
      if (index(variant, 'linked') == 1) corr = 1.0_dp
      nrows = nrows + 1
      call call_measured(fname, v(1:n), s(1:n), corr(1:n, 1:n), m, res, err)
      if (err%status /= 0) then
        call fail(fname // ' returned an error')
        cycle
      end if
      call near(res(sel)%std_dev, want(1), 1.0e-9_dp, fname // ' std_dev ' // variant)
      call near(res(sel)%value, want(2), 1.0e-9_dp, fname // ' value ' // variant)
      do i = 1, n
        call near(res(sel)%gradient(i), g(i), 1.0e-9_dp, fname // ' gradient ' // variant)
      end do
      call plain_value(fname, v(1:n), plain, ok)
      if (.not. ok) call fail('no plain call for ' // fname)
      if (sel == 1) then
        if (transfer(plain, 1_c_int64_t) /= transfer(res(1)%value, 1_c_int64_t)) &
          call fail(fname // ' nominal value differs from the plain call')
      end if
      if (index(variant, 'independent') == 1) then
        ! The call without the optional matrix is the independent case.
        call call_measured(fname, v(1:n), s(1:n), m=m, res=res, err=err)
        call near(res(sel)%std_dev, want(1), 1.0e-9_dp, fname // ' std_dev without matrix')
      end if
    end do
    close (unit)
  end subroutine replay_reference

  subroutine exact_and_invalid()
    type(measured_result) :: res(3), r1
    type(rm_error) :: err
    integer :: m
    real(dp) :: bad(6), nan, inf, v6(6), plain
    nan = ieee_value(1.0_dp, ieee_quiet_nan)
    inf = ieee_value(1.0_dp, ieee_positive_inf)
    v6 = [e5, 0.1_dp]
    call call_measured('pc_chan', v6, [0.0_dp, 0.0_dp, 0.0_dp, 0.0_dp, 0.0_dp, 0.0_dp], m=m, res=res, err=err)
    if (err%status /= 0) call fail('exact inputs fail')
    if (res(1)%std_dev /= 0.0_dp) call fail('exact inputs give a deviation')
    if (any(res(1)%gradient(1:6) == 0.0_dp)) call fail('gradient of exact inputs is missing')
    bad = 0.0_dp
    bad(3) = -1.0_dp
    call call_measured('pc_chan', v6, bad, m=m, res=res, err=err)
    if (err%status == 0 .or. trim(err%field) /= 'std_dev') call fail('negative std_dev is not named')
    bad(3) = nan
    call call_measured('pc_chan', v6, bad, m=m, res=res, err=err)
    if (err%status == 0 .or. trim(err%field) /= 'std_dev') call fail('NaN std_dev is not named')
    bad(3) = inf
    call call_measured('pc_chan', v6, bad, m=m, res=res, err=err)
    if (err%status == 0 .or. trim(err%field) /= 'std_dev') call fail('infinite std_dev is not named')
    ! A nominal range error keeps the reason of the plain call.
    call normal_quantile(measured(1.5_dp, 0.0_dp), r1, err)
    if (err%status == 0) call fail('nominal range error is lost')
    call normal_quantile(1.5_dp, plain, err)
    if (err%status == 0) call fail('plain range error is lost')
    call normal_quantile(measured(1.5_dp, 0.0_dp), r1, err, reshape([1.0_dp, 1.0_dp, 1.0_dp], [3, 1]))
    if (err%status == 0 .or. trim(err%field) /= 'correlation') call fail('bad correlation shape is not named')
  end subroutine exact_and_invalid

  subroutine limits_and_jumps()
    type(measured_result) :: r1, r3(3)
    type(rm_error) :: err
    ! Two standard deviations of p leave (0, 1): success with a note that names p.
    call normal_quantile(measured(0.999_dp, 0.001_dp), r1, err)
    if (err%status /= 0) call fail('near limit call failed')
    if (note_text(r1) /= 'near_limit: p') then
      print '(2a)', 'note: ', note_text(r1)
      call fail('near_limit note does not name p')
    end if
    ! A clean call has an empty note.
    call normal_quantile(measured(0.5_dp, 0.001_dp), r1, err)
    if (len(note_text(r1)) /= 0) call fail('clean call has a note')
    ! A nearby corner (q1 = q2 of apsis_gap): success, with a near_limit note for an input of the seam.
    call apsis_gap(measured(2.0_dp, 0.001_dp), measured(0.1_dp, 0.0_dp), measured(3.0_dp, 0.001_dp), &
                   measured(0.4_dp, 0.0_dp), r1, err)
    if (err%status /= 0) call fail('corner call failed')
    if (index(note_text(r1), 'near_limit: a') /= 1) call fail('corner note does not name an input')
    if (.not. (r1%std_dev > 0.0_dp)) call fail('corner deviation missing')
    ! Next to the tangent the slope is large but the step is small: near_limit naming miss.
    call encounter_duration(measured(0.999999_dp, 0.0001_dp), measured(2.0_dp, 0.0001_dp), &
                            measured(1.0_dp, 0.0_dp), r1, err)
    if (err%status /= 0) call fail('near tangent call failed')
    if (note_text(r1) /= 'near_limit: miss') call fail('near tangent note does not name miss')
    ! At the tangent no output is available: the call fails with status 7 and leaves the result at zero.
    call encounter_duration(measured(1.0_dp, 0.0001_dp), measured(2.0_dp, 0.0001_dp), &
                            measured(1.0_dp, 0.0_dp), r1, err)
    if (err%status /= 7) call fail('no available output does not fail with status 7')
    if (r1%value /= 0.0_dp) call fail('failed call wrote a value')
    ! principal_2d next to sxx = syy: only the angle is unavailable; the variances stay usable.
    call principal_2d(measured(1.001_dp, 0.01_dp), measured(0.0_dp, 0.0_dp), measured(1.0_dp, 0.01_dp), r3, err)
    if (err%status /= 0) call fail('principal_2d near the jump fails')
    if (.not. r3(1)%available .or. .not. r3(2)%available) call fail('var_major or var_minor lost')
    if (r3(3)%available) call fail('angle near the jump is not unavailable')
    if (.not. ieee_is_nan(r3(3)%std_dev)) call fail('unavailable output has a deviation')
    if (index(note_text(r3(3)), 'unavailable') /= 1) call fail('unavailable note text')
    ! principal_2d exactly at the seam: every output is unavailable, so the call fails.
    call principal_2d(measured(1.0_dp, 0.01_dp), measured(0.0_dp, 0.0_dp), measured(1.0_dp, 0.01_dp), r3, err)
    if (err%status /= 7) call fail('principal_2d at the seam does not fail with status 7')
  end subroutine limits_and_jumps

  subroutine plain_unchanged()
    real(dp) :: out(3), a
    type(rm_error) :: err
    call closest_approach([0.0_dp, 0.0_dp, 0.0_dp, 1.0_dp, 0.0_dp, 0.0_dp], &
                          [10.0_dp, 3.0_dp, 0.0_dp, -1.0_dp, 0.0_dp, 0.0_dp], out, err)
    if (err%status /= 0 .or. abs(out(1) - 5.0_dp) > 1.0e-12_dp) call fail('plain closest_approach changed')
    call normal_quantile(2.0_dp, a, err)
    if (err%status == 0 .or. a /= 0.0_dp) call fail('plain error behaviour changed')
  end subroutine plain_unchanged

end program test_measured
