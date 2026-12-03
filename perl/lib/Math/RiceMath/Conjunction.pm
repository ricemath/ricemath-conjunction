package Math::RiceMath::Conjunction;
use strict;
use warnings;
use Exporter 'import';
use Symbol qw(qualify_to_ref);
use Math::RiceMath::Conjunction::FFI;
our $VERSION = '0.1.0';
our @EXPORT_OK;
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

Functions use the C library with identical Rust core bits. No functions are
exported by default. Encounter inputs are hash references with xm, zm, sxx,
sxz and szz. Use consistent length units and squared length for covariance.
Scalar results are numbers; structured results are hash references. Each _f32
twin rounds inputs and computes in single precision.

=head1 FUNCTIONS

=head2 principal_2d(sxx, sxy, syy) / principal_2d_f32(sxx, sxy, syy)

Returns var_major, var_minor and angle (radians) of a positive definite covariance.

=head2 mahalanobis_2d(e) / mahalanobis_2d_f32(e)

Returns the dimensionless Mahalanobis distance.

=head2 pc_small_radius(e, r) / pc_small_radius_f32(e, r)

Returns the small-radius collision probability for positive radius r.

=head2 pc_max_small_radius(e, r) / pc_max_small_radius_f32(e, r)

Returns pc and standard-deviation scale k maximizing the small-radius probability.

=head2 pc_orientation_bounds(e, r) / pc_orientation_bounds_f32(e, r)

Returns lo and hi probabilities over covariance rotations.

=head2 pc_max_major_axis(e, r) / pc_max_major_axis_f32(e, r)

Returns pc and k maximizing probability over the major standard deviation.

=head2 pc_max_orientation_scale(e, r) / pc_max_orientation_scale_f32(e, r)

Returns pc and k maximizing probability over orientation and scale.

=head2 pc_small_radius_scaled(e, r, k) / pc_small_radius_scaled_f32(e, r, k)

Returns small-radius probability at positive standard-deviation scale k.

=head2 pc_dilution_scales(e, r, threshold) / pc_dilution_scales_f32(e, r, threshold)

Returns lo and hi scales at a positive probability threshold.

=head2 pc_chan(e, r) / pc_chan_f32(e, r)

Returns the Chan series collision probability for positive radius r.

=head2 normal_interval(lo, hi) / normal_interval_f32(lo, hi)

Returns standard normal probability between ordered bounds, including infinite endpoints.

=head2 normal_centred(centre, half) / normal_centred_f32(centre, half)

Returns normal mass at finite centre with nonnegative half width.

=head2 normal_upper_tail(x) / normal_upper_tail_f32(x)

Returns standard normal upper-tail probability, including infinite thresholds.

=head2 normal_upper_quantile(q) / normal_upper_quantile_f32(q)

Returns the upper-tail quantile for 0 < q < 1.

=head2 normal_quantile(p) / normal_quantile_f32(p)

Returns the cumulative quantile for 0 < p < 1.

=head1 ERRORS

Calls throw L<Math::RiceMath::Conjunction::Error> subclasses on C errors;
accessors preserve status, kind, kind_name, field, reason, position and valid
numeric details. LibraryNotFound names the environment override and default
release library paths. Set RICEMATH_CONJUNCTION_LIB to select a library.
Each call owns its error detail; successful calls do not retain an earlier error.

=head1 LICENSE

MIT OR Apache-2.0. Copyright Kevin J. Rice.

=cut
