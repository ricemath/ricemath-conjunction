package main;
use strict;
use warnings;
use Test2::V0;
use lib 'perl/t/lib';
use Replay ();

# Given no result path, When loading records, Then the error names the required variable.
{
    local $ENV{RICEMATH_CONJUNCTION_RESULTS} = undef;
    like( dies { Replay::load_records() }, qr/RICEMATH_CONJUNCTION_RESULTS/xms,
        'unset result path fails explicitly' );
}

# Given Rust fixtures, When replayed publicly, Then status, field and every result bit agree.
my ( $rows, $end ) = Replay::load_records();
my $differences = 0;
my %seen;
for my $row ( @{$rows} ) {
    my $difference = Replay::compare_call($row);
    if ( defined $difference ) {
        note $difference if $differences < 10;
        ++$differences;
    }
    $seen{ $row->{precision} . q{:} . $row->{function} } = 1;
}
note scalar @{$rows} . " replayed R lines; $differences differences; END $end";
is( $differences, 0, 'all fixture statuses, fields and bits match Rust' );

# Given the stream, When counted, Then END agrees and every public function has a line.
is( scalar @{$rows}, $end, 'R count equals END' );
my @mapped;
for my $name ( Replay::function_names() ) {
    for my $precision (qw(f64 f32)) {
        ok( $seen{"$precision:$name"}, "$precision $name has a replay line" );
        push @mapped, $name . ( $precision eq 'f32' ? '_f32' : q{} );
    }
}
is( [ sort @mapped ], [ sort @Math::RiceMath::Conjunction::EXPORT_OK ],
    'replay catalog covers the complete public API' );

done_testing;
1;
