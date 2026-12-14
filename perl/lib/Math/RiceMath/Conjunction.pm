package Math::RiceMath::Conjunction;
use strict;
use warnings;
use Exporter 'import';
use Symbol         qw(qualify_to_ref);
use File::Basename qw(dirname);
use File::Spec;
use Math::RiceMath::Conjunction::FFI;
our $VERSION = 'v0.1.1';
our @EXPORT_OK;

# Discovery is separate from loading so an absent native library does not prevent import.
sub library_names {
    my ($platform) = @_;
    return qw(ricemath_conjunction_capi.dll libricemath_conjunction_capi.dll)
        if $platform eq 'MSWin32';
    return ('libricemath_conjunction_capi.dylib') if $platform eq 'darwin';
    return ('libricemath_conjunction_capi.so');
}

sub _find_library {
    my ( $names, @dirs ) = @_;
    for my $dir (@dirs) {
        next if !defined $dir || !length $dir || ref $dir;
        for my $name ( @{$names} ) {
            my $path = File::Spec->catfile( $dir, $name );
            return $path if -f $path;
        }
    }
    return;
}

sub _alien_library {
    my $path = eval {
        require Alien::RiceMath;
        my @paths = Alien::RiceMath->dynamic_libs;
        my ($found) = grep { defined $_ && !ref $_ && -f $_ } @paths;
        $found;
    };
    return $path;
}

sub _check_library {
    my $path = eval {
        require FFI::CheckLib;
        FFI::CheckLib::find_lib( lib => 'ricemath_conjunction_capi' );
    };
    return $path if defined $path && -f $path;
    return;
}

sub library_path {
    my @names = library_names($^O);
    my $root  = File::Spec->rel2abs(__FILE__);
    $root = dirname($root) for 1 .. 5;
    my $default  = File::Spec->catfile( $root, 'target', 'release', $names[0] );
    my $override = $ENV{RICEMATH_CONJUNCTION_LIB};
    if ( defined $override && length $override ) {
        return $override if -f $override;
        return _library_missing( $override, $default, @names );
    }
    my $alien = _alien_library();
    return $alien if defined $alien;
    my $share = _find_library( \@names,
        map { File::Spec->catdir( $_, 'auto', 'share', 'dist', 'Math-RiceMath-Conjunction' ) }
        grep { !ref $_ } @INC );
    return $share if defined $share;
    my $checked = _check_library();
    return $checked if defined $checked;
    my $variable
        = $^O eq 'MSWin32' ? 'PATH'
        : $^O eq 'darwin'  ? 'DYLD_LIBRARY_PATH'
        :                    'LD_LIBRARY_PATH';
    my $separator = $^O eq 'MSWin32' ? qr/;/xms : qr/:/xms;
    my @dirs      = split $separator, $ENV{$variable} // q{};
    my $system = _find_library( \@names, @dirs, '/usr/local/lib', '/usr/lib', '/opt/homebrew/lib' );
    return $system if defined $system;
    my $repo = _find_library( \@names, File::Spec->catdir( $root, 'target', 'release' ) );
    return $repo if defined $repo;
    return _library_missing( $override, $default, @names );
}

sub _library_missing {
    my ( $override, $default, @names ) = @_;
    return Math::RiceMath::Conjunction::Error::LibraryNotFound->throw(
              message => 'Library not found: RICEMATH_CONJUNCTION_LIB='
            . ( $override // '(unset)' )
            . '; filenames='
            . join( q{,}, @names )
            . "; default=$default; get prebuilt C archives from "
            . 'https://github.com/ricemath/ricemath-conjunction/releases' );
}

my @functions = (
    [ principal_2d             => 'rm_conjunction_principal_2d', [qw(sxx sxy syy)], 'Principal' ],
    [ mahalanobis_2d           => 'rm_conjunction_mahalanobis_2d',           [qw(e)] ],
    [ pc_small_radius          => 'rm_conjunction_pc_small_radius',          [qw(e r)] ],
    [ pc_max_small_radius      => 'rm_conjunction_pc_max_small_radius',      [qw(e r)], 'Maximum' ],
    [ pc_orientation_bounds    => 'rm_conjunction_pc_orientation_bounds',    [qw(e r)], 'Pair' ],
    [ pc_max_major_axis        => 'rm_conjunction_pc_max_major_axis',        [qw(e r)], 'Maximum' ],
    [ pc_max_orientation_scale => 'rm_conjunction_pc_max_orientation_scale', [qw(e r)], 'Maximum' ],
    [ pc_small_radius_scaled   => 'rm_conjunction_pc_small_radius_scaled',   [qw(e r k)] ],
    [ pc_dilution_scales    => 'rm_conjunction_pc_dilution_scales', [qw(e r threshold)], 'Pair' ],
    [ pc_chan               => 'rm_conjunction_pc_chan',               [qw(e r)] ],
    [ normal_interval       => 'rm_conjunction_normal_interval',       [qw(lo hi)] ],
    [ normal_centred        => 'rm_conjunction_normal_centred',        [qw(centre half)] ],
    [ normal_upper_tail     => 'rm_conjunction_normal_upper_tail',     [qw(x)] ],
    [ normal_upper_quantile => 'rm_conjunction_normal_upper_quantile', [qw(q)] ],
    [ normal_quantile       => 'rm_conjunction_normal_quantile',       [qw(p)] ],
    [ pc_foster             => 'rm_conjunction_pc_foster',             [qw(e r)] ],
    [ apsis_gap             => 'rm_conjunction_apsis_gap',             [qw(a1 e1 a2 e2)] ],
    [ encounter_duration    => 'rm_conjunction_encounter_duration',    [qw(miss speed d)] ],
    [ ellipsoid_entry_exit  => 'rm_conjunction_ellipsoid_entry_exit',  [qw(dr dv axes)], 'Pair' ],
    [ ellipsoid_duration    => 'rm_conjunction_ellipsoid_duration',    [qw(dr dv axes)] ],
    [ pc_equal_area_square  => 'rm_conjunction_pc_equal_area_square',  [qw(e r)] ],
    [ closest_approach      => 'rm_conjunction_closest_approach',      [qw(s1 s2)], 'Approach' ],
    [ encounter_frame       => 'rm_conjunction_encounter_frame',       [qw(s1 s2)], 'Frame' ],
    [ rtn_frame             => 'rm_conjunction_rtn_frame',             [qw(s)],     'Frame' ],
    [ cov_rtn_to_inertial   => 'rm_conjunction_cov_rtn_to_inertial',   [qw(s c)],   'Cov3' ],
    [ cov_inertial_to_rtn   => 'rm_conjunction_cov_inertial_to_rtn',   [qw(s c)],   'Cov3' ],
    [   encounter_plane_rtn => 'rm_conjunction_encounter_plane_rtn',
        [qw(s1 s2 c1_rtn c2_rtn)], 'Encounter'
    ],
    [ relative_state_rtn => 'rm_conjunction_relative_state_rtn', [qw(s1 s2)],       'State' ],
    [ miss_vector_rtn    => 'rm_conjunction_miss_vector_rtn',    [qw(s1 s2)],       'Vec3' ],
    [ encounter_plane    => 'rm_conjunction_encounter_plane',    [qw(s1 s2 c1 c2)], 'Encounter' ],
);

for my $row (@functions) {
    my ( $name, $c_name, $args, $result ) = @{$row};
    for my $narrow ( 0, 1 ) {
        my $public = $name . ( $narrow ? '_f32' : q{} );
        *{ qualify_to_ref( $public, __PACKAGE__ ) }
            = Math::RiceMath::Conjunction::FFI::wrapper( $public,
            $c_name . ( $narrow ? '_f32' : q{} ),
            $args, $result, $narrow );
        push @EXPORT_OK, $public;
    }
}
1;
__END__
=head1 NAME

Math::RiceMath::Conjunction - Spacecraft conjunction geometry and collision probability

=head1 SYNOPSIS

    use Math::RiceMath::Conjunction qw(pc_chan);
    my $pc = pc_chan({xm=>1, zm=>0, sxx=>4, sxz=>0, szz=>1}, 0.1);

=head1 DESCRIPTION

No functions are exported by default. Encounter inputs are hash references with
xm, zm, sxx, sxz and szz; use consistent length units and squared covariance units.
States are hashes with r and v three-element array references. Covariances are
hashes with xx, xy, xz, yy, yz and zz. Vectors dr, dv and axes are three-element
array references; axes must be positive. Results are numbers, hashes or arrays. The _f32 twins compute in single precision.

=head1 FUNCTIONS

C<principal_2d(sxx, sxy, syy) / principal_2d_f32(sxx, sxy, syy)>: Returns var_major, var_minor and angle (radians) of a positive definite covariance.

C<mahalanobis_2d(e) / mahalanobis_2d_f32(e)>: Returns the dimensionless Mahalanobis distance.

C<pc_small_radius(e, r) / pc_small_radius_f32(e, r)>: Returns the small-radius collision probability for positive radius r.

C<pc_max_small_radius(e, r) / pc_max_small_radius_f32(e, r)>: Returns pc and standard-deviation scale k maximizing the small-radius probability.

C<pc_orientation_bounds(e, r) / pc_orientation_bounds_f32(e, r)>: Returns lo and hi probabilities over covariance rotations.

C<pc_max_major_axis(e, r) / pc_max_major_axis_f32(e, r)>: Returns pc and k maximizing probability over the major standard deviation.

C<pc_max_orientation_scale(e, r) / pc_max_orientation_scale_f32(e, r)>: Returns pc and k maximizing probability over orientation and scale.

C<pc_small_radius_scaled(e, r, k) / pc_small_radius_scaled_f32(e, r, k)>: Returns small-radius probability at positive standard-deviation scale k.

C<pc_dilution_scales(e, r, threshold) / pc_dilution_scales_f32(e, r, threshold)>: Returns lo and hi scales at a positive probability threshold.

C<pc_chan(e, r) / pc_chan_f32(e, r)>: Returns the Chan series collision probability for positive radius r.

C<normal_interval(lo, hi) / normal_interval_f32(lo, hi)>: Returns standard normal probability between ordered bounds, including infinite endpoints.

C<normal_centred(centre, half) / normal_centred_f32(centre, half)>: Returns normal mass at finite centre with nonnegative half width.

C<normal_upper_tail(x) / normal_upper_tail_f32(x)>: Returns standard normal upper-tail probability, including infinite thresholds.

C<normal_upper_quantile(q) / normal_upper_quantile_f32(q)>: Returns the upper-tail quantile for 0 < q < 1.

C<normal_quantile(p) / normal_quantile_f32(p)>: Returns the cumulative quantile for 0 < p < 1.

C<pc_foster(e, r) / pc_foster_f32(e, r)>: Returns the Foster disk collision probability for positive radius r.

C<apsis_gap(a1, e1, a2, e2) / apsis_gap_f32(a1, e1, a2, e2)>: Returns the signed radial gap of two elliptic orbits.

C<encounter_duration(miss, speed, d) / encounter_duration_f32(miss, speed, d)>: Returns time inside a screening sphere of radius d.

C<ellipsoid_entry_exit(dr, dv, axes) / ellipsoid_entry_exit_f32(dr, dv, axes)>: Returns lo and hi entry and exit times for an intersecting ellipsoid.

C<ellipsoid_duration(dr, dv, axes) / ellipsoid_duration_f32(dr, dv, axes)>: Returns time inside an ellipsoid, zero for a miss or tangency.

C<pc_equal_area_square(e, r) / pc_equal_area_square_f32(e, r)>: Returns the equal-area square collision probability for positive radius r.

C<closest_approach(s1, s2) / closest_approach_f32(s1, s2)>: Returns t, miss and speed at linear closest approach.

C<encounter_frame(s1, s2) / encounter_frame_f32(s1, s2)>: Returns encounter axes x, y and z as three-element array references.

C<rtn_frame(s) / rtn_frame_f32(s)>: Returns radial, transverse and normal axes x, y and z.

C<cov_rtn_to_inertial(s, c) / cov_rtn_to_inertial_f32(s, c)>: Returns covariance xx, xy, xz, yy, yz and zz in inertial axes.

C<cov_inertial_to_rtn(s, c) / cov_inertial_to_rtn_f32(s, c)>: Returns covariance xx, xy, xz, yy, yz and zz on RTN axes.

C<encounter_plane_rtn(s1, s2, c1_rtn, c2_rtn) / encounter_plane_rtn_f32(s1, s2, c1_rtn, c2_rtn)>: Returns the encounter from covariances on each object's RTN axes.

C<relative_state_rtn(s1, s2) / relative_state_rtn_f32(s1, s2)>: Returns relative position r and velocity v on the first state's RTN axes.

C<miss_vector_rtn(s1, s2) / miss_vector_rtn_f32(s1, s2)>: Returns the miss vector on the first state's RTN axes as an array reference.

C<encounter_plane(s1, s2, c1, c2) / encounter_plane_f32(s1, s2, c1, c2)>: Returns xm, zm, sxx, sxz and szz from inertial states and covariances.

=head1 ERRORS

Calls throw L<Math::RiceMath::Conjunction::Error> subclasses with caller-owned C details.
Set C<RICEMATH_CONJUNCTION_LIB> to select a native library. A missing explicit path
throws C<LibraryNotFound> immediately. Otherwise the loader checks optional
C<Alien::RiceMath>, installed C<auto/share/dist/Math-RiceMath-Conjunction> folders,
optional C<FFI::CheckLib>, the platform library path, standard library folders,
and the repository release folder, in that order. Optional helpers are not required.
Linux uses C<.so>, macOS uses C<.dylib>, and Windows uses C<.dll>.
Get prebuilt C archives from
L<https://github.com/ricemath/ricemath-conjunction/releases>.

=head1 LICENSE

MIT OR Apache-2.0. Copyright Kevin J. Rice.

=cut
