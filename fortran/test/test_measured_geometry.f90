! Given the measured forms of the twelve geometry functions, when they run on the 50-digit references of
! tests/data/uncertain_geometry.tsv and on an invalid deviation, then values, gradients and deviations agree
! and the caller gets invalid_input.
program test_measured_geometry
  use ricemath_conjunction
  implicit none
  integer :: nfail = 0, nrows = 0

  call replay_reference()
  call invalid_input()
  if (nrows < 24) call fail('too few reference rows replayed')
  if (nfail /= 0) error stop 1
  print '(a,i0,a)', 'test_measured_geometry: ok, ', nrows, ' reference rows'

contains

  subroutine fail(msg)
    character(len=*), intent(in) :: msg
    nfail = nfail + 1
    print '(2a)', 'FAIL: ', msg
  end subroutine fail

  subroutine close_to(a, b, top, tol, msg)
    real(dp), intent(in) :: a, b, top, tol
    character(len=*), intent(in) :: msg
    if (.not. (abs(a - b) <= tol * top + 1.0e-300_dp)) then
      print '(a,2es24.15)', msg // ': ', a, b
      call fail(msg)
    end if
  end subroutine close_to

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
        if (ncell > 8) return
        cells(1, ncell) = start
        cells(2, ncell) = i - 1
        start = i + 1
      end if
    end do
  end subroutine split_tabs

  !> Calls the measured form named `name`; res(1:m) get the results.
  subroutine call_measured(name, v, s, corr, m, res, err)
    character(len=*), intent(in) :: name
    real(dp), intent(in) :: v(:), s(:), corr(:, :)
    integer, intent(out) :: m
    type(measured_result), intent(out) :: res(9)
    type(rm_error), intent(out) :: err
    type(measured) :: x(24)
    integer :: i
    do i = 1, size(v)
      x(i) = measured(v(i), s(i))
    end do
    m = 1
    select case (name)
    case ('closest_approach'); m = 3; call closest_approach(x(1:6), x(7:12), res(1:3), err, corr)
    case ('encounter_frame'); m = 9; call encounter_frame(x(1:6), x(7:12), res(1:9), err, corr)
    case ('rtn_frame'); m = 9; call rtn_frame(x(1:6), res(1:9), err, corr)
    case ('cov_rtn_to_inertial'); m = 6; call cov_rtn_to_inertial(x(1:6), x(7:12), res(1:6), err, corr)
    case ('cov_inertial_to_rtn'); m = 6; call cov_inertial_to_rtn(x(1:6), x(7:12), res(1:6), err, corr)
    case ('encounter_plane'); m = 5
      call encounter_plane(x(1:6), x(7:12), x(13:18), x(19:24), res(1:5), err, corr)
    case ('encounter_plane_rtn'); m = 5
      call encounter_plane_rtn(x(1:6), x(7:12), x(13:18), x(19:24), res(1:5), err, corr)
    case ('relative_state_rtn'); m = 6; call relative_state_rtn(x(1:6), x(7:12), res(1:6), err, corr)
    case ('miss_vector_rtn'); m = 3; call miss_vector_rtn(x(1:6), x(7:12), res(1:3), err, corr)
    case ('mahalanobis_2d'); call mahalanobis_2d(x(1:5), res(1), err, corr)
    case ('ellipsoid_entry_exit'); m = 2
      call ellipsoid_entry_exit(x(1:3), x(4:6), x(7:9), res(1:2), err, corr)
    case ('ellipsoid_duration'); call ellipsoid_duration(x(1:3), x(4:6), x(7:9), res(1), err, corr)
    case default
      m = 0
      call fail('unknown function ' // name)
    end select
  end subroutine call_measured

  subroutine replay_reference()
    character(len=:), allocatable :: path
    character(len=16384) :: line
    integer :: plen, unit, ios, cells(2, 8), ncell, n, nj, nv, nd, m, i, j, k
    real(dp) :: v(32), s(32), jac(256), want(16), wsd(16), rho, corr(24, 24), top
    type(measured_result) :: res(9)
    type(rm_error) :: err

    call get_environment_variable('RICEMATH_UNCERTAIN_GEOMETRY', length=plen)
    if (plen == 0) then
      call fail('RICEMATH_UNCERTAIN_GEOMETRY is not set')
      return
    end if
    allocate (character(len=plen) :: path)
    call get_environment_variable('RICEMATH_UNCERTAIN_GEOMETRY', path)
    open (newunit=unit, file=path, status='old', action='read', iostat=ios)
    if (ios /= 0) then
      call fail('cannot open the geometry reference file')
      return
    end if
    do
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#') cycle
      call split_tabs(line, cells, ncell)
      if (ncell < 8) cycle
      read (line(cells(1, 2):cells(2, 2)), *) rho
      call parse(line(cells(1, 3):cells(2, 3)), v, n)
      call parse(line(cells(1, 4):cells(2, 4)), s, nd)
      call parse(line(cells(1, 5):cells(2, 5)), want, nv)
      call parse(line(cells(1, 6):cells(2, 6)), jac, nj)
      call parse(line(cells(1, 8):cells(2, 8)), wsd, nd)
      corr = 0.0_dp
      do i = 1, n
        do j = 1, n
          corr(i, j) = rho**abs(i - j)
        end do
      end do
      nrows = nrows + 1
      call call_measured(line(cells(1, 1):cells(2, 1)), v(1:n), s(1:n), corr(1:n, 1:n), m, res, err)
      if (err%status /= 0 .or. m /= nv .or. nj /= m * n) then
        call fail(line(cells(1, 1):cells(2, 1)) // ' returned an error or a wrong size')
        cycle
      end if
      top = maxval(abs(want(1:m)))
      do k = 1, m
        call close_to(res(k)%value, want(k), top, 1.0e-12_dp, line(cells(1, 1):cells(2, 1)) // ' value')
      end do
      top = maxval(abs(wsd(1:m)))
      do k = 1, m
        call close_to(res(k)%std_dev, wsd(k), top, 1.0e-6_dp, line(cells(1, 1):cells(2, 1)) // ' std_dev')
      end do
      top = maxval(abs(jac(1:nj)))
      do k = 1, m
        do i = 1, n
          call close_to(res(k)%gradient(i), jac((k - 1) * n + i), top, 1.0e-6_dp, &
                        line(cells(1, 1):cells(2, 1)) // ' gradient')
        end do
      end do
    end do
    close (unit)
  end subroutine replay_reference

  subroutine invalid_input()
    type(measured) :: a(6), b(6)
    type(measured_result) :: out(9)
    type(rm_error) :: err
    a = [measured(7000.0_dp, 0.0_dp), measured(0.0_dp, 0.0_dp), measured(0.0_dp, 0.0_dp), &
         measured(0.0_dp, 0.0_dp), measured(7.5_dp, -1.0_dp), measured(0.0_dp, 0.0_dp)]
    b = [measured(7001.0_dp, 0.0_dp), measured(2.0_dp, 0.0_dp), measured(0.5_dp, 0.0_dp), &
         measured(0.0_dp, 0.0_dp), measured(7.0_dp, 0.0_dp), measured(0.1_dp, 0.0_dp)]
    call rtn_frame(a, out, err)
    if (err%kind /= rm_invalid_input) call fail('rtn_frame: negative std_dev is not invalid_input')
    call closest_approach(a, b, out(1:3), err)
    if (err%kind /= rm_invalid_input) call fail('closest_approach: negative std_dev is not invalid_input')
    a(5)%std_dev = 0.0_dp
    call rtn_frame(a, out, err, reshape([1.0_dp, 0.0_dp, 0.0_dp, 1.0_dp], [2, 2]))
    if (err%kind /= rm_invalid_input) call fail('rtn_frame: a wrong correlation size is not invalid_input')
  end subroutine invalid_input

end program test_measured_geometry
