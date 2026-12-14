package main;
use strict;
use warnings;
use Test2::V0;
use File::Spec;
use File::Temp                  qw(tempdir tempfile);
use Math::RiceMath::Conjunction ();
use version                     ();

# Given the release, When checking its version, Then CPAN accepts the strict v-string.
ok( version::is_strict($Math::RiceMath::Conjunction::VERSION), 'strict CPAN version' );
is( $Math::RiceMath::Conjunction::VERSION, 'v0.1.1', 'release version' );

# Given each platform, When selecting filenames, Then its native suffix is used.
for my $case (
    [ MSWin32 => [qw(ricemath_conjunction_capi.dll libricemath_conjunction_capi.dll)] ],
    [ darwin  => ['libricemath_conjunction_capi.dylib'] ],
    [ linux   => ['libricemath_conjunction_capi.so'] ]
    )
{
    is( [ Math::RiceMath::Conjunction::_library_names( $case->[0] ) ],
        $case->[1], "$case->[0] filenames" );
}

# Given an explicit missing override, When resolving, Then fallback is forbidden.
{
    local $ENV{RICEMATH_CONJUNCTION_LIB} = __FILE__ . '.missing';
    my $error = dies { Math::RiceMath::Conjunction::_library_path() };
    isa_ok( $error, 'Math::RiceMath::Conjunction::Error::LibraryNotFound' );
    like( "$error", qr/RICEMATH_CONJUNCTION_LIB/xms, 'override named' );
    like(
        "$error",
        qr{https://github.com/ricemath/ricemath-conjunction/releases}xms,
        'prebuilt archives named'
    );
}

# Given an existing override, When resolving, Then it wins over other sources.
{
    my ( $fh, $path ) = tempfile();
    close $fh or die "Cannot close temporary library: $!";
    local $ENV{RICEMATH_CONJUNCTION_LIB} = $path;
    is( Math::RiceMath::Conjunction::_library_path(), $path, 'existing override wins' );
}

# Given a native library, When calling the public API, Then exact geometric cases agree.
subtest 'live FFI' => sub {
    my $path = eval { Math::RiceMath::Conjunction::_library_path() };
    if ( !$path ) {
        diag "$@";
        plan skip_all => 'native C library is not installed';
    }
    is( Math::RiceMath::Conjunction::normal_interval( 0, 0 ),       0, 'empty normal interval' );
    is( Math::RiceMath::Conjunction::encounter_duration( 0, 2, 4 ), 4, 'central sphere crossing' );
    my $axes = Math::RiceMath::Conjunction::principal_2d( 4, 0, 1 );
    is( [ @{$axes}{qw(var_major var_minor angle)} ], [ 4, 1, 0 ], 'diagonal covariance' );
};
done_testing;
1;
