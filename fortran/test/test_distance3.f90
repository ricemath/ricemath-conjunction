! Given the reference rows of tests/data/distance3.tsv, when each distance function runs, then the result is
! inside the Rust bound; and a negative d gives invalid_input.
program test_distance3
  use ricemath_conjunction
  implicit none
  integer :: nfail = 0, nrows = 0

  call replay_reference()
  call invalid_input()
  if (nrows < 50) call fail('too few reference rows replayed')
  if (nfail /= 0) error stop 1
  print '(a,i0,a)', 'test_distance3: ok, ', nrows, ' reference rows'

contains

  subroutine fail(msg)
    character(len=*), intent(in) :: msg
    nfail = nfail + 1
    print '(2a)', 'FAIL: ', msg
  end subroutine fail

  subroutine replay_reference()
    character(len=:), allocatable :: line
    character(len=64) :: errtok
    character(len=4096) :: cell
    character(len=32) :: name
    character(len=64) :: otok, stok, xtok
    real(dp) :: a(18), o, scale, got
    type(rm_error) :: err
    integer :: unit, ios, p, q, n, length
    open(newunit=unit, file='../tests/data/distance3.tsv', status='old', action='read', iostat=ios)
    if (ios /= 0) open(newunit=unit, file='tests/data/distance3.tsv', status='old', action='read', iostat=ios)
    if (ios /= 0) open(newunit=unit, file='../../../tests/data/distance3.tsv', status='old', action='read', iostat=ios)
    if (ios /= 0) then
      call fail('cannot open the reference file')
      return
    end if
    allocate(character(len=65536) :: line)
    do
      read(unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#') cycle
      p = index(line, achar(9))
      if (p == 0) cycle
      name = line(1:p-1)
      if (trim(name) /= 'mahalanobis_3d' .and. trim(name) /= 'mahalanobis_3d_tail') cycle
      n = 18
      if (trim(name) == 'mahalanobis_3d_tail') n = 1
      length = len_trim(line)
      do while (p < length)
        q = index(line(p+1:length), achar(9))
        if (q == 0) then
          q = length + 1
        else
          q = p + q
        end if
        cell = line(p+1:q-1)
        p = q
        call replace_bar(cell)
        read(cell, *) a(1:n), errtok, otok, stok, xtok
        o = 0.0_dp
        scale = 1.0_dp
        if (trim(errtok) == '-') then
          read(otok, *) o
          read(stok, *) scale
        end if
        nrows = nrows + 1
        if (n == 1) then
          call mahalanobis_3d_tail(a(1), got, err)
        else
          call mahalanobis_3d(a(1:3), a(4:6), a(7:12), a(13:18), got, err)
        end if
        if (trim(errtok) /= '-') then
          if (err%kind /= rm_invalid_input) call fail('expected invalid_input for ' // trim(errtok))
        else
          if (err%status /= 0) call fail('unexpected error')
          if (.not. (abs(got - o) <= 64.0_dp * epsilon(1.0_dp) * scale * abs(o) + tiny(1.0_dp))) then
            print '(a,2es24.15)', 'row: ', got, o
            call fail('value outside the bound')
          end if
        end if
      end do
    end do
    close(unit)
  end subroutine replay_reference

  subroutine replace_bar(text)
    character(len=*), intent(inout) :: text
    integer :: i
    do i = 1, len_trim(text)
      if (text(i:i) == '|') text(i:i) = ' '
    end do
  end subroutine replace_bar

  subroutine invalid_input()
    type(rm_error) :: err
    real(dp) :: out
    call mahalanobis_3d_tail(-1.0_dp, out, err)
    if (err%kind /= rm_invalid_input) call fail('tail: negative d is not invalid_input')
    if (trim(err%field) /= 'd') call fail('tail: the error does not name d')
    call mahalanobis_3d_tail(2.0_dp, out, err)
    if (abs(out - 0.261464129949111_dp) > 1.0e-14_dp) call fail('tail at 2')
  end subroutine invalid_input

end program test_distance3
