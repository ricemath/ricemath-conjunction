package Math::RiceMath::Conjunction::FFI;
use strict;
use warnings;
use FFI::Platypus 2.00;
use Carp                  qw(croak carp);
use Scalar::Util          qw(blessed looks_like_number);
use FFI::Platypus::Buffer qw(scalar_to_buffer);
use Math::RiceMath::Conjunction::Error;
{

    package Math::RiceMath::Conjunction::FFI::Encounter;    ## no critic (Modules::ProhibitMultiplePackages) -- C record layouts need separate classes.
    use FFI::Platypus::Record;
    record_layout_1( map { ( 'double' => $_ ) } qw(xm zm sxx sxz szz) );

    package Math::RiceMath::Conjunction::FFI::Encounter32;    ## no critic (Modules::ProhibitMultiplePackages) -- C record layouts need separate classes.
    use FFI::Platypus::Record;
    record_layout_1( map { ( 'float' => $_ ) } qw(xm zm sxx sxz szz) );

    package Math::RiceMath::Conjunction::FFI::Principal;      ## no critic (Modules::ProhibitMultiplePackages) -- C record layouts need separate classes.
    use FFI::Platypus::Record;
    record_layout_1( map { ( 'double' => $_ ) } qw(var_major var_minor angle) );

    package Math::RiceMath::Conjunction::FFI::Principal32;    ## no critic (Modules::ProhibitMultiplePackages) -- C record layouts need separate classes.
    use FFI::Platypus::Record;
    record_layout_1( map { ( 'float' => $_ ) } qw(var_major var_minor angle) );

    package Math::RiceMath::Conjunction::FFI::Maximum;        ## no critic (Modules::ProhibitMultiplePackages) -- C record layouts need separate classes.
    use FFI::Platypus::Record;
    record_layout_1( double => 'pc', double => 'k' );

    package Math::RiceMath::Conjunction::FFI::Maximum32;      ## no critic (Modules::ProhibitMultiplePackages) -- C record layouts need separate classes.
    use FFI::Platypus::Record;
    record_layout_1( float => 'pc', float => 'k' );

    package Math::RiceMath::Conjunction::FFI::Pair;           ## no critic (Modules::ProhibitMultiplePackages) -- C record layouts need separate classes.
    use FFI::Platypus::Record;
    record_layout_1( double => 'lo', double => 'hi' );

    package Math::RiceMath::Conjunction::FFI::Pair32;         ## no critic (Modules::ProhibitMultiplePackages) -- C record layouts need separate classes.
    use FFI::Platypus::Record;
    record_layout_1( float => 'lo', float => 'hi' );

    package Math::RiceMath::Conjunction::FFI::State;          ## no critic (Modules::ProhibitMultiplePackages) -- C record layouts need separate classes.
    use FFI::Platypus::Record;
    record_layout_1( 'double[3]' => 'r', 'double[3]' => 'v' );

    package Math::RiceMath::Conjunction::FFI::State32;        ## no critic (Modules::ProhibitMultiplePackages) -- C record layouts need separate classes.
    use FFI::Platypus::Record;
    record_layout_1( 'float[3]' => 'r', 'float[3]' => 'v' );

    package Math::RiceMath::Conjunction::FFI::Cov3;           ## no critic (Modules::ProhibitMultiplePackages) -- C record layouts need separate classes.
    use FFI::Platypus::Record;
    record_layout_1(
        double => 'xx',
        double => 'xy',
        double => 'xz',
        double => 'yy',
        double => 'yz',
        double => 'zz'
    );

    package Math::RiceMath::Conjunction::FFI::Cov332;         ## no critic (Modules::ProhibitMultiplePackages) -- C record layouts need separate classes.
    use FFI::Platypus::Record;
    record_layout_1(
        float => 'xx',
        float => 'xy',
        float => 'xz',
        float => 'yy',
        float => 'yz',
        float => 'zz'
    );

    package Math::RiceMath::Conjunction::FFI::Approach;       ## no critic (Modules::ProhibitMultiplePackages) -- C record layouts need separate classes.
    use FFI::Platypus::Record;
    record_layout_1( double => 't', double => 'miss', double => 'speed' );

    package Math::RiceMath::Conjunction::FFI::Approach32;     ## no critic (Modules::ProhibitMultiplePackages) -- C record layouts need separate classes.
    use FFI::Platypus::Record;
    record_layout_1( float => 't', float => 'miss', float => 'speed' );

    package Math::RiceMath::Conjunction::FFI::Frame;          ## no critic (Modules::ProhibitMultiplePackages) -- C record layouts need separate classes.
    use FFI::Platypus::Record;
    record_layout_1( 'double[3]' => 'x', 'double[3]' => 'y', 'double[3]' => 'z' );

    package Math::RiceMath::Conjunction::FFI::Frame32;        ## no critic (Modules::ProhibitMultiplePackages) -- C record layouts need separate classes.
    use FFI::Platypus::Record;
    record_layout_1( 'float[3]' => 'x', 'float[3]' => 'y', 'float[3]' => 'z' );

    package Math::RiceMath::Conjunction::FFI::Vec3;           ## no critic (Modules::ProhibitMultiplePackages) -- C record layouts need separate classes.
    use FFI::Platypus::Record;
    record_layout_1( double => 'x', double => 'y', double => 'z' );

    package Math::RiceMath::Conjunction::FFI::Vec332;         ## no critic (Modules::ProhibitMultiplePackages) -- C record layouts need separate classes.
    use FFI::Platypus::Record;
    record_layout_1( float => 'x', float => 'y', float => 'z' );

    package Math::RiceMath::Conjunction::FFI::MonteCarlo;     ## no critic (Modules::ProhibitMultiplePackages) -- C record layouts need separate classes.
    use FFI::Platypus::Record;
    record_layout_1(
        uint64 => 'hits',
        uint64 => 'samples',
        double => 'pc',
        double => 'lo',
        double => 'hi'
    );

    package Math::RiceMath::Conjunction::FFI::MonteCarlo32;    ## no critic (Modules::ProhibitMultiplePackages) -- C record layouts need separate classes.
    use FFI::Platypus::Record;
    record_layout_1(
        uint64 => 'hits',
        uint64 => 'samples',
        float  => 'pc',
        float  => 'lo',
        float  => 'hi'
    );

    package Math::RiceMath::Conjunction::FFI::Detail;          ## no critic (Modules::ProhibitMultiplePackages) -- C record layouts need separate classes.
    use FFI::Platypus::Record;
    record_layout_1(
        sint32        => 'code',
        uint32        => 'set',
        uint64        => 'expected',
        uint64        => 'found',
        uint64        => 'index',
        double        => 'expected_value',
        double        => 'found_value',
        'string(32)'  => 'field',
        'string(128)' => 'reason'
    );
}
my $ffi;

sub library {
    return $ffi if $ffi;
    my $path   = Math::RiceMath::Conjunction::library_path();
    my $loaded = FFI::Platypus->new( api => 2 );
    $loaded->lib($path);
    $ffi = $loaded;
    return $ffi;
}

my %fields = (
    Encounter => [qw(xm zm sxx sxz szz)],
    Principal => [qw(var_major var_minor angle)],
    Maximum   => [qw(pc k)],
    Pair      => [qw(lo hi)],
    State     => [qw(r v)],
    Cov3      => [qw(xx xy xz yy yz zz)],
    Approach  => [qw(t miss speed)],
    Frame     => [qw(x y z)],
    Vec3      => [qw(x y z)],
);
my %input_type = ( e => 'Encounter', map { $_ => 'State' } qw(s s1 s2) );
$input_type{$_} = 'Cov3' for qw(c c1 c2 c1_rtn c2_rtn);
$input_type{$_} = 'Vec3' for qw(dr dv axes rvec r1 r2);

sub input_record {
    my ( $class, $value, $type ) = @_;
    return $class->new( %{$value} )         if $type ne 'Vec3';
    croak 'A vector expects three elements' if ref $value ne 'ARRAY' || @{$value} != 3;
    my %vector;
    @vector{qw(x y z)} = @{$value};
    return $class->new(%vector);
}

# Functions that take measured inputs: the argument names and the output names of the C propagation call.
my @encounter = qw(xm zm sxx sxz szz);
my %uncertain = (
    principal_2d             => [ [qw(sxx sxy syy)],         [qw(var_major var_minor angle)] ],
    pc_small_radius          => [ [ 'e', 'r' ],              [] ],
    pc_foster                => [ [ 'e', 'r' ],              [] ],
    pc_chan                  => [ [ 'e', 'r' ],              [] ],
    pc_equal_area_square     => [ [ 'e', 'r' ],              [] ],
    pc_small_radius_scaled   => [ [ 'e', 'r', 'k' ],         [] ],
    pc_max_small_radius      => [ [ 'e', 'r' ],              [qw(pc k)] ],
    pc_max_major_axis        => [ [ 'e', 'r' ],              [qw(pc k)] ],
    pc_max_orientation_scale => [ [ 'e', 'r' ],              [qw(pc k)] ],
    pc_orientation_bounds    => [ [ 'e', 'r' ],              [qw(lo hi)] ],
    pc_dilution_scales       => [ [ 'e', 'r', 'threshold' ], [qw(lo hi)] ],
    normal_interval          => [ [qw(lo hi)],               [] ],
    normal_centred           => [ [qw(centre half)],         [] ],
    normal_upper_tail        => [ ['x'],                     [] ],
    normal_upper_quantile    => [ ['q'],                     [] ],
    normal_quantile          => [ ['p'],                     [] ],
    apsis_gap                => [ [qw(a1 e1 a2 e2)],         [] ],
    encounter_duration       => [ [qw(miss speed d)],        [] ],
);

# True when an argument is not a plain number: a reference that is not a plain encounter hash, or a hash
# that holds a reference or a std_dev key. The plain path never goes further than this test.
sub has_nonnumber {
    my @args = @_;
    for my $x (@args) {
        next     if !ref $x;
        return 1 if ref $x ne 'HASH' || exists $x->{std_dev};
        for my $y ( values %{$x} ) { return 1 if ref $y; }
    }
    return 0;
}

sub is_measured {
    my ($x) = @_;
    return ref $x eq 'HASH' && exists $x->{value} && exists $x->{std_dev};
}

sub is_uncertain {
    my ($x) = @_;
    return blessed($x) && ref($x) =~ /Uncertain\z/xms;
}

# Split the arguments into labels, values and deviations. Plain numbers are exact.
sub measured_leaves {
    my ( $name, $names, $args ) = @_;
    my ( @labels, @values, @devs );
    my $leaf = sub {
        my ( $label, $x ) = @_;
        if ( is_uncertain($x) ) {
            Math::RiceMath::Conjunction::Error::InvalidInput->throw(
                status    => 513,
                kind      => 1,
                kind_name => 'invalid_input',
                field     => $label,
                reason    => 'an Uncertain object would lose its correlations: '
                    . 'pass { value => ..., std_dev => ... } records and use the gradient',
                message =>
                    "invalid_input: $label: an Uncertain object would lose its correlations: "
                    . 'pass { value => ..., std_dev => ... } records and use the gradient'
            );
        }
        push @labels, $label;
        if ( is_measured($x) ) {
            croak "$name: $label value must be a number"
                if !defined $x->{value} || ref $x->{value} || !looks_like_number( $x->{value} );
            croak "$name: $label std_dev must be a number"
                if !defined $x->{std_dev}
                || ref $x->{std_dev}
                || !looks_like_number( $x->{std_dev} );
            push @values, $x->{value} + 0;
            push @devs,   $x->{std_dev} + 0;
        }
        else {
            croak "$name: $label must be a number or a { value => ..., std_dev => ... } record"
                if !defined $x || ref $x || !looks_like_number($x);
            push @values, $x + 0;
            push @devs,   0;
        }
        return;
    };
    for my $i ( 0 .. $#{$names} ) {
        my $x = $args->[$i];
        if ( $names->[$i] eq 'e' ) {
            croak "$name: e must be a hash" if ref $x ne 'HASH' && !is_uncertain($x);
            $leaf->( 'e', $x ) if is_uncertain($x);
            $leaf->( $_, $x->{$_} ) for @encounter;
        }
        else { $leaf->( $names->[$i], $x ); }
    }
    return ( \@labels, \@values, \@devs );
}

# Call the C propagation function; return value, std_dev, gradient, warnings and unavailable outputs.
sub uncertain_call {    ## no critic (Subroutines::ProhibitManyArgs) -- one call site passes the fixed per-function table entries.
    my ( $name, $c_name, $spec, $narrow, $function_ref, $args ) = @_;
    my ( $labels, $values, $devs ) = measured_leaves( $name, $spec->[0], $args );
    my @fields = @{ $spec->[1] };
    my $multi  = @fields ? 1 : 0;
    @fields = ('value') if !$multi;
    my $n      = @{$labels};
    my $m      = @fields;
    my $pack   = $narrow ? 'f*' : 'd*';
    my $size   = $narrow ? 4    : 8;
    my $in_v   = pack $pack, @{$values};
    my $in_s   = pack $pack, @{$devs};
    my $out_v  = "\0" x ( $size * $m );
    my $out_s  = "\0" x ( $size * $m );
    my $grad   = "\0" x ( $size * $m * $n );
    my $notes  = "\0" x ( 4 * $m );
    my $detail = Math::RiceMath::Conjunction::FFI::Detail->new;
    ( my $base = $c_name ) =~ s/_f32\z//xms;
    ${$function_ref} //= library()->function( $base . '_propagate' . ( $narrow ? '_f32' : q{} ),
        [ ('opaque') x 7, "record(" . __PACKAGE__ . '::Detail)*' ], 'sint32' );
    my $status = ${$function_ref}->call(
        ( map { ( scalar_to_buffer($_) )[0] } $in_v, $in_s ),                  undef,
        ( map { ( scalar_to_buffer($_) )[0] } $out_v, $out_s, $grad, $notes ), $detail
    );
    Math::RiceMath::Conjunction::Error->from_detail($detail) if $status;
    my @v = unpack $pack, $out_v;
    my @s = unpack $pack, $out_s;
    my @g = unpack $pack, $grad;
    my @k = unpack 'l*', $notes;
    my ( %value, %std_dev, %gradient, %unavailable, @warnings );

    for my $j ( 0 .. $m - 1 ) {
        my $field = $fields[$j];
        my $kind  = $k[$j] & 255;
        my $at    = $k[$j] >> 8;
        my $input = $at > 0 ? ( $labels->[ $at - 1 ] // q{} ) : q{};
        if ( $kind == 2 ) {
            $value{$field}    = undef;
            $std_dev{$field}  = undef;
            $gradient{$field} = undef;
            $unavailable{$field}
                = $input
                ? "unavailable: input $input"
                : 'unavailable: no single linear uncertainty';
            next;
        }
        $value{$field}    = $v[$j];
        $std_dev{$field}  = $s[$j];
        $gradient{$field} = [ @g[ $j * $n .. $j * $n + $n - 1 ] ];
        if ( $kind == 1 ) {
            push @warnings, { kind => 'near_limit', output => $field, input => $input };
            carp "$name: near_limit: input " . ( $input || 'unknown' );
        }
    }
    my $pick = sub { return $multi ? { %{ $_[0] } } : $_[0]{value}; };
    return {
        value       => $pick->( \%value ),
        std_dev     => $pick->( \%std_dev ),
        gradient    => $pick->( \%gradient ),
        inputs      => $labels,
        warnings    => \@warnings,
        unavailable => \%unavailable,
    };
}

sub monte_carlo_wrapper {
    my ( $name, $c_name, $narrow ) = @_;
    my $scalar      = $narrow ? 'float' : 'double';
    my $suffix      = $narrow ? '32'    : q{};
    my $prefix      = __PACKAGE__ . '::';
    my $state_class = $prefix . 'State' . $suffix;
    my $out_class   = $prefix . 'MonteCarlo' . $suffix;
    my $function;
    return sub {
        croak "$name expects five arguments" if @_ != 5;
        my ( $relative, $covariance, $r, $normals, $alpha ) = @_;
        croak 'covariance must be an array of 36 row-major values'
            if ref $covariance ne 'ARRAY' || @{$covariance} != 36;
        croak 'normals must be an array' if ref $normals ne 'ARRAY';
        $function //= library()->function(
            $c_name,
            [   "record($state_class)*", "${scalar}[]",
                $scalar,                 "${scalar}[]",
                'uint64',                $scalar,
                "record($out_class)*",   "record(${prefix}Detail)*"
            ],
            'sint32'
        );
        my $state   = $state_class->new( %{$relative} );
        my $out     = $out_class->new;
        my $detail  = Math::RiceMath::Conjunction::FFI::Detail->new;
        my $count   = scalar @{$normals};
        my $backing = $count ? $normals : [0];
        my $status
            = $function->call( $state, $covariance, $r, $backing, $count, $alpha, $out, $detail );
        Math::RiceMath::Conjunction::Error->from_detail($detail) if $status;
        return { map { $_ => $out->$_() } qw(hits samples pc lo hi) };
    };
}

sub wrapper {
    my ( $name, $c_name, $args, $result, $narrow ) = @_;
    return monte_carlo_wrapper( $name, $c_name, $narrow ) if $result && $result eq "MonteCarlo";
    my $scalar       = $narrow ? 'float' : 'double';
    my $suffix       = $narrow ? '32'    : q{};
    my $prefix       = __PACKAGE__ . '::';
    my @types        = map { $input_type{$_} } @{$args};
    my @classes      = map { $_ ? $prefix . $_ . $suffix : undef } @types;
    my $result_class = $result ? $prefix . $result . $suffix : undef;
    my $function;
    ( my $base = $name ) =~ s/_f32\z//xms;
    my $spec = $uncertain{$base};
    my $propagate;
    return sub {
        croak "$name expects " . scalar @{$args} . ' arguments' if @_ != @{$args};
        return uncertain_call( $name, $c_name, $spec, $narrow, \$propagate, [@_] )
            if $spec && has_nonnumber(@_);
        $function //= library()->function(
            $c_name,
            [   ( map { $_ ? "record($_)*" : $scalar } @classes ),
                $result_class ? "record($result_class)*" : "$scalar*",
                "record(${prefix}Detail)*"
            ],
            'sint32'
        );
        my @values = @_;
        for my $i ( 0 .. $#values ) {
            $values[$i] = input_record( $classes[$i], $values[$i], $types[$i] ) if $classes[$i];
        }
        my $detail = Math::RiceMath::Conjunction::FFI::Detail->new;
        my $out    = $result_class ? $result_class->new : 0;
        my $status = $function->call( @values, $result_class ? $out : \$out, $detail );
        Math::RiceMath::Conjunction::Error->from_detail($detail) if $status;
        return $out                                              if !$result_class;
        my @keys = @{ $fields{$result} };
        return [ map { $out->$_() } @keys ] if $result eq 'Vec3';
        return { map { $_ => $out->$_() } @keys };
    };
}
1;
__END__
=head1 NAME

Math::RiceMath::Conjunction::FFI - Internal C library loader and records

=head1 DESCRIPTION

Uses the native library discovery in Math::RiceMath::Conjunction.
Records follow the C header. Each call owns its output and error detail.

MIT OR Apache-2.0. Copyright Kevin J. Rice.

=cut
