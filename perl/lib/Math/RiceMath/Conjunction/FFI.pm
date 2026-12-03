package Math::RiceMath::Conjunction::FFI;
use strict;
use warnings;
use FFI::Platypus 2.00;
use File::Basename qw(dirname);
use File::Spec;
use Carp qw(croak);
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

    package Math::RiceMath::Conjunction::FFI::Detail;         ## no critic (Modules::ProhibitMultiplePackages) -- C record layouts need separate classes.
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
    my $root = File::Spec->rel2abs(__FILE__);
    $root = dirname($root) for 1 .. 6;
    my $default = File::Spec->catfile( $root, 'target', 'release',
        'libricemath_conjunction_capi.' . ( $^O eq 'darwin' ? 'dylib' : 'so' ) );
    my $override = $ENV{RICEMATH_CONJUNCTION_LIB};
    my $path     = $override // $default;
    if ( !-f $path ) {
        Math::RiceMath::Conjunction::Error::LibraryNotFound->throw(
                  message => 'Library not found: RICEMATH_CONJUNCTION_LIB='
                . ( $override // '(unset)' )
                . "; default=$default" );
    }
    my $loaded = FFI::Platypus->new( api => 2 );
    $loaded->lib($path);
    $ffi = $loaded;
    return $ffi;
}

sub wrapper {
    my ( $name, $args, $result, $narrow ) = @_;
    my $scalar       = $narrow ? 'float' : 'double';
    my $suffix       = $narrow ? '32'    : q{};
    my $prefix       = __PACKAGE__ . '::';
    my $encounter    = $prefix . 'Encounter' . $suffix;
    my $result_class = $result ? $prefix . $result . $suffix : undef;
    my $function;
    return sub {
        croak "$name expects " . scalar @{$args} . ' arguments' if @_ != @{$args};
        $function //= library()->function(
            'rm_conjunction_' . $name,
            [   ( map { $_ eq 'e' ? "record($encounter)*" : $scalar } @{$args} ),
                $result_class ? "record($result_class)*" : "$scalar*",
                "record(${prefix}Detail)*"
            ],
            'sint32'
        );
        my @values = @_;
        $values[0] = $encounter->new( %{ $values[0] } ) if $args->[0] eq 'e';
        my $detail = Math::RiceMath::Conjunction::FFI::Detail->new;
        my $out    = $result_class ? $result_class->new : 0;
        my $status = $function->call( @values, $result_class ? $out : \$out, $detail );
        Math::RiceMath::Conjunction::Error->from_detail($detail) if $status;
        return $out                                              if !$result_class;
        my @fields
            = $result eq 'Principal' ? qw(var_major var_minor angle)
            : $result eq 'Maximum'   ? qw(pc k)
            :                          qw(lo hi);
        return { map { $_ => $out->$_() } @fields };
    };
}
1;
__END__
=head1 NAME

Math::RiceMath::Conjunction::FFI - Internal C library loader and records

=head1 DESCRIPTION

Uses RICEMATH_CONJUNCTION_LIB when set, otherwise the repository release library.
Records follow the C header. Each call owns its output and error detail.

=head1 LICENSE

MIT OR Apache-2.0. Copyright Kevin J. Rice.

=cut
