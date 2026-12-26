! Fortran binding of the ricemath conjunction C library (iso_c_binding).
! Every routine checks its inputs in the C library. On a rejected input the routine sets err%status
! to a value other than zero, sets the result to zero and returns; the program goes on.
! Units: lengths use one unit L and times one unit t (you choose them); speeds L/t; covariances L**2;
! angles are in radians; probabilities have no unit.
! A state is (rx, ry, rz, vx, vy, vz). A covariance is (xx, xy, xz, yy, yz, zz).
! An encounter is (xm, zm, sxx, sxz, szz). A vector is (x, y, z).
module ricemath_conjunction
  use, intrinsic :: iso_c_binding, only: c_double, c_int32_t, c_int64_t, c_char, c_ptr, c_f_pointer, &
                                          c_null_char, c_associated, c_null_ptr, c_loc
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

  !> A number with its standard deviation, in the same unit. A zero std_dev means exact; `measured(x)` is exact.
  type, public :: measured
    real(dp) :: value = 0.0_dp
    real(dp) :: std_dev = 0.0_dp
  end type measured

  !> The result of a measured call: the nominal value, its standard deviation, the derivatives with respect
  !! to every input (in the order of the arguments), and a note. `available` is false for an output with no
  !! single linear uncertainty (value and std_dev are then NaN); read `note_text(res)` for the reason.
  type, public :: measured_result
    real(dp) :: value = 0.0_dp
    real(dp) :: std_dev = 0.0_dp
    real(dp) :: gradient(24) = 0.0_dp
    integer :: n_inputs = 0
    integer :: note = 0                  !! 0 clean; low byte 1 near_limit, 2 unavailable; 256 * input position above
    logical :: available = .true.
    character(len=16) :: input = ''     !! the name of the input that the note is about
  end type measured_result

  abstract interface
    function c_prop(value, std_dev, correlation, out_value, out_std_dev, gradient, note, det) bind(c) result(st)
      import :: c_double, c_int32_t, c_ptr, detail_t
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), gradient(*)
      integer(c_int32_t), intent(out) :: note(*)
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_prop
  end interface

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
    function c_mahalanobis_3d(r1,r2,c1,c2,out,det) bind(c, name='rm_conjunction_mahalanobis_3d') result(st)
      import :: c_double, c_int32_t, detail_t
      real(c_double), intent(in) :: r1(*)
      real(c_double), intent(in) :: r2(*)
      real(c_double), intent(in) :: c1(*)
      real(c_double), intent(in) :: c2(*)
      real(c_double), intent(out) :: out
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_mahalanobis_3d
    function c_mahalanobis_3d_combined(r,c,out,det) bind(c, name='rm_conjunction_mahalanobis_3d_combined') result(st)
      import :: c_double, c_int32_t, detail_t
      real(c_double), intent(in) :: r(*)
      real(c_double), intent(in) :: c(*)
      real(c_double), intent(out) :: out
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_mahalanobis_3d_combined
    function c_mahalanobis_3d_tail(d,out,det) bind(c, name='rm_conjunction_mahalanobis_3d_tail') result(st)
      import :: c_double, c_int32_t, detail_t
      real(c_double), value :: d
      real(c_double), intent(out) :: out
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_mahalanobis_3d_tail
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
    function c_pc_foster_propagate(value, std_dev, correlation, out_value, out_std_dev, gradient, note, det) &
      bind(c, name='rm_conjunction_pc_foster_propagate') result(st)
      import :: c_double, c_int32_t, c_ptr, detail_t
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), gradient(*)
      integer(c_int32_t), intent(out) :: note(*)
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_pc_foster_propagate
    function c_pc_chan_propagate(value, std_dev, correlation, out_value, out_std_dev, gradient, note, det) &
      bind(c, name='rm_conjunction_pc_chan_propagate') result(st)
      import :: c_double, c_int32_t, c_ptr, detail_t
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), gradient(*)
      integer(c_int32_t), intent(out) :: note(*)
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_pc_chan_propagate
    function c_pc_small_radius_propagate(value, std_dev, correlation, out_value, out_std_dev, gradient, note, det) &
      bind(c, name='rm_conjunction_pc_small_radius_propagate') result(st)
      import :: c_double, c_int32_t, c_ptr, detail_t
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), gradient(*)
      integer(c_int32_t), intent(out) :: note(*)
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_pc_small_radius_propagate
    function c_pc_equal_area_square_propagate(value, std_dev, correlation, out_value, out_std_dev, gradient, note, det) &
      bind(c, name='rm_conjunction_pc_equal_area_square_propagate') result(st)
      import :: c_double, c_int32_t, c_ptr, detail_t
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), gradient(*)
      integer(c_int32_t), intent(out) :: note(*)
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_pc_equal_area_square_propagate
    function c_pc_max_small_radius_propagate(value, std_dev, correlation, out_value, out_std_dev, gradient, note, det) &
      bind(c, name='rm_conjunction_pc_max_small_radius_propagate') result(st)
      import :: c_double, c_int32_t, c_ptr, detail_t
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), gradient(*)
      integer(c_int32_t), intent(out) :: note(*)
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_pc_max_small_radius_propagate
    function c_pc_max_major_axis_propagate(value, std_dev, correlation, out_value, out_std_dev, gradient, note, det) &
      bind(c, name='rm_conjunction_pc_max_major_axis_propagate') result(st)
      import :: c_double, c_int32_t, c_ptr, detail_t
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), gradient(*)
      integer(c_int32_t), intent(out) :: note(*)
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_pc_max_major_axis_propagate
    function c_pc_max_orientation_scale_propagate(value, std_dev, correlation, out_value, out_std_dev, gradient, note, det) &
      bind(c, name='rm_conjunction_pc_max_orientation_scale_propagate') result(st)
      import :: c_double, c_int32_t, c_ptr, detail_t
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), gradient(*)
      integer(c_int32_t), intent(out) :: note(*)
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_pc_max_orientation_scale_propagate
    function c_pc_orientation_bounds_propagate(value, std_dev, correlation, out_value, out_std_dev, gradient, note, det) &
      bind(c, name='rm_conjunction_pc_orientation_bounds_propagate') result(st)
      import :: c_double, c_int32_t, c_ptr, detail_t
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), gradient(*)
      integer(c_int32_t), intent(out) :: note(*)
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_pc_orientation_bounds_propagate
    function c_pc_small_radius_scaled_propagate(value, std_dev, correlation, out_value, out_std_dev, gradient, note, det) &
      bind(c, name='rm_conjunction_pc_small_radius_scaled_propagate') result(st)
      import :: c_double, c_int32_t, c_ptr, detail_t
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), gradient(*)
      integer(c_int32_t), intent(out) :: note(*)
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_pc_small_radius_scaled_propagate
    function c_pc_dilution_scales_propagate(value, std_dev, correlation, out_value, out_std_dev, gradient, note, det) &
      bind(c, name='rm_conjunction_pc_dilution_scales_propagate') result(st)
      import :: c_double, c_int32_t, c_ptr, detail_t
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), gradient(*)
      integer(c_int32_t), intent(out) :: note(*)
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_pc_dilution_scales_propagate
    function c_principal_2d_propagate(value, std_dev, correlation, out_value, out_std_dev, gradient, note, det) &
      bind(c, name='rm_conjunction_principal_2d_propagate') result(st)
      import :: c_double, c_int32_t, c_ptr, detail_t
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), gradient(*)
      integer(c_int32_t), intent(out) :: note(*)
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_principal_2d_propagate
    function c_normal_interval_propagate(value, std_dev, correlation, out_value, out_std_dev, gradient, note, det) &
      bind(c, name='rm_conjunction_normal_interval_propagate') result(st)
      import :: c_double, c_int32_t, c_ptr, detail_t
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), gradient(*)
      integer(c_int32_t), intent(out) :: note(*)
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_normal_interval_propagate
    function c_normal_centred_propagate(value, std_dev, correlation, out_value, out_std_dev, gradient, note, det) &
      bind(c, name='rm_conjunction_normal_centred_propagate') result(st)
      import :: c_double, c_int32_t, c_ptr, detail_t
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), gradient(*)
      integer(c_int32_t), intent(out) :: note(*)
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_normal_centred_propagate
    function c_normal_upper_tail_propagate(value, std_dev, correlation, out_value, out_std_dev, gradient, note, det) &
      bind(c, name='rm_conjunction_normal_upper_tail_propagate') result(st)
      import :: c_double, c_int32_t, c_ptr, detail_t
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), gradient(*)
      integer(c_int32_t), intent(out) :: note(*)
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_normal_upper_tail_propagate
    function c_normal_upper_quantile_propagate(value, std_dev, correlation, out_value, out_std_dev, gradient, note, det) &
      bind(c, name='rm_conjunction_normal_upper_quantile_propagate') result(st)
      import :: c_double, c_int32_t, c_ptr, detail_t
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), gradient(*)
      integer(c_int32_t), intent(out) :: note(*)
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_normal_upper_quantile_propagate
    function c_normal_quantile_propagate(value, std_dev, correlation, out_value, out_std_dev, gradient, note, det) &
      bind(c, name='rm_conjunction_normal_quantile_propagate') result(st)
      import :: c_double, c_int32_t, c_ptr, detail_t
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), gradient(*)
      integer(c_int32_t), intent(out) :: note(*)
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_normal_quantile_propagate
    function c_apsis_gap_propagate(value, std_dev, correlation, out_value, out_std_dev, gradient, note, det) &
      bind(c, name='rm_conjunction_apsis_gap_propagate') result(st)
      import :: c_double, c_int32_t, c_ptr, detail_t
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), gradient(*)
      integer(c_int32_t), intent(out) :: note(*)
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_apsis_gap_propagate
    function c_encounter_duration_propagate(value, std_dev, correlation, out_value, out_std_dev, gradient, note, det) &
      bind(c, name='rm_conjunction_encounter_duration_propagate') result(st)
      import :: c_double, c_int32_t, c_ptr, detail_t
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), gradient(*)
      integer(c_int32_t), intent(out) :: note(*)
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_encounter_duration_propagate
    function c_closest_approach_propagate(value, std_dev, correlation, out_value, out_std_dev, gradient, note, det) &
      bind(c, name='rm_conjunction_closest_approach_propagate') result(st)
      import :: c_double, c_int32_t, c_ptr, detail_t
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), gradient(*)
      integer(c_int32_t), intent(out) :: note(*)
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_closest_approach_propagate
    function c_encounter_frame_propagate(value, std_dev, correlation, out_value, out_std_dev, gradient, note, det) &
      bind(c, name='rm_conjunction_encounter_frame_propagate') result(st)
      import :: c_double, c_int32_t, c_ptr, detail_t
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), gradient(*)
      integer(c_int32_t), intent(out) :: note(*)
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_encounter_frame_propagate
    function c_rtn_frame_propagate(value, std_dev, correlation, out_value, out_std_dev, gradient, note, det) &
      bind(c, name='rm_conjunction_rtn_frame_propagate') result(st)
      import :: c_double, c_int32_t, c_ptr, detail_t
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), gradient(*)
      integer(c_int32_t), intent(out) :: note(*)
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_rtn_frame_propagate
    function c_cov_rtn_to_inertial_propagate(value, std_dev, correlation, out_value, out_std_dev, gradient, note, det) &
      bind(c, name='rm_conjunction_cov_rtn_to_inertial_propagate') result(st)
      import :: c_double, c_int32_t, c_ptr, detail_t
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), gradient(*)
      integer(c_int32_t), intent(out) :: note(*)
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_cov_rtn_to_inertial_propagate
    function c_cov_inertial_to_rtn_propagate(value, std_dev, correlation, out_value, out_std_dev, gradient, note, det) &
      bind(c, name='rm_conjunction_cov_inertial_to_rtn_propagate') result(st)
      import :: c_double, c_int32_t, c_ptr, detail_t
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), gradient(*)
      integer(c_int32_t), intent(out) :: note(*)
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_cov_inertial_to_rtn_propagate
    function c_encounter_plane_propagate(value, std_dev, correlation, out_value, out_std_dev, gradient, note, det) &
      bind(c, name='rm_conjunction_encounter_plane_propagate') result(st)
      import :: c_double, c_int32_t, c_ptr, detail_t
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), gradient(*)
      integer(c_int32_t), intent(out) :: note(*)
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_encounter_plane_propagate
    function c_encounter_plane_rtn_propagate(value, std_dev, correlation, out_value, out_std_dev, gradient, note, det) &
      bind(c, name='rm_conjunction_encounter_plane_rtn_propagate') result(st)
      import :: c_double, c_int32_t, c_ptr, detail_t
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), gradient(*)
      integer(c_int32_t), intent(out) :: note(*)
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_encounter_plane_rtn_propagate
    function c_relative_state_rtn_propagate(value, std_dev, correlation, out_value, out_std_dev, gradient, note, det) &
      bind(c, name='rm_conjunction_relative_state_rtn_propagate') result(st)
      import :: c_double, c_int32_t, c_ptr, detail_t
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), gradient(*)
      integer(c_int32_t), intent(out) :: note(*)
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_relative_state_rtn_propagate
    function c_miss_vector_rtn_propagate(value, std_dev, correlation, out_value, out_std_dev, gradient, note, det) &
      bind(c, name='rm_conjunction_miss_vector_rtn_propagate') result(st)
      import :: c_double, c_int32_t, c_ptr, detail_t
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), gradient(*)
      integer(c_int32_t), intent(out) :: note(*)
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_miss_vector_rtn_propagate
    function c_mahalanobis_2d_propagate(value, std_dev, correlation, out_value, out_std_dev, gradient, note, det) &
      bind(c, name='rm_conjunction_mahalanobis_2d_propagate') result(st)
      import :: c_double, c_int32_t, c_ptr, detail_t
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), gradient(*)
      integer(c_int32_t), intent(out) :: note(*)
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_mahalanobis_2d_propagate
    function c_ellipsoid_entry_exit_propagate(value, std_dev, correlation, out_value, out_std_dev, gradient, note, det) &
      bind(c, name='rm_conjunction_ellipsoid_entry_exit_propagate') result(st)
      import :: c_double, c_int32_t, c_ptr, detail_t
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), gradient(*)
      integer(c_int32_t), intent(out) :: note(*)
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_ellipsoid_entry_exit_propagate
    function c_ellipsoid_duration_propagate(value, std_dev, correlation, out_value, out_std_dev, gradient, note, det) &
      bind(c, name='rm_conjunction_ellipsoid_duration_propagate') result(st)
      import :: c_double, c_int32_t, c_ptr, detail_t
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*), gradient(*)
      integer(c_int32_t), intent(out) :: note(*)
      type(detail_t), intent(inout) :: det
      integer(c_int32_t) :: st
    end function c_ellipsoid_duration_propagate
  end interface

  interface closest_approach
    module procedure closest_approach, closest_approach_m
  end interface closest_approach
  interface encounter_frame
    module procedure encounter_frame, encounter_frame_m
  end interface encounter_frame
  interface rtn_frame
    module procedure rtn_frame, rtn_frame_m
  end interface rtn_frame
  interface cov_rtn_to_inertial
    module procedure cov_rtn_to_inertial, cov_rtn_to_inertial_m
  end interface cov_rtn_to_inertial
  interface cov_inertial_to_rtn
    module procedure cov_inertial_to_rtn, cov_inertial_to_rtn_m
  end interface cov_inertial_to_rtn
  interface encounter_plane
    module procedure encounter_plane, encounter_plane_m
  end interface encounter_plane
  interface encounter_plane_rtn
    module procedure encounter_plane_rtn, encounter_plane_rtn_m
  end interface encounter_plane_rtn
  interface relative_state_rtn
    module procedure relative_state_rtn, relative_state_rtn_m
  end interface relative_state_rtn
  interface miss_vector_rtn
    module procedure miss_vector_rtn, miss_vector_rtn_m
  end interface miss_vector_rtn
  interface mahalanobis_2d
    module procedure mahalanobis_2d, mahalanobis_2d_m
  end interface mahalanobis_2d
  interface ellipsoid_entry_exit
    module procedure ellipsoid_entry_exit, ellipsoid_entry_exit_m
  end interface ellipsoid_entry_exit
  interface ellipsoid_duration
    module procedure ellipsoid_duration, ellipsoid_duration_m
  end interface ellipsoid_duration

  interface pc_foster
    module procedure pc_foster, pc_foster_m
  end interface pc_foster
  interface pc_chan
    module procedure pc_chan, pc_chan_m
  end interface pc_chan
  interface pc_small_radius
    module procedure pc_small_radius, pc_small_radius_m
  end interface pc_small_radius
  interface pc_equal_area_square
    module procedure pc_equal_area_square, pc_equal_area_square_m
  end interface pc_equal_area_square
  interface pc_max_small_radius
    module procedure pc_max_small_radius, pc_max_small_radius_m
  end interface pc_max_small_radius
  interface pc_max_major_axis
    module procedure pc_max_major_axis, pc_max_major_axis_m
  end interface pc_max_major_axis
  interface pc_max_orientation_scale
    module procedure pc_max_orientation_scale, pc_max_orientation_scale_m
  end interface pc_max_orientation_scale
  interface pc_orientation_bounds
    module procedure pc_orientation_bounds, pc_orientation_bounds_m
  end interface pc_orientation_bounds
  interface pc_small_radius_scaled
    module procedure pc_small_radius_scaled, pc_small_radius_scaled_m
  end interface pc_small_radius_scaled
  interface pc_dilution_scales
    module procedure pc_dilution_scales, pc_dilution_scales_m
  end interface pc_dilution_scales
  interface principal_2d
    module procedure principal_2d, principal_2d_m
  end interface principal_2d
  interface normal_interval
    module procedure normal_interval, normal_interval_m
  end interface normal_interval
  interface normal_centred
    module procedure normal_centred, normal_centred_m
  end interface normal_centred
  interface normal_upper_tail
    module procedure normal_upper_tail, normal_upper_tail_m
  end interface normal_upper_tail
  interface normal_upper_quantile
    module procedure normal_upper_quantile, normal_upper_quantile_m
  end interface normal_upper_quantile
  interface normal_quantile
    module procedure normal_quantile, normal_quantile_m
  end interface normal_quantile
  interface apsis_gap
    module procedure apsis_gap, apsis_gap_m
  end interface apsis_gap
  interface encounter_duration
    module procedure encounter_duration, encounter_duration_m
  end interface encounter_duration

  public :: note_text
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
  public :: mahalanobis_3d, mahalanobis_3d_combined, mahalanobis_3d_tail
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

  !> Distance in standard deviations between two positions with covariances; no unit.
  subroutine mahalanobis_3d(r1, r2, c1, c2, out, err)
    real(dp), intent(in) :: r1(3)
    real(dp), intent(in) :: r2(3)
    real(dp), intent(in) :: c1(6)
    real(dp), intent(in) :: c2(6)
    real(dp), intent(out) :: out
    type(rm_error), intent(out) :: err
    type(detail_t) :: det
    integer(c_int32_t) :: st
    call clear(det)
    out = 0.0_dp
    st = c_mahalanobis_3d(r1, r2, c1, c2, out, det)
    call finish(st, det, err)
    if (st /= 0) out = 0.0_dp
  end subroutine mahalanobis_3d

  !> Distance in standard deviations of one miss vector for one combined covariance; no unit.
  subroutine mahalanobis_3d_combined(r, c, out, err)
    real(dp), intent(in) :: r(3)
    real(dp), intent(in) :: c(6)
    real(dp), intent(out) :: out
    type(rm_error), intent(out) :: err
    type(detail_t) :: det
    integer(c_int32_t) :: st
    call clear(det)
    out = 0.0_dp
    st = c_mahalanobis_3d_combined(r, c, out, det)
    call finish(st, det, err)
    if (st /= 0) out = 0.0_dp
  end subroutine mahalanobis_3d_combined

  !> Chance that a three-dimensional normal error is at least d standard deviations long; no unit.
  subroutine mahalanobis_3d_tail(d, out, err)
    real(dp), intent(in) :: d
    real(dp), intent(out) :: out
    type(rm_error), intent(out) :: err
    type(detail_t) :: det
    integer(c_int32_t) :: st
    call clear(det)
    out = 0.0_dp
    st = c_mahalanobis_3d_tail(d, out, det)
    call finish(st, det, err)
    if (st /= 0) out = 0.0_dp
  end subroutine mahalanobis_3d_tail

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

  !> The text of the note of a measured result: empty for a clean result, `near_limit: <input>` when the
  !! two-standard-deviation interval of an input leaves its range or a seam is near, and
  !! `unavailable: <reason>` for an output with no single linear uncertainty.
  function note_text(res) result(s)
    type(measured_result), intent(in) :: res
    character(len=:), allocatable :: s
    select case (iand(res%note, 255))
    case (0)
      s = ''
    case (1)
      if (len_trim(res%input) > 0) then
        s = 'near_limit: ' // trim(res%input)
      else
        s = 'near_limit'
      end if
    case (2)
      if (len_trim(res%input) > 0) then
        s = 'unavailable: ' // trim(res%input) // ' is at a jump of the result'
      else
        s = 'unavailable: no single linear uncertainty'
      end if
    case default
      s = 'unknown note'
    end select
  end function note_text

  !> Calls a C propagation function with a correlation matrix (identity when absent) and maps the arrays.
  subroutine run_propagate(fn, names, v, s, n, m, res, err, correlation)
    procedure(c_prop) :: fn
    integer, intent(in) :: n, m
    character(len=16), intent(in) :: names(n)
    real(dp), intent(in) :: v(n), s(n)
    type(measured_result), intent(out) :: res(m)
    type(rm_error), intent(out) :: err
    real(dp), intent(in), optional :: correlation(:, :)
    type(detail_t) :: det
    integer(c_int32_t) :: st, note(m)
    real(dp) :: ov(m), os(m), g(m * n)
    real(dp), allocatable, target :: cm(:)
    type(c_ptr) :: cp
    integer :: i, j, k, pos
    call clear(det)
    cp = c_null_ptr
    ov = 0.0_dp
    os = 0.0_dp
    g = 0.0_dp
    note = 0
    if (present(correlation)) then
      if (size(correlation, 1) /= n .or. size(correlation, 2) /= n) then
        err%status = rm_invalid_input + 256 * 3
        err%kind = rm_invalid_input
        err%kind_name = 'invalid_input'
        err%field = 'correlation'
        err%reason = 'correlation must be a square matrix with one row per input'
        return
      end if
      allocate (cm(n * n))
      do i = 1, n
        do j = 1, n
          cm((i - 1) * n + j) = correlation(i, j)
        end do
      end do
      cp = c_loc(cm)
    end if
    st = fn(v, s, cp, ov, os, g, note, det)
    call finish(st, det, err)
    if (st /= 0) then
      if (len_trim(err%reason) == 0) err%reason = 'every output is unavailable'
      return
    end if
    do k = 1, m
      res(k)%value = ov(k)
      res(k)%std_dev = os(k)
      res(k)%n_inputs = n
      res(k)%gradient(1:n) = g((k - 1) * n + 1:k * n)
      res(k)%note = int(note(k))
      res(k)%available = iand(res(k)%note, 255) /= 2
      pos = res(k)%note / 256
      if (pos >= 1 .and. pos <= n) res(k)%input = names(pos)
    end do
  end subroutine run_propagate

  !> Measured form of pc_foster: one measured number per input, in the order of the plain call.
  subroutine pc_foster_m(e, r, out, err, correlation)
    type(measured), intent(in) :: e(5)
    type(measured), intent(in) :: r
    type(measured_result), intent(out) :: out
    type(rm_error), intent(out) :: err
    real(dp), intent(in), optional :: correlation(:, :)
    type(measured_result) :: res(1)
    call run_propagate(c_pc_foster_propagate, [character(len=16) :: 'xm', 'zm', 'sxx', 'sxz', 'szz', 'r'], &
                       [e%value, r%value], &
                       [e%std_dev, r%std_dev], &
                       6, 1, res, err, correlation)
    out = res(1)
  end subroutine pc_foster_m

  !> Measured form of pc_chan: one measured number per input, in the order of the plain call.
  subroutine pc_chan_m(e, r, out, err, correlation)
    type(measured), intent(in) :: e(5)
    type(measured), intent(in) :: r
    type(measured_result), intent(out) :: out
    type(rm_error), intent(out) :: err
    real(dp), intent(in), optional :: correlation(:, :)
    type(measured_result) :: res(1)
    call run_propagate(c_pc_chan_propagate, [character(len=16) :: 'xm', 'zm', 'sxx', 'sxz', 'szz', 'r'], &
                       [e%value, r%value], &
                       [e%std_dev, r%std_dev], &
                       6, 1, res, err, correlation)
    out = res(1)
  end subroutine pc_chan_m

  !> Measured form of closest_approach: one measured number per input, in the order of the plain call.
  subroutine closest_approach_m(s1, s2, out, err, correlation)
    type(measured), intent(in) :: s1(6)
    type(measured), intent(in) :: s2(6)
    type(measured_result), intent(out) :: out(3)
    type(rm_error), intent(out) :: err
    real(dp), intent(in), optional :: correlation(:, :)
    type(measured_result) :: res(3)
    call run_propagate(c_closest_approach_propagate, [character(len=16) :: &
                       's1_r1', 's1_r2', 's1_r3', 's1_v1', 's1_v2', 's1_v3', &
                       's2_r1', 's2_r2', 's2_r3', 's2_v1', 's2_v2', 's2_v3'], &
                       [s1%value, s2%value], &
                       [s1%std_dev, s2%std_dev], &
                       12, 3, res, err, correlation)
    out = res
  end subroutine closest_approach_m

  !> Measured form of encounter_frame: one measured number per input, in the order of the plain call.
  subroutine encounter_frame_m(s1, s2, out, err, correlation)
    type(measured), intent(in) :: s1(6)
    type(measured), intent(in) :: s2(6)
    type(measured_result), intent(out) :: out(9)
    type(rm_error), intent(out) :: err
    real(dp), intent(in), optional :: correlation(:, :)
    type(measured_result) :: res(9)
    call run_propagate(c_encounter_frame_propagate, [character(len=16) :: &
                       's1_r1', 's1_r2', 's1_r3', 's1_v1', 's1_v2', 's1_v3', &
                       's2_r1', 's2_r2', 's2_r3', 's2_v1', 's2_v2', 's2_v3'], &
                       [s1%value, s2%value], &
                       [s1%std_dev, s2%std_dev], &
                       12, 9, res, err, correlation)
    out = res
  end subroutine encounter_frame_m

  !> Measured form of rtn_frame: one measured number per input, in the order of the plain call.
  subroutine rtn_frame_m(s, out, err, correlation)
    type(measured), intent(in) :: s(6)
    type(measured_result), intent(out) :: out(9)
    type(rm_error), intent(out) :: err
    real(dp), intent(in), optional :: correlation(:, :)
    type(measured_result) :: res(9)
    call run_propagate(c_rtn_frame_propagate, [character(len=16) :: &
                       's_r1', 's_r2', 's_r3', 's_v1', 's_v2', 's_v3'], &
                       [s%value], &
                       [s%std_dev], &
                       6, 9, res, err, correlation)
    out = res
  end subroutine rtn_frame_m

  !> Measured form of cov_rtn_to_inertial: one measured number per input, in the order of the plain call.
  subroutine cov_rtn_to_inertial_m(s, c, out, err, correlation)
    type(measured), intent(in) :: s(6)
    type(measured), intent(in) :: c(6)
    type(measured_result), intent(out) :: out(6)
    type(rm_error), intent(out) :: err
    real(dp), intent(in), optional :: correlation(:, :)
    type(measured_result) :: res(6)
    call run_propagate(c_cov_rtn_to_inertial_propagate, [character(len=16) :: &
                       's_r1', 's_r2', 's_r3', 's_v1', 's_v2', 's_v3', &
                       'c_xx', 'c_xy', 'c_xz', 'c_yy', 'c_yz', 'c_zz'], &
                       [s%value, c%value], &
                       [s%std_dev, c%std_dev], &
                       12, 6, res, err, correlation)
    out = res
  end subroutine cov_rtn_to_inertial_m

  !> Measured form of cov_inertial_to_rtn: one measured number per input, in the order of the plain call.
  subroutine cov_inertial_to_rtn_m(s, c, out, err, correlation)
    type(measured), intent(in) :: s(6)
    type(measured), intent(in) :: c(6)
    type(measured_result), intent(out) :: out(6)
    type(rm_error), intent(out) :: err
    real(dp), intent(in), optional :: correlation(:, :)
    type(measured_result) :: res(6)
    call run_propagate(c_cov_inertial_to_rtn_propagate, [character(len=16) :: &
                       's_r1', 's_r2', 's_r3', 's_v1', 's_v2', 's_v3', &
                       'c_xx', 'c_xy', 'c_xz', 'c_yy', 'c_yz', 'c_zz'], &
                       [s%value, c%value], &
                       [s%std_dev, c%std_dev], &
                       12, 6, res, err, correlation)
    out = res
  end subroutine cov_inertial_to_rtn_m

  !> Measured form of encounter_plane: one measured number per input, in the order of the plain call.
  subroutine encounter_plane_m(s1, s2, c1, c2, out, err, correlation)
    type(measured), intent(in) :: s1(6)
    type(measured), intent(in) :: s2(6)
    type(measured), intent(in) :: c1(6)
    type(measured), intent(in) :: c2(6)
    type(measured_result), intent(out) :: out(5)
    type(rm_error), intent(out) :: err
    real(dp), intent(in), optional :: correlation(:, :)
    type(measured_result) :: res(5)
    call run_propagate(c_encounter_plane_propagate, [character(len=16) :: &
                       's1_r1', 's1_r2', 's1_r3', 's1_v1', 's1_v2', 's1_v3', &
                       's2_r1', 's2_r2', 's2_r3', 's2_v1', 's2_v2', 's2_v3', &
                       'c1_xx', 'c1_xy', 'c1_xz', 'c1_yy', 'c1_yz', 'c1_zz', &
                       'c2_xx', 'c2_xy', 'c2_xz', 'c2_yy', 'c2_yz', 'c2_zz'], &
                       [s1%value, s2%value, c1%value, c2%value], &
                       [s1%std_dev, s2%std_dev, c1%std_dev, c2%std_dev], &
                       24, 5, res, err, correlation)
    out = res
  end subroutine encounter_plane_m

  !> Measured form of encounter_plane_rtn: one measured number per input, in the order of the plain call.
  subroutine encounter_plane_rtn_m(s1, s2, c1, c2, out, err, correlation)
    type(measured), intent(in) :: s1(6)
    type(measured), intent(in) :: s2(6)
    type(measured), intent(in) :: c1(6)
    type(measured), intent(in) :: c2(6)
    type(measured_result), intent(out) :: out(5)
    type(rm_error), intent(out) :: err
    real(dp), intent(in), optional :: correlation(:, :)
    type(measured_result) :: res(5)
    call run_propagate(c_encounter_plane_rtn_propagate, [character(len=16) :: &
                       's1_r1', 's1_r2', 's1_r3', 's1_v1', 's1_v2', 's1_v3', &
                       's2_r1', 's2_r2', 's2_r3', 's2_v1', 's2_v2', 's2_v3', &
                       'c1_xx', 'c1_xy', 'c1_xz', 'c1_yy', 'c1_yz', 'c1_zz', &
                       'c2_xx', 'c2_xy', 'c2_xz', 'c2_yy', 'c2_yz', 'c2_zz'], &
                       [s1%value, s2%value, c1%value, c2%value], &
                       [s1%std_dev, s2%std_dev, c1%std_dev, c2%std_dev], &
                       24, 5, res, err, correlation)
    out = res
  end subroutine encounter_plane_rtn_m

  !> Measured form of relative_state_rtn: one measured number per input, in the order of the plain call.
  subroutine relative_state_rtn_m(s1, s2, out, err, correlation)
    type(measured), intent(in) :: s1(6)
    type(measured), intent(in) :: s2(6)
    type(measured_result), intent(out) :: out(6)
    type(rm_error), intent(out) :: err
    real(dp), intent(in), optional :: correlation(:, :)
    type(measured_result) :: res(6)
    call run_propagate(c_relative_state_rtn_propagate, [character(len=16) :: &
                       's1_r1', 's1_r2', 's1_r3', 's1_v1', 's1_v2', 's1_v3', &
                       's2_r1', 's2_r2', 's2_r3', 's2_v1', 's2_v2', 's2_v3'], &
                       [s1%value, s2%value], &
                       [s1%std_dev, s2%std_dev], &
                       12, 6, res, err, correlation)
    out = res
  end subroutine relative_state_rtn_m

  !> Measured form of miss_vector_rtn: one measured number per input, in the order of the plain call.
  subroutine miss_vector_rtn_m(s1, s2, out, err, correlation)
    type(measured), intent(in) :: s1(6)
    type(measured), intent(in) :: s2(6)
    type(measured_result), intent(out) :: out(3)
    type(rm_error), intent(out) :: err
    real(dp), intent(in), optional :: correlation(:, :)
    type(measured_result) :: res(3)
    call run_propagate(c_miss_vector_rtn_propagate, [character(len=16) :: &
                       's1_r1', 's1_r2', 's1_r3', 's1_v1', 's1_v2', 's1_v3', &
                       's2_r1', 's2_r2', 's2_r3', 's2_v1', 's2_v2', 's2_v3'], &
                       [s1%value, s2%value], &
                       [s1%std_dev, s2%std_dev], &
                       12, 3, res, err, correlation)
    out = res
  end subroutine miss_vector_rtn_m

  !> Measured form of mahalanobis_2d: one measured number per input, in the order of the plain call.
  subroutine mahalanobis_2d_m(e, out, err, correlation)
    type(measured), intent(in) :: e(5)
    type(measured_result), intent(out) :: out
    type(rm_error), intent(out) :: err
    real(dp), intent(in), optional :: correlation(:, :)
    type(measured_result) :: res(1)
    call run_propagate(c_mahalanobis_2d_propagate, [character(len=16) :: &
                       'xm', 'zm', 'sxx', 'sxz', 'szz'], &
                       [e%value], &
                       [e%std_dev], &
                       5, 1, res, err, correlation)
    out = res(1)
  end subroutine mahalanobis_2d_m

  !> Measured form of ellipsoid_entry_exit: one measured number per input, in the order of the plain call.
  subroutine ellipsoid_entry_exit_m(dr, dv, axes, out, err, correlation)
    type(measured), intent(in) :: dr(3)
    type(measured), intent(in) :: dv(3)
    type(measured), intent(in) :: axes(3)
    type(measured_result), intent(out) :: out(2)
    type(rm_error), intent(out) :: err
    real(dp), intent(in), optional :: correlation(:, :)
    type(measured_result) :: res(2)
    call run_propagate(c_ellipsoid_entry_exit_propagate, [character(len=16) :: &
                       'dr_x', 'dr_y', 'dr_z', 'dv_x', 'dv_y', 'dv_z', &
                       'axes_x', 'axes_y', 'axes_z'], &
                       [dr%value, dv%value, axes%value], &
                       [dr%std_dev, dv%std_dev, axes%std_dev], &
                       9, 2, res, err, correlation)
    out = res
  end subroutine ellipsoid_entry_exit_m

  !> Measured form of ellipsoid_duration: one measured number per input, in the order of the plain call.
  subroutine ellipsoid_duration_m(dr, dv, axes, out, err, correlation)
    type(measured), intent(in) :: dr(3)
    type(measured), intent(in) :: dv(3)
    type(measured), intent(in) :: axes(3)
    type(measured_result), intent(out) :: out
    type(rm_error), intent(out) :: err
    real(dp), intent(in), optional :: correlation(:, :)
    type(measured_result) :: res(1)
    call run_propagate(c_ellipsoid_duration_propagate, [character(len=16) :: &
                       'dr_x', 'dr_y', 'dr_z', 'dv_x', 'dv_y', 'dv_z', &
                       'axes_x', 'axes_y', 'axes_z'], &
                       [dr%value, dv%value, axes%value], &
                       [dr%std_dev, dv%std_dev, axes%std_dev], &
                       9, 1, res, err, correlation)
    out = res(1)
  end subroutine ellipsoid_duration_m

  !> Measured form of pc_small_radius: one measured number per input, in the order of the plain call.
  subroutine pc_small_radius_m(e, r, out, err, correlation)
    type(measured), intent(in) :: e(5)
    type(measured), intent(in) :: r
    type(measured_result), intent(out) :: out
    type(rm_error), intent(out) :: err
    real(dp), intent(in), optional :: correlation(:, :)
    type(measured_result) :: res(1)
    call run_propagate(c_pc_small_radius_propagate, [character(len=16) :: 'xm', 'zm', 'sxx', 'sxz', 'szz', 'r'], &
                       [e%value, r%value], &
                       [e%std_dev, r%std_dev], &
                       6, 1, res, err, correlation)
    out = res(1)
  end subroutine pc_small_radius_m

  !> Measured form of pc_equal_area_square: one measured number per input, in the order of the plain call.
  subroutine pc_equal_area_square_m(e, r, out, err, correlation)
    type(measured), intent(in) :: e(5)
    type(measured), intent(in) :: r
    type(measured_result), intent(out) :: out
    type(rm_error), intent(out) :: err
    real(dp), intent(in), optional :: correlation(:, :)
    type(measured_result) :: res(1)
    call run_propagate(c_pc_equal_area_square_propagate, [character(len=16) :: 'xm', 'zm', 'sxx', 'sxz', 'szz', 'r'], &
                       [e%value, r%value], &
                       [e%std_dev, r%std_dev], &
                       6, 1, res, err, correlation)
    out = res(1)
  end subroutine pc_equal_area_square_m

  !> Measured form of pc_max_small_radius: one measured number per input, in the order of the plain call.
  subroutine pc_max_small_radius_m(e, r, out, err, correlation)
    type(measured), intent(in) :: e(5)
    type(measured), intent(in) :: r
    type(measured_result), intent(out) :: out(2)
    type(rm_error), intent(out) :: err
    real(dp), intent(in), optional :: correlation(:, :)
    type(measured_result) :: res(2)
    call run_propagate(c_pc_max_small_radius_propagate, [character(len=16) :: 'xm', 'zm', 'sxx', 'sxz', 'szz', 'r'], &
                       [e%value, r%value], &
                       [e%std_dev, r%std_dev], &
                       6, 2, res, err, correlation)
    out = res
  end subroutine pc_max_small_radius_m

  !> Measured form of pc_max_major_axis: one measured number per input, in the order of the plain call.
  subroutine pc_max_major_axis_m(e, r, out, err, correlation)
    type(measured), intent(in) :: e(5)
    type(measured), intent(in) :: r
    type(measured_result), intent(out) :: out(2)
    type(rm_error), intent(out) :: err
    real(dp), intent(in), optional :: correlation(:, :)
    type(measured_result) :: res(2)
    call run_propagate(c_pc_max_major_axis_propagate, [character(len=16) :: 'xm', 'zm', 'sxx', 'sxz', 'szz', 'r'], &
                       [e%value, r%value], &
                       [e%std_dev, r%std_dev], &
                       6, 2, res, err, correlation)
    out = res
  end subroutine pc_max_major_axis_m

  !> Measured form of pc_max_orientation_scale: one measured number per input, in the order of the plain call.
  subroutine pc_max_orientation_scale_m(e, r, out, err, correlation)
    type(measured), intent(in) :: e(5)
    type(measured), intent(in) :: r
    type(measured_result), intent(out) :: out(2)
    type(rm_error), intent(out) :: err
    real(dp), intent(in), optional :: correlation(:, :)
    type(measured_result) :: res(2)
    call run_propagate(c_pc_max_orientation_scale_propagate, [character(len=16) :: 'xm', 'zm', 'sxx', 'sxz', 'szz', 'r'], &
                       [e%value, r%value], &
                       [e%std_dev, r%std_dev], &
                       6, 2, res, err, correlation)
    out = res
  end subroutine pc_max_orientation_scale_m

  !> Measured form of pc_orientation_bounds: one measured number per input, in the order of the plain call.
  subroutine pc_orientation_bounds_m(e, r, out, err, correlation)
    type(measured), intent(in) :: e(5)
    type(measured), intent(in) :: r
    type(measured_result), intent(out) :: out(2)
    type(rm_error), intent(out) :: err
    real(dp), intent(in), optional :: correlation(:, :)
    type(measured_result) :: res(2)
    call run_propagate(c_pc_orientation_bounds_propagate, [character(len=16) :: 'xm', 'zm', 'sxx', 'sxz', 'szz', 'r'], &
                       [e%value, r%value], &
                       [e%std_dev, r%std_dev], &
                       6, 2, res, err, correlation)
    out = res
  end subroutine pc_orientation_bounds_m

  !> Measured form of pc_small_radius_scaled: one measured number per input, in the order of the plain call.
  subroutine pc_small_radius_scaled_m(e, r, k, out, err, correlation)
    type(measured), intent(in) :: e(5)
    type(measured), intent(in) :: r
    type(measured), intent(in) :: k
    type(measured_result), intent(out) :: out
    type(rm_error), intent(out) :: err
    real(dp), intent(in), optional :: correlation(:, :)
    type(measured_result) :: res(1)
    call run_propagate(c_pc_small_radius_scaled_propagate, [character(len=16) :: 'xm', 'zm', 'sxx', 'sxz', 'szz', 'r', 'k'], &
                       [e%value, r%value, k%value], &
                       [e%std_dev, r%std_dev, k%std_dev], &
                       7, 1, res, err, correlation)
    out = res(1)
  end subroutine pc_small_radius_scaled_m

  !> Measured form of pc_dilution_scales: one measured number per input, in the order of the plain call.
  subroutine pc_dilution_scales_m(e, r, threshold, out, err, correlation)
    type(measured), intent(in) :: e(5)
    type(measured), intent(in) :: r
    type(measured), intent(in) :: threshold
    type(measured_result), intent(out) :: out(2)
    type(rm_error), intent(out) :: err
    real(dp), intent(in), optional :: correlation(:, :)
    type(measured_result) :: res(2)
    call run_propagate(c_pc_dilution_scales_propagate, [character(len=16) :: 'xm', 'zm', 'sxx', 'sxz', 'szz', 'r', 'threshold'], &
                       [e%value, r%value, threshold%value], &
                       [e%std_dev, r%std_dev, threshold%std_dev], &
                       7, 2, res, err, correlation)
    out = res
  end subroutine pc_dilution_scales_m

  !> Measured form of principal_2d: one measured number per input, in the order of the plain call.
  subroutine principal_2d_m(sxx, sxy, syy, out, err, correlation)
    type(measured), intent(in) :: sxx
    type(measured), intent(in) :: sxy
    type(measured), intent(in) :: syy
    type(measured_result), intent(out) :: out(3)
    type(rm_error), intent(out) :: err
    real(dp), intent(in), optional :: correlation(:, :)
    type(measured_result) :: res(3)
    call run_propagate(c_principal_2d_propagate, [character(len=16) :: 'sxx', 'sxy', 'syy'], &
                       [sxx%value, sxy%value, syy%value], &
                       [sxx%std_dev, sxy%std_dev, syy%std_dev], &
                       3, 3, res, err, correlation)
    out = res
  end subroutine principal_2d_m

  !> Measured form of normal_interval: one measured number per input, in the order of the plain call.
  subroutine normal_interval_m(lo, hi, out, err, correlation)
    type(measured), intent(in) :: lo
    type(measured), intent(in) :: hi
    type(measured_result), intent(out) :: out
    type(rm_error), intent(out) :: err
    real(dp), intent(in), optional :: correlation(:, :)
    type(measured_result) :: res(1)
    call run_propagate(c_normal_interval_propagate, [character(len=16) :: 'lo', 'hi'], &
                       [lo%value, hi%value], &
                       [lo%std_dev, hi%std_dev], &
                       2, 1, res, err, correlation)
    out = res(1)
  end subroutine normal_interval_m

  !> Measured form of normal_centred: one measured number per input, in the order of the plain call.
  subroutine normal_centred_m(centre, half, out, err, correlation)
    type(measured), intent(in) :: centre
    type(measured), intent(in) :: half
    type(measured_result), intent(out) :: out
    type(rm_error), intent(out) :: err
    real(dp), intent(in), optional :: correlation(:, :)
    type(measured_result) :: res(1)
    call run_propagate(c_normal_centred_propagate, [character(len=16) :: 'centre', 'half'], &
                       [centre%value, half%value], &
                       [centre%std_dev, half%std_dev], &
                       2, 1, res, err, correlation)
    out = res(1)
  end subroutine normal_centred_m

  !> Measured form of normal_upper_tail: one measured number per input, in the order of the plain call.
  subroutine normal_upper_tail_m(x, out, err, correlation)
    type(measured), intent(in) :: x
    type(measured_result), intent(out) :: out
    type(rm_error), intent(out) :: err
    real(dp), intent(in), optional :: correlation(:, :)
    type(measured_result) :: res(1)
    call run_propagate(c_normal_upper_tail_propagate, [character(len=16) :: 'x'], &
                       [x%value], &
                       [x%std_dev], &
                       1, 1, res, err, correlation)
    out = res(1)
  end subroutine normal_upper_tail_m

  !> Measured form of normal_upper_quantile: one measured number per input, in the order of the plain call.
  subroutine normal_upper_quantile_m(q, out, err, correlation)
    type(measured), intent(in) :: q
    type(measured_result), intent(out) :: out
    type(rm_error), intent(out) :: err
    real(dp), intent(in), optional :: correlation(:, :)
    type(measured_result) :: res(1)
    call run_propagate(c_normal_upper_quantile_propagate, [character(len=16) :: 'q'], &
                       [q%value], &
                       [q%std_dev], &
                       1, 1, res, err, correlation)
    out = res(1)
  end subroutine normal_upper_quantile_m

  !> Measured form of normal_quantile: one measured number per input, in the order of the plain call.
  subroutine normal_quantile_m(p, out, err, correlation)
    type(measured), intent(in) :: p
    type(measured_result), intent(out) :: out
    type(rm_error), intent(out) :: err
    real(dp), intent(in), optional :: correlation(:, :)
    type(measured_result) :: res(1)
    call run_propagate(c_normal_quantile_propagate, [character(len=16) :: 'p'], &
                       [p%value], &
                       [p%std_dev], &
                       1, 1, res, err, correlation)
    out = res(1)
  end subroutine normal_quantile_m

  !> Measured form of apsis_gap: one measured number per input, in the order of the plain call.
  subroutine apsis_gap_m(a1, e1, a2, e2, out, err, correlation)
    type(measured), intent(in) :: a1
    type(measured), intent(in) :: e1
    type(measured), intent(in) :: a2
    type(measured), intent(in) :: e2
    type(measured_result), intent(out) :: out
    type(rm_error), intent(out) :: err
    real(dp), intent(in), optional :: correlation(:, :)
    type(measured_result) :: res(1)
    call run_propagate(c_apsis_gap_propagate, [character(len=16) :: 'a1', 'e1', 'a2', 'e2'], &
                       [a1%value, e1%value, a2%value, e2%value], &
                       [a1%std_dev, e1%std_dev, a2%std_dev, e2%std_dev], &
                       4, 1, res, err, correlation)
    out = res(1)
  end subroutine apsis_gap_m

  !> Measured form of encounter_duration: one measured number per input, in the order of the plain call.
  subroutine encounter_duration_m(miss, speed, d, out, err, correlation)
    type(measured), intent(in) :: miss
    type(measured), intent(in) :: speed
    type(measured), intent(in) :: d
    type(measured_result), intent(out) :: out
    type(rm_error), intent(out) :: err
    real(dp), intent(in), optional :: correlation(:, :)
    type(measured_result) :: res(1)
    call run_propagate(c_encounter_duration_propagate, [character(len=16) :: 'miss', 'speed', 'd'], &
                       [miss%value, speed%value, d%value], &
                       [miss%std_dev, speed%std_dev, d%std_dev], &
                       3, 1, res, err, correlation)
    out = res(1)
  end subroutine encounter_duration_m

end module ricemath_conjunction
