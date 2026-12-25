package main;
use strict;
use warnings;
use Test2::V0;
use File::Spec;
use FindBin                     qw($Bin);
use Math::RiceMath::Conjunction qw(mahalanobis_3d mahalanobis_3d_combined mahalanobis_3d_tail
    mahalanobis_3d_f32 mahalanobis_3d_combined_f32 mahalanobis_3d_tail_f32);

my $data = File::Spec->catdir( $Bin, '..', '..', 'tests', 'data' );
plan skip_all => 'repository reference files required' if !-d $data;

my %eps  = ( q{} => 2**-52, _f32 => 2**-23 );
my %min  = ( q{} => 2**-1022, _f32 => 2**-126 );
my %file = ( q{} => 'distance3.tsv', _f32 => 'distance3_f32.tsv' );

sub vec { return [ @_[ 0 .. 2 ] ]; }

sub cov {
    my %c;
    @c{qw(xx xy xz yy yz zz)} = @_[ 0 .. 5 ];
    return \%c;
}

# Given the reference rows, When each is called, Then the result is inside the Rust bound.
for my $suffix ( q{}, '_f32' ) {
    open my $fh, '<', File::Spec->catfile( $data, $file{$suffix} ) or die "open: $!";
    my $seen = 0;
    while ( my $line = <$fh> ) {
        chomp $line;
        next if $line =~ /^\#/xms;
        my ( $name, @cells ) = split /\t/xms, $line;
        next if $name ne 'mahalanobis_3d' && $name ne 'mahalanobis_3d_tail';
        for my $cell (@cells) {
            my ( $in, $res ) = split /[|]/xms, $cell;
            my @a = split / /xms, $in;
            my ( $error, $o, $scale ) = split / /xms, $res;
            my $call = $name . $suffix;
            my $got  = eval {
                no strict 'refs';
                $name eq 'mahalanobis_3d_tail'
                    ? &{$call}( $a[0] )
                    : &{$call}( vec( @a[ 0 .. 2 ] ), vec( @a[ 3 .. 5 ] ), cov( @a[ 6 .. 11 ] ), cov( @a[ 12 .. 17 ] ) );
            };
            $seen++;
            if ( $error ne q{-} ) {
                my $e = $@;
                ok( ref $e && $e->can('field') && "InvalidInput:" . $e->field eq $error, "$call error $error" )
                    or diag("$e");
                next;
            }
            my $bound = 64 * $eps{$suffix} * $scale * abs($o) + $min{$suffix};
            ok( defined $got && abs( $got - $o ) <= $bound, "$call row $seen" );
        }
    }
    close $fh;
    cmp_ok( $seen, '>=', 100, "rows read for $suffix" );
}

# Given d below 0, When the tail runs, Then the call throws InvalidInput for d.
my $err = dies { mahalanobis_3d_tail(-1) };
ok( $err, 'negative d throws' );
ok( abs( mahalanobis_3d_tail(2) - 0.261464129949111 ) < 1e-14, 'tail at 2' );

done_testing;
