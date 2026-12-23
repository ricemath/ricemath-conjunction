! Fortran binding of the ricemath conjunction C library (iso_c_binding).
! Every routine checks its inputs in the C library. On a rejected input the routine sets err%status
! to a value other than zero, sets the result to zero and returns; the program goes on.
! Units: lengths use one unit L and times one unit t (you choose them); speeds L/t; covariances L**2;
! angles are in radians; probabilities have no unit.
! A state is (rx, ry, rz, vx, vy, vz). A covariance is (xx, xy, xz, yy, yz, zz).
! An encounter is (xm, zm, sxx, sxz, szz). A vector is (x, y, z).
module ricemath_conjunction
  use, intrinsic :: iso_c_binding, only: c_double, c_int32_t, c_int64_t, c_char, c_ptr, c_f_pointer, &
                                          c_null_char, c_associated
  implicit none
  private
  integer, parameter, public :: dp = c_double
  integer, parameter, public :: rm_ok = 0, rm_invalid_input = 1, rm_no_value = 2, rm_no_convergence = 3, &
                                rm_null_pointer = 4, rm_panic = 5, rm_unknown_error = 6

  !> The result status of a call: status 0 is success.
  type, public :: rm_error
    integer :: status = 0            !! the C status (kind + 256 * (argument position + 1))
    integer :: kind = 0              !! the kind of error, one of the rm_* constants
    character(len=16) :: kind_name = 'ok'
    character(len=32) :: field = ''  !! the name of the input that is wrong, can be empty
    character(len=128) :: reason = '' !! a short text that tells why
  end type rm_error

  type, bind(c) :: detail_t
    integer(c_int32_t) :: code
    integer(c_int32_t) :: set
    integer(c_int64_t) :: expected
    integer(c_int64_t) :: found
    integer(c_int64_t) :: index
    real(c_double) :: expected_value
    real(c_double) :: found_value
    character(kind=c_char) :: field(32)
    character(kind=c_char) :: reason(128)
  end type detail_t

  !> Counts are integers; pc, lo and hi are dimensionless probabilities.
  type, bind(c), public :: rm_monte_carlo
    integer(c_int64_t) :: hits, samples
    real(c_double) :: pc, lo, hi
  end type rm_monte_carlo

  interface
    function c_pc_monte_carlo(relative, covariance, r, normals, n, alpha, out, det) &
      bind(c, name='rm_conjunction_pc_monte_carlo') result(st)
      import :: c_double, c_int32_t, c_int64_t, detail_t, rm_monte_carlo
      real(c_double), intent(in) :: relative(*), covariance(*), normals(*)
      real(c_double), value :: r, alpha
      integer(c_int64_t), value :: n
      type(rm_monte_carlo), intent(out) :: out
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_pc_monte_carlo
    function c_kind(code) bind(c, name='rm_conjunction_error_kind') result(k)
      import :: c_int32_t
      integer(c_int32_t), value :: code
      integer(c_int32_t) :: k
    end function c_kind
    function c_kind_name(code) bind(c, name='rm_conjunction_error_kind_name') result(p)
      import :: c_int32_t, c_ptr
      integer(c_int32_t), value :: code
      type(c_ptr) :: p
    end function c_kind_name
    function c_version() bind(c, name='rm_conjunction_version') result(p)
      import :: c_ptr
      type(c_ptr) :: p
    end function c_version

    function c_closest_approach(s1,s2,out,det) bind(c, name='rm_conjunction_closest_approach') result(st)
      import :: c_double, c_int32_t, detail_t
      real(c_double), intent(in) :: s1(*)
      real(c_double), intent(in) :: s2(*)
      real(c_double), intent(out) :: out(*)
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_closest_approach
    function c_encounter_frame(s1,s2,out,det) bind(c, name='rm_conjunction_encounter_frame') result(st)
      import :: c_double, c_int32_t, detail_t
      real(c_double), intent(in) :: s1(*)
      real(c_double), intent(in) :: s2(*)
      real(c_double), intent(out) :: out(*)
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_encounter_frame
    function c_rtn_frame(s,out,det) bind(c, name='rm_conjunction_rtn_frame') result(st)
      import :: c_double, c_int32_t, detail_t
      real(c_double), intent(in) :: s(*)
      real(c_double), intent(out) :: out(*)
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_rtn_frame
    function c_cov_rtn_to_inertial(s,c,out,det) bind(c, name='rm_conjunction_cov_rtn_to_inertial') result(st)
      import :: c_double, c_int32_t, detail_t
      real(c_double), intent(in) :: s(*)
      real(c_double), intent(in) :: c(*)
      real(c_double), intent(out) :: out(*)
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_cov_rtn_to_inertial
    function c_cov_inertial_to_rtn(s,c,out,det) bind(c, name='rm_conjunction_cov_inertial_to_rtn') result(st)
      import :: c_double, c_int32_t, detail_t
      real(c_double), intent(in) :: s(*)
      real(c_double), intent(in) :: c(*)
      real(c_double), intent(out) :: out(*)
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_cov_inertial_to_rtn
    function c_encounter_plane(s1,s2,c1,c2,out,det) bind(c, name='rm_conjunction_encounter_plane') result(st)
      import :: c_double, c_int32_t, detail_t
      real(c_double), intent(in) :: s1(*)
      real(c_double), intent(in) :: s2(*)
      real(c_double), intent(in) :: c1(*)
      real(c_double), intent(in) :: c2(*)
      real(c_double), intent(out) :: out(*)
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_encounter_plane
    function c_principal_2d(sxx,sxy,syy,out,det) bind(c, name='rm_conjunction_principal_2d') result(st)
      import :: c_double, c_int32_t, detail_t
      real(c_double), value :: sxx
      real(c_double), value :: sxy
      real(c_double), value :: syy
      real(c_double), intent(out) :: out(*)
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_principal_2d
    function c_mahalanobis_2d(e,out,det) bind(c, name='rm_conjunction_mahalanobis_2d') result(st)
      import :: c_double, c_int32_t, detail_t
      real(c_double), intent(in) :: e(*)
      real(c_double), intent(out) :: out
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_mahalanobis_2d
    function c_pc_small_radius(e,r,out,det) bind(c, name='rm_conjunction_pc_small_radius') result(st)
      import :: c_double, c_int32_t, detail_t
      real(c_double), intent(in) :: e(*)
      real(c_double), value :: r
      real(c_double), intent(out) :: out
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_pc_small_radius
    function c_normal_interval(lo,hi,out,det) bind(c, name='rm_conjunction_normal_interval') result(st)
      import :: c_double, c_int32_t, detail_t
      real(c_double), value :: lo
      real(c_double), value :: hi
      real(c_double), intent(out) :: out
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_normal_interval
    function c_normal_centred(centre,half,out,det) bind(c, name='rm_conjunction_normal_centred') result(st)
      import :: c_double, c_int32_t, detail_t
      real(c_double), value :: centre
      real(c_double), value :: half
      real(c_double), intent(out) :: out
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_normal_centred
    function c_pc_foster(e,r,out,det) bind(c, name='rm_conjunction_pc_foster') result(st)
      import :: c_double, c_int32_t, detail_t
      real(c_double), intent(in) :: e(*)
      real(c_double), value :: r
      real(c_double), intent(out) :: out
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_pc_foster
    function c_pc_chan(e,r,out,det) bind(c, name='rm_conjunction_pc_chan') result(st)
      import :: c_double, c_int32_t, detail_t
      real(c_double), intent(in) :: e(*)
      real(c_double), value :: r
      real(c_double), intent(out) :: out
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_pc_chan
    function c_pc_equal_area_square(e,r,out,det) bind(c, name='rm_conjunction_pc_equal_area_square') result(st)
      import :: c_double, c_int32_t, detail_t
      real(c_double), intent(in) :: e(*)
      real(c_double), value :: r
      real(c_double), intent(out) :: out
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_pc_equal_area_square
    function c_pc_max_small_radius(e,r,out,det) bind(c, name='rm_conjunction_pc_max_small_radius') result(st)
      import :: c_double, c_int32_t, detail_t
      real(c_double), intent(in) :: e(*)
      real(c_double), value :: r
      real(c_double), intent(out) :: out(*)
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_pc_max_small_radius
    function c_apsis_gap(a1,e1,a2,e2,out,det) bind(c, name='rm_conjunction_apsis_gap') result(st)
      import :: c_double, c_int32_t, detail_t
      real(c_double), value :: a1
      real(c_double), value :: e1
      real(c_double), value :: a2
      real(c_double), value :: e2
      real(c_double), intent(out) :: out
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_apsis_gap
    function c_encounter_duration(miss,speed,d,out,det) bind(c, name='rm_conjunction_encounter_duration') result(st)
      import :: c_double, c_int32_t, detail_t
      real(c_double), value :: miss
      real(c_double), value :: speed
      real(c_double), value :: d
      real(c_double), intent(out) :: out
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_encounter_duration
    function c_pc_orientation_bounds(e,r,out,det) bind(c, name='rm_conjunction_pc_orientation_bounds') result(st)
      import :: c_double, c_int32_t, detail_t
      real(c_double), intent(in) :: e(*)
      real(c_double), value :: r
      real(c_double), intent(out) :: out(*)
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_pc_orientation_bounds
    function c_pc_max_major_axis(e,r,out,det) bind(c, name='rm_conjunction_pc_max_major_axis') result(st)
      import :: c_double, c_int32_t, detail_t
      real(c_double), intent(in) :: e(*)
      real(c_double), value :: r
      real(c_double), intent(out) :: out(*)
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_pc_max_major_axis
    function c_pc_max_orientation_scale(e,r,out,det) bind(c, name='rm_conjunction_pc_max_orientation_scale') result(st)
      import :: c_double, c_int32_t, detail_t
      real(c_double), intent(in) :: e(*)
      real(c_double), value :: r
      real(c_double), intent(out) :: out(*)
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_pc_max_orientation_scale
    function c_pc_small_radius_scaled(e,r,k,out,det) bind(c, name='rm_conjunction_pc_small_radius_scaled') result(st)
      import :: c_double, c_int32_t, detail_t
      real(c_double), intent(in) :: e(*)
      real(c_double), value :: r
      real(c_double), value :: k
      real(c_double), intent(out) :: out
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_pc_small_radius_scaled
    function c_pc_dilution_scales(e,r,threshold,out,det) bind(c, name='rm_conjunction_pc_dilution_scales') result(st)
      import :: c_double, c_int32_t, detail_t
      real(c_double), intent(in) :: e(*)
      real(c_double), value :: r
      real(c_double), value :: threshold
      real(c_double), intent(out) :: out(*)
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_pc_dilution_scales
    function c_normal_upper_tail(x,out,det) bind(c, name='rm_conjunction_normal_upper_tail') result(st)
      import :: c_double, c_int32_t, detail_t
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_normal_upper_tail
    function c_normal_upper_quantile(q,out,det) bind(c, name='rm_conjunction_normal_upper_quantile') result(st)
      import :: c_double, c_int32_t, detail_t
      real(c_double), value :: q
      real(c_double), intent(out) :: out
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_normal_upper_quantile
    function c_normal_quantile(p,out,det) bind(c, name='rm_conjunction_normal_quantile') result(st)
      import :: c_double, c_int32_t, detail_t
      real(c_double), value :: p
      real(c_double), intent(out) :: out
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_normal_quantile
    function c_ellipsoid_entry_exit(dr,dv,axes,out,det) bind(c, name='rm_conjunction_ellipsoid_entry_exit') result(st)
      import :: c_double, c_int32_t, detail_t
      real(c_double), intent(in) :: dr(*)
      real(c_double), intent(in) :: dv(*)
      real(c_double), intent(in) :: axes(*)
      real(c_double), intent(out) :: out(*)
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_ellipsoid_entry_exit
    function c_ellipsoid_duration(dr,dv,axes,out,det) bind(c, name='rm_conjunction_ellipsoid_duration') result(st)
      import :: c_double, c_int32_t, detail_t
      real(c_double), intent(in) :: dr(*)
      real(c_double), intent(in) :: dv(*)
      real(c_double), intent(in) :: axes(*)
      real(c_double), intent(out) :: out
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_ellipsoid_duration
    function c_encounter_plane_rtn(s1,s2,c1,c2,out,det) bind(c, name='rm_conjunction_encounter_plane_rtn') result(st)
      import :: c_double, c_int32_t, detail_t
      real(c_double), intent(in) :: s1(*)
      real(c_double), intent(in) :: s2(*)
      real(c_double), intent(in) :: c1(*)
      real(c_double), intent(in) :: c2(*)
      real(c_double), intent(out) :: out(*)
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_encounter_plane_rtn
    function c_relative_state_rtn(s1,s2,out,det) bind(c, name='rm_conjunction_relative_state_rtn') result(st)
      import :: c_double, c_int32_t, detail_t
      real(c_double), intent(in) :: s1(*)
      real(c_double), intent(in) :: s2(*)
      real(c_double), intent(out) :: out(*)
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_relative_state_rtn
    function c_miss_vector_rtn(s1,s2,out,det) bind(c, name='rm_conjunction_miss_vector_rtn') result(st)
      import :: c_double, c_int32_t, detail_t
      real(c_double), intent(in) :: s1(*)
      real(c_double), intent(in) :: s2(*)
      real(c_double), intent(out) :: out(*)
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_miss_vector_rtn
  end interface

  public :: version, error_kind_name
  public :: closest_approach
  public :: encounter_frame
  public :: rtn_frame
  public :: cov_rtn_to_inertial
  public :: cov_inertial_to_rtn
  public :: encounter_plane
  public :: principal_2d
  public :: mahalanobis_2d
  public :: pc_small_radius
  public :: normal_interval
  public :: normal_centred
  public :: pc_monte_carlo
  public :: pc_foster
  public :: pc_chan
  public :: pc_equal_area_square
  public :: pc_max_small_radius
  public :: apsis_gap
  public :: encounter_duration
  public :: pc_orientation_bounds
  public :: pc_max_major_axis
  public :: pc_max_orientation_scale
  public :: pc_small_radius_scaled
  public :: pc_dilution_scales
  public :: normal_upper_tail
  public :: normal_upper_quantile
  public :: normal_quantile
  public :: ellipsoid_entry_exit
  public :: ellipsoid_duration
  public :: encounter_plane_rtn
  public :: relative_state_rtn
  public :: miss_vector_rtn

contains

  !> Relative state uses L and L/t; covariance is 36 row-major entries with
  !! blocks L^2, L^2/t, L^2/t^2. Radius uses L, normals are dimensionless,
  !! six per sample, and alpha is in (0,1). Independent normal draws are
  !! required for coverage. InvalidInput names the first invalid argument;
  !! NoValue reports unrepresentable arithmetic. No RNG or jitter is used.
  subroutine pc_monte_carlo(relative, covariance, r, normals, alpha, out, err)
    real(dp), intent(in) :: relative(6), covariance(36), r, normals(:), alpha
    type(rm_monte_carlo), intent(out) :: out
    type(rm_error), intent(out) :: err
    type(detail_t) :: det
    integer(c_int32_t) :: st
    real(dp) :: dummy(1)
    call clear(det)
    dummy = 0.0_dp
    out = rm_monte_carlo(0_c_int64_t, 0_c_int64_t, 0.0_dp, 0.0_dp, 0.0_dp)
    if (size(normals, kind=c_int64_t) == 0_c_int64_t) then
      st = c_pc_monte_carlo(relative, covariance, r, dummy, 0_c_int64_t, alpha, out, det)
    else
      st = c_pc_monte_carlo(relative, covariance, r, normals, size(normals, kind=c_int64_t), alpha, out, det)
    end if
    call finish(st, det, err)
  end subroutine pc_monte_carlo

  function from_c(p) result(s)
    type(c_ptr), intent(in) :: p
    character(len=:), allocatable :: s
    character(kind=c_char), pointer :: a(:)
    integer :: n
    if (.not. c_associated(p)) then
      s = ''
      return
    end if
    call c_f_pointer(p, a, [256])
    n = 0
    do while (n < 256)
      if (a(n + 1) == c_null_char) exit
      n = n + 1
    end do
    allocate (character(len=n) :: s)
    s = transfer(a(1:n), s)
  end function from_c

  function chars(a) result(s)
    character(kind=c_char), intent(in) :: a(:)
    character(len=size(a)) :: s
    integer :: i
    logical :: done
    s = ''
    done = .false.
    do i = 1, size(a)
      if (a(i) == c_null_char) done = .true.
      if (.not. done) s(i:i) = a(i)
    end do
  end function chars

  !> The version of the C library.
  function version() result(s)
    character(len=:), allocatable :: s
    s = from_c(c_version())
  end function version

  !> The name of the kind of error of a status.
  function error_kind_name(status) result(s)
    integer, intent(in) :: status
    character(len=:), allocatable :: s
    s = from_c(c_kind_name(int(status, c_int32_t)))
  end function error_kind_name

  subroutine finish(st, det, err)
    integer(c_int32_t), intent(in) :: st
    type(detail_t), intent(in) :: det
    type(rm_error), intent(out) :: err
    err%status = int(st)
    if (st == 0) return
    err%kind = int(c_kind(st))
    err%kind_name = error_kind_name(int(st))
    err%field = chars(det%field)
    err%reason = chars(det%reason)
  end subroutine finish

  subroutine clear(det)
    type(detail_t), intent(out) :: det
    det%code = 0
    det%set = 0
    det%expected = 0
    det%found = 0
    det%index = 0
    det%expected_value = 0
    det%found_value = 0
    det%field = c_null_char
    det%reason = c_null_char
  end subroutine clear

  subroutine closest_approach(s1, s2, out, err)
    real(dp), intent(in) :: s1(6)
    real(dp), intent(in) :: s2(6)
    real(dp), intent(out) :: out(3)
    type(rm_error), intent(out) :: err
    type(detail_t) :: det
    integer(c_int32_t) :: st
    call clear(det)
    out = 0.0_dp
    st = c_closest_approach(s1, s2, out, det)
    call finish(st, det, err)
    if (st /= 0) out = 0.0_dp
  end subroutine closest_approach

  subroutine encounter_frame(s1, s2, out, err)
    real(dp), intent(in) :: s1(6)
    real(dp), intent(in) :: s2(6)
    real(dp), intent(out) :: out(9)
    type(rm_error), intent(out) :: err
    type(detail_t) :: det
    integer(c_int32_t) :: st
    call clear(det)
    out = 0.0_dp
    st = c_encounter_frame(s1, s2, out, det)
    call finish(st, det, err)
    if (st /= 0) out = 0.0_dp
  end subroutine encounter_frame

  subroutine rtn_frame(s, out, err)
    real(dp), intent(in) :: s(6)
    real(dp), intent(out) :: out(9)
    type(rm_error), intent(out) :: err
    type(detail_t) :: det
    integer(c_int32_t) :: st
    call clear(det)
    out = 0.0_dp
    st = c_rtn_frame(s, out, det)
    call finish(st, det, err)
    if (st /= 0) out = 0.0_dp
  end subroutine rtn_frame

  subroutine cov_rtn_to_inertial(s, c, out, err)
    real(dp), intent(in) :: s(6)
    real(dp), intent(in) :: c(6)
    real(dp), intent(out) :: out(6)
    type(rm_error), intent(out) :: err
    type(detail_t) :: det
    integer(c_int32_t) :: st
    call clear(det)
    out = 0.0_dp
    st = c_cov_rtn_to_inertial(s, c, out, det)
    call finish(st, det, err)
    if (st /= 0) out = 0.0_dp
  end subroutine cov_rtn_to_inertial

  subroutine cov_inertial_to_rtn(s, c, out, err)
    real(dp), intent(in) :: s(6)
    real(dp), intent(in) :: c(6)
    real(dp), intent(out) :: out(6)
    type(rm_error), intent(out) :: err
    type(detail_t) :: det
    integer(c_int32_t) :: st
    call clear(det)
    out = 0.0_dp
    st = c_cov_inertial_to_rtn(s, c, out, det)
    call finish(st, det, err)
    if (st /= 0) out = 0.0_dp
  end subroutine cov_inertial_to_rtn

  subroutine encounter_plane(s1, s2, c1, c2, out, err)
    real(dp), intent(in) :: s1(6)
    real(dp), intent(in) :: s2(6)
    real(dp), intent(in) :: c1(6)
    real(dp), intent(in) :: c2(6)
    real(dp), intent(out) :: out(5)
    type(rm_error), intent(out) :: err
    type(detail_t) :: det
    integer(c_int32_t) :: st
    call clear(det)
    out = 0.0_dp
    st = c_encounter_plane(s1, s2, c1, c2, out, det)
    call finish(st, det, err)
    if (st /= 0) out = 0.0_dp
  end subroutine encounter_plane

  subroutine principal_2d(sxx, sxy, syy, out, err)
    real(dp), intent(in) :: sxx
    real(dp), intent(in) :: sxy
    real(dp), intent(in) :: syy
    real(dp), intent(out) :: out(3)
    type(rm_error), intent(out) :: err
    type(detail_t) :: det
    integer(c_int32_t) :: st
    call clear(det)
    out = 0.0_dp
    st = c_principal_2d(sxx, sxy, syy, out, det)
    call finish(st, det, err)
    if (st /= 0) out = 0.0_dp
  end subroutine principal_2d

  subroutine mahalanobis_2d(e, out, err)
    real(dp), intent(in) :: e(5)
    real(dp), intent(out) :: out
    type(rm_error), intent(out) :: err
    type(detail_t) :: det
    integer(c_int32_t) :: st
    call clear(det)
    out = 0.0_dp
    st = c_mahalanobis_2d(e, out, det)
    call finish(st, det, err)
    if (st /= 0) out = 0.0_dp
  end subroutine mahalanobis_2d

  subroutine pc_small_radius(e, r, out, err)
    real(dp), intent(in) :: e(5)
    real(dp), intent(in) :: r
    real(dp), intent(out) :: out
    type(rm_error), intent(out) :: err
    type(detail_t) :: det
    integer(c_int32_t) :: st
    call clear(det)
    out = 0.0_dp
    st = c_pc_small_radius(e, r, out, det)
    call finish(st, det, err)
    if (st /= 0) out = 0.0_dp
  end subroutine pc_small_radius

  subroutine normal_interval(lo, hi, out, err)
    real(dp), intent(in) :: lo
    real(dp), intent(in) :: hi
    real(dp), intent(out) :: out
    type(rm_error), intent(out) :: err
    type(detail_t) :: det
    integer(c_int32_t) :: st
    call clear(det)
    out = 0.0_dp
    st = c_normal_interval(lo, hi, out, det)
    call finish(st, det, err)
    if (st /= 0) out = 0.0_dp
  end subroutine normal_interval

  subroutine normal_centred(centre, half, out, err)
    real(dp), intent(in) :: centre
    real(dp), intent(in) :: half
    real(dp), intent(out) :: out
    type(rm_error), intent(out) :: err
    type(detail_t) :: det
    integer(c_int32_t) :: st
    call clear(det)
    out = 0.0_dp
    st = c_normal_centred(centre, half, out, det)
    call finish(st, det, err)
    if (st /= 0) out = 0.0_dp
  end subroutine normal_centred

  subroutine pc_foster(e, r, out, err)
    real(dp), intent(in) :: e(5)
    real(dp), intent(in) :: r
    real(dp), intent(out) :: out
    type(rm_error), intent(out) :: err
    type(detail_t) :: det
    integer(c_int32_t) :: st
    call clear(det)
    out = 0.0_dp
    st = c_pc_foster(e, r, out, det)
    call finish(st, det, err)
    if (st /= 0) out = 0.0_dp
  end subroutine pc_foster

  subroutine pc_chan(e, r, out, err)
    real(dp), intent(in) :: e(5)
    real(dp), intent(in) :: r
    real(dp), intent(out) :: out
    type(rm_error), intent(out) :: err
    type(detail_t) :: det
    integer(c_int32_t) :: st
    call clear(det)
    out = 0.0_dp
    st = c_pc_chan(e, r, out, det)
    call finish(st, det, err)
    if (st /= 0) out = 0.0_dp
  end subroutine pc_chan

  subroutine pc_equal_area_square(e, r, out, err)
    real(dp), intent(in) :: e(5)
    real(dp), intent(in) :: r
    real(dp), intent(out) :: out
    type(rm_error), intent(out) :: err
    type(detail_t) :: det
    integer(c_int32_t) :: st
    call clear(det)
    out = 0.0_dp
    st = c_pc_equal_area_square(e, r, out, det)
    call finish(st, det, err)
    if (st /= 0) out = 0.0_dp
  end subroutine pc_equal_area_square

  subroutine pc_max_small_radius(e, r, out, err)
    real(dp), intent(in) :: e(5)
    real(dp), intent(in) :: r
    real(dp), intent(out) :: out(2)
    type(rm_error), intent(out) :: err
    type(detail_t) :: det
    integer(c_int32_t) :: st
    call clear(det)
    out = 0.0_dp
    st = c_pc_max_small_radius(e, r, out, det)
    call finish(st, det, err)
    if (st /= 0) out = 0.0_dp
  end subroutine pc_max_small_radius

  subroutine apsis_gap(a1, e1, a2, e2, out, err)
    real(dp), intent(in) :: a1
    real(dp), intent(in) :: e1
    real(dp), intent(in) :: a2
    real(dp), intent(in) :: e2
    real(dp), intent(out) :: out
    type(rm_error), intent(out) :: err
    type(detail_t) :: det
    integer(c_int32_t) :: st
    call clear(det)
    out = 0.0_dp
    st = c_apsis_gap(a1, e1, a2, e2, out, det)
    call finish(st, det, err)
    if (st /= 0) out = 0.0_dp
  end subroutine apsis_gap

  subroutine encounter_duration(miss, speed, d, out, err)
    real(dp), intent(in) :: miss
    real(dp), intent(in) :: speed
    real(dp), intent(in) :: d
    real(dp), intent(out) :: out
    type(rm_error), intent(out) :: err
    type(detail_t) :: det
    integer(c_int32_t) :: st
    call clear(det)
    out = 0.0_dp
    st = c_encounter_duration(miss, speed, d, out, det)
    call finish(st, det, err)
    if (st /= 0) out = 0.0_dp
  end subroutine encounter_duration

  subroutine pc_orientation_bounds(e, r, out, err)
    real(dp), intent(in) :: e(5)
    real(dp), intent(in) :: r
    real(dp), intent(out) :: out(2)
    type(rm_error), intent(out) :: err
    type(detail_t) :: det
    integer(c_int32_t) :: st
    call clear(det)
    out = 0.0_dp
    st = c_pc_orientation_bounds(e, r, out, det)
    call finish(st, det, err)
    if (st /= 0) out = 0.0_dp
  end subroutine pc_orientation_bounds

  subroutine pc_max_major_axis(e, r, out, err)
    real(dp), intent(in) :: e(5)
    real(dp), intent(in) :: r
    real(dp), intent(out) :: out(2)
    type(rm_error), intent(out) :: err
    type(detail_t) :: det
    integer(c_int32_t) :: st
    call clear(det)
    out = 0.0_dp
    st = c_pc_max_major_axis(e, r, out, det)
    call finish(st, det, err)
    if (st /= 0) out = 0.0_dp
  end subroutine pc_max_major_axis

  subroutine pc_max_orientation_scale(e, r, out, err)
    real(dp), intent(in) :: e(5)
    real(dp), intent(in) :: r
    real(dp), intent(out) :: out(2)
    type(rm_error), intent(out) :: err
    type(detail_t) :: det
    integer(c_int32_t) :: st
    call clear(det)
    out = 0.0_dp
    st = c_pc_max_orientation_scale(e, r, out, det)
    call finish(st, det, err)
    if (st /= 0) out = 0.0_dp
  end subroutine pc_max_orientation_scale

  subroutine pc_small_radius_scaled(e, r, k, out, err)
    real(dp), intent(in) :: e(5)
    real(dp), intent(in) :: r
    real(dp), intent(in) :: k
    real(dp), intent(out) :: out
    type(rm_error), intent(out) :: err
    type(detail_t) :: det
    integer(c_int32_t) :: st
    call clear(det)
    out = 0.0_dp
    st = c_pc_small_radius_scaled(e, r, k, out, det)
    call finish(st, det, err)
    if (st /= 0) out = 0.0_dp
  end subroutine pc_small_radius_scaled

  subroutine pc_dilution_scales(e, r, threshold, out, err)
    real(dp), intent(in) :: e(5)
    real(dp), intent(in) :: r
    real(dp), intent(in) :: threshold
    real(dp), intent(out) :: out(2)
    type(rm_error), intent(out) :: err
    type(detail_t) :: det
    integer(c_int32_t) :: st
    call clear(det)
    out = 0.0_dp
    st = c_pc_dilution_scales(e, r, threshold, out, det)
    call finish(st, det, err)
    if (st /= 0) out = 0.0_dp
  end subroutine pc_dilution_scales

  subroutine normal_upper_tail(x, out, err)
    real(dp), intent(in) :: x
    real(dp), intent(out) :: out
    type(rm_error), intent(out) :: err
    type(detail_t) :: det
    integer(c_int32_t) :: st
    call clear(det)
    out = 0.0_dp
    st = c_normal_upper_tail(x, out, det)
    call finish(st, det, err)
    if (st /= 0) out = 0.0_dp
  end subroutine normal_upper_tail

  subroutine normal_upper_quantile(q, out, err)
    real(dp), intent(in) :: q
    real(dp), intent(out) :: out
    type(rm_error), intent(out) :: err
    type(detail_t) :: det
    integer(c_int32_t) :: st
    call clear(det)
    out = 0.0_dp
    st = c_normal_upper_quantile(q, out, det)
    call finish(st, det, err)
    if (st /= 0) out = 0.0_dp
  end subroutine normal_upper_quantile

  subroutine normal_quantile(p, out, err)
    real(dp), intent(in) :: p
    real(dp), intent(out) :: out
    type(rm_error), intent(out) :: err
    type(detail_t) :: det
    integer(c_int32_t) :: st
    call clear(det)
    out = 0.0_dp
    st = c_normal_quantile(p, out, det)
    call finish(st, det, err)
    if (st /= 0) out = 0.0_dp
  end subroutine normal_quantile

  subroutine ellipsoid_entry_exit(dr, dv, axes, out, err)
    real(dp), intent(in) :: dr(3)
    real(dp), intent(in) :: dv(3)
    real(dp), intent(in) :: axes(3)
    real(dp), intent(out) :: out(2)
    type(rm_error), intent(out) :: err
    type(detail_t) :: det
    integer(c_int32_t) :: st
    call clear(det)
    out = 0.0_dp
    st = c_ellipsoid_entry_exit(dr, dv, axes, out, det)
    call finish(st, det, err)
    if (st /= 0) out = 0.0_dp
  end subroutine ellipsoid_entry_exit

  subroutine ellipsoid_duration(dr, dv, axes, out, err)
    real(dp), intent(in) :: dr(3)
    real(dp), intent(in) :: dv(3)
    real(dp), intent(in) :: axes(3)
    real(dp), intent(out) :: out
    type(rm_error), intent(out) :: err
    type(detail_t) :: det
    integer(c_int32_t) :: st
    call clear(det)
    out = 0.0_dp
    st = c_ellipsoid_duration(dr, dv, axes, out, det)
    call finish(st, det, err)
    if (st /= 0) out = 0.0_dp
  end subroutine ellipsoid_duration

  subroutine encounter_plane_rtn(s1, s2, c1, c2, out, err)
    real(dp), intent(in) :: s1(6)
    real(dp), intent(in) :: s2(6)
    real(dp), intent(in) :: c1(6)
    real(dp), intent(in) :: c2(6)
    real(dp), intent(out) :: out(5)
    type(rm_error), intent(out) :: err
    type(detail_t) :: det
    integer(c_int32_t) :: st
    call clear(det)
    out = 0.0_dp
    st = c_encounter_plane_rtn(s1, s2, c1, c2, out, det)
    call finish(st, det, err)
    if (st /= 0) out = 0.0_dp
  end subroutine encounter_plane_rtn

  subroutine relative_state_rtn(s1, s2, out, err)
    real(dp), intent(in) :: s1(6)
    real(dp), intent(in) :: s2(6)
    real(dp), intent(out) :: out(6)
    type(rm_error), intent(out) :: err
    type(detail_t) :: det
    integer(c_int32_t) :: st
    call clear(det)
    out = 0.0_dp
    st = c_relative_state_rtn(s1, s2, out, det)
    call finish(st, det, err)
    if (st /= 0) out = 0.0_dp
  end subroutine relative_state_rtn

  subroutine miss_vector_rtn(s1, s2, out, err)
    real(dp), intent(in) :: s1(6)
    real(dp), intent(in) :: s2(6)
    real(dp), intent(out) :: out(3)
    type(rm_error), intent(out) :: err
    type(detail_t) :: det
    integer(c_int32_t) :: st
    call clear(det)
    out = 0.0_dp
    st = c_miss_vector_rtn(s1, s2, out, det)
    call finish(st, det, err)
    if (st /= 0) out = 0.0_dp
  end subroutine miss_vector_rtn

end module ricemath_conjunction
