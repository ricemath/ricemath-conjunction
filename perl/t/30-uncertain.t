package main;
use strict;
use warnings;
use Test2::V0;
use File::Spec;
use FindBin                     qw($Bin);
use Carp                        qw(croak);
use Math::RiceMath::Conjunction ();

# Scenarios of tests/features/conjunction_perl.feature, run over the C library.
my $root = File::Spec->catdir( $Bin, '..', '..' );
my $data = File::Spec->catfile( $root, 'tests', 'data', 'uncertain_reference.tsv' );
plan skip_all => 'repository checkout required' if !-f $data;

my @encounter = qw(xm zm sxx sxz szz);
my %takes_e   = map { $_ => 1 } qw(
    pc_small_radius pc_foster pc_chan pc_equal_area_square pc_max_small_radius pc_orientation_bounds
    pc_max_major_axis pc_max_orientation_scale pc_small_radius_scaled pc_dilution_scales
);

sub record { my ( $v, $s ) = @_; return { value => $v, std_dev => $s }; }

sub arguments {
    my ( $name, $items ) = @_;
    return @{$items} if !$takes_e{$name};
    my %e;
    @e{@encounter} = @{$items}[ 0 .. 4 ];
    return ( \%e, @{$items}[ 5 .. $#{$items} ] );
}

sub numbers { return map { $_ + 0 } split /\s+/xms, $_[0]; }

sub function { return Math::RiceMath::Conjunction->can( $_[0] ) || croak "no $_[0]"; }

sub close_to {
    my ( $got, $want, $label ) = @_;
    return ok( abs( $got - $want ) <= 1e-9 * abs($want), $label ) || diag("$got vs $want");
}

sub read_rows {
    open my $fh, '<', $data or croak "Cannot open $data: $!";
    my @rows = map { [ split /\t/xms, $_ ] } grep { !/^\#/xms && /_u\t/xms } map { chomp; $_ } <$fh>;
    close $fh or croak "Cannot close $data";
    return @rows;
}

# Given numeric inputs and the previous API, When a function runs, Then it returns a plain number.
{
    my $e = { xm => 1, zm => 0.5, sxx => 4, sxz => 0.5, szz => 2 };
    my $plain = Math::RiceMath::Conjunction::pc_foster( $e, 1.5 );
    ok( !ref $plain, 'plain result is a number' );
    like( dies { Math::RiceMath::Conjunction::pc_foster($e) }, qr/expects 2 arguments/xms, 'argument count' );
    isa_ok( dies { Math::RiceMath::Conjunction::pc_foster( $e, -1 ) },
        ['Math::RiceMath::Conjunction::Error::InvalidInput'], 'plain error class' );
}

# Given the reference file, When each function runs with records, Then value, std_dev and gradient agree.
for my $row ( read_rows() ) {
    my ( $fn, $variant, $vals, $devs, $grad, $sd, $val ) = @{$row};
    next if $variant !~ /^independent/xms;
    ( my $name = $fn ) =~ s/_u\z//xms;
    my ( undef, $field ) = split m{/}xms, $variant;
    my @v   = numbers($vals);
    my @u   = numbers($devs);
    my @rec = map { record( $v[$_], $u[$_] ) } 0 .. $#v;
    my $out = function($name)->( arguments( $name, \@rec ) );
    my $pick = sub { my ($x) = @_; return ref $x eq 'HASH' ? $x->{ $field // 'var_major' } : $x; };
    my $label = "$fn $variant";
    close_to( $pick->( $out->{value} ),   $val, "$label value" );
    close_to( $pick->( $out->{std_dev} ), $sd,  "$label std_dev" );
    my @want = numbers($grad);
    my $got  = $pick->( $out->{gradient} );
    for my $i ( 0 .. $#want ) {
        if   ( $want[$i] == 0 ) { is( $got->[$i], 0, "$label g$i" ); }
        else                    { close_to( $got->[$i], $want[$i], "$label g$i" ); }
    }
    my $plain = function($name)->( arguments( $name, \@v ) );
    my $nominal = $pick->( $out->{value} );
    is( pack( 'd', $nominal ), pack( 'd', $pick->($plain) ), "$label nominal bits" );
}

# Given zero deviations, When a call has records, Then no variance is added.
{
    my $e = { xm => record( 1, 0 ), zm => 0.5, sxx => 4, sxz => 0.5, szz => 2 };
    my $out = Math::RiceMath::Conjunction::pc_foster( $e, record( 1.5, 0 ) );
    is( $out->{std_dev}, 0, 'all-exact inputs give zero deviation' );
}

# Given bad input, When a call runs, Then the error names the problem.
{
    package Math::RiceMath::Uncertain;
    sub new { return bless {}, shift }
    package main;
    my $error = dies { Math::RiceMath::Conjunction::normal_quantile( Math::RiceMath::Uncertain->new ) };
    isa_ok( $error, ['Math::RiceMath::Conjunction::Error::InvalidInput'], 'Uncertain object rejected' );
    like( "$error", qr/correlation/xms, 'explains correlation loss' );
    for my $bad ( -1, 9**9**9, -sin(9**9**9) ) {
        my $e = dies { Math::RiceMath::Conjunction::normal_quantile( record( 0.5, $bad ) ) };
        isa_ok( $e, ['Math::RiceMath::Conjunction::Error'], "bad std_dev $bad" );
        is( $e->field, 'std_dev', 'names std_dev' );
    }
    ok( dies { Math::RiceMath::Conjunction::normal_quantile( record( 1.5, 0.1 ) ) }, 'invalid nominal value' );
    like(
        dies { Math::RiceMath::Conjunction::normal_quantile( record( 'a', 1 ) ) },
        qr/value must be a number/xms,
        'value is a number'
    );
}

# Given an interval that crosses a limit, When a call runs, Then carp emits near_limit naming the input.
{
    my @seen;
    local $SIG{__WARN__} = sub { push @seen, @_ };
    my $out = Math::RiceMath::Conjunction::normal_quantile( record( 0.001, 0.0006 ) );
    is( scalar @{ $out->{warnings} }, 1, 'one warning' );
    is( $out->{warnings}[0]{input}, 'p', 'names p' );
    ok( defined $out->{value} && defined $out->{std_dev}, 'full result' );
    is( scalar @seen, 1, 'carp called once' );
    like( $seen[0], qr/near_limit.*\bp\b/xms, 'carp text' );
}

# Given a seam, When the interval crosses it, Then the whole gradient is returned.
{
    local $SIG{__WARN__} = sub { };
    my $out = Math::RiceMath::Conjunction::normal_centred( record( 8, 0.001 ), record( 0.125, 0.001 ) );
    ok( $out->{std_dev} >= 0, 'corner deviation' );
    is( scalar @{ $out->{gradient} }, 2, 'whole gradient' );
}

# Given a jump, When an output is unavailable, Then it is undef with a reason and the others stay normal.
{
    ok( dies { Math::RiceMath::Conjunction::principal_2d( record( 1, 0.01 ), 0, 1 ) }, 'all unavailable dies' );
    my $out = Math::RiceMath::Conjunction::principal_2d( record( 1.001, 0.01 ), 0, 1 );
    is( $out->{value}{angle},   undef, 'angle value undef' );
    is( $out->{std_dev}{angle}, undef, 'angle std_dev undef' );
    like( $out->{unavailable}{angle}, qr/unavailable/xms, 'reason in unavailable' );
    ok( defined $out->{value}{var_major} && defined $out->{std_dev}{var_major}, 'others normal' );
}

done_testing;
1;
