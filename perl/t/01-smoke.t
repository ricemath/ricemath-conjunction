package main;
use strict;
use warnings;
use Test2::V0;
use File::Spec;
use File::Path                  qw(make_path);
use Carp                        qw(croak);
use File::Temp                  qw(tempdir tempfile);
use Math::RiceMath::Conjunction ();
use version                     ();

# Given the release, When checking its version, Then CPAN accepts the strict v-string.
ok( version::is_strict($Math::RiceMath::Conjunction::VERSION), 'strict CPAN version' );
is( $Math::RiceMath::Conjunction::VERSION, 'v0.1.1', 'release version' );

sub check_discovery {

    # Given each platform, When selecting filenames, Then its native suffix is used.
    for my $case (
        [ MSWin32 => [qw(ricemath_conjunction_capi.dll libricemath_conjunction_capi.dll)] ],
        [ darwin  => ['libricemath_conjunction_capi.dylib'] ],
        [ linux   => ['libricemath_conjunction_capi.so'] ]
        )
    {
        is( [ Math::RiceMath::Conjunction::library_names( $case->[0] ) ],
            $case->[1], "$case->[0] filenames" );
    }

    # Given an explicit missing override, When resolving, Then fallback is forbidden.
    {
        local $ENV{RICEMATH_CONJUNCTION_LIB} = __FILE__ . '.missing';
        my $error = dies { Math::RiceMath::Conjunction::library_path() };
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
        my ( $fh, $path ) = tempfile( UNLINK => 1 );
        close $fh or croak "Cannot close temporary library: $!";
        local $ENV{RICEMATH_CONJUNCTION_LIB} = $path;
        is( Math::RiceMath::Conjunction::library_path(), $path, 'existing override wins' );
    }

    return;
}
check_discovery();

# Given optional providers, When they return absent files or fail, Then discovery continues.
subtest 'optional provider adapters' => sub {
    local $INC{'Alien/RiceMath.pm'} = __FILE__;
    local $INC{'FFI/CheckLib.pm'}   = __FILE__;
    my $path       = __FILE__;
    my $alien_mode = Alien::RiceMath->can('dynamic_libs') ? 'override' : 'add';
    my $check_mode = FFI::CheckLib->can('find_lib')       ? 'override' : 'add';
    my $alien      = mock 'Alien::RiceMath' =>
        ( $alien_mode => [ dynamic_libs => sub { return ( undef, $path ); } ], );
    my $check = mock 'FFI::CheckLib' => ( $check_mode => [ find_lib => sub { return $path; } ], );
    local $ENV{RICEMATH_CONJUNCTION_LIB} = q{};
    local @INC = ();
    is( Math::RiceMath::Conjunction::library_path(), __FILE__, 'Alien dynamic library' );
    $path = __FILE__ . '.missing';
    my $alien_failure = mock 'Alien::RiceMath' =>
        ( override => [ dynamic_libs => sub { croak 'optional provider failed'; } ], );
    my $check_found
        = mock 'FFI::CheckLib' => ( override => [ find_lib => sub { return __FILE__; } ], );
    is( Math::RiceMath::Conjunction::library_path(), __FILE__, 'CheckLib after Alien failure' );
};

# Given competing sources, When resolving, Then the first existing source wins.
subtest 'discovery order' => sub {
    my $temp  = tempdir( TMPDIR => 1, CLEANUP => 1 );
    my @names = Math::RiceMath::Conjunction::library_names($^O);
    my $share = File::Spec->catdir( $temp, 'auto', 'share', 'dist', 'Math-RiceMath-Conjunction' );
    make_path($share);
    my $shared = File::Spec->catfile( $share, $names[0] );
    open my $fh, '>', $shared or croak "Cannot create share library: $!";
    close $fh or croak "Cannot close share library: $!";
    local $ENV{RICEMATH_CONJUNCTION_LIB} = q{};
    local @INC = ( $temp, @INC );
    my ( $alien, $checked );
    my $mock = mock 'Math::RiceMath::Conjunction' => (
        override => [
            _alien_library => sub { return $alien; },
            _check_library => sub { return $checked; },
        ],
    );
    $alien   = __FILE__;
    $checked = $shared;
    is( Math::RiceMath::Conjunction::library_path(), __FILE__, 'Alien wins over share' );
    $alien   = undef;
    $checked = __FILE__;
    is( Math::RiceMath::Conjunction::library_path(), $shared, 'share wins over CheckLib' );
    local @INC = ();
    is( Math::RiceMath::Conjunction::library_path(), __FILE__, 'CheckLib wins over system' );
    $checked = undef;
    my $variable
        = $^O eq 'MSWin32' ? 'PATH'
        : $^O eq 'darwin'  ? 'DYLD_LIBRARY_PATH'
        :                    'LD_LIBRARY_PATH';
    local $ENV{$variable} = $share;
    is( Math::RiceMath::Conjunction::library_path(), $shared, 'core platform path scan' );
};

# Given exhausted discovery, When resolving, Then the error names the platform and remedy.
subtest 'missing native library' => sub {
    local $ENV{RICEMATH_CONJUNCTION_LIB} = undef;
    my $mock = mock 'Math::RiceMath::Conjunction' => (
        override => [
            _alien_library => sub { return; },
            _check_library => sub { return; },
            _find_library  => sub { return; },
        ],
    );
    my $error = dies { Math::RiceMath::Conjunction::library_path() };
    isa_ok( $error, 'Math::RiceMath::Conjunction::Error::LibraryNotFound' );
    my ($filename) = Math::RiceMath::Conjunction::library_names($^O);
    like( "$error", qr/\Q$filename\E/xms,            'native platform filename' );
    like( "$error", qr/RICEMATH_CONJUNCTION_LIB/xms, 'override remedy' );
    like(
        "$error",
        qr{https://github.com/ricemath/ricemath-conjunction/releases}xms,
        'archive remedy'
    );
};

# Given a native library, When calling the public API, Then exact geometric cases agree.
subtest 'live FFI' => sub {
    my $path = eval { Math::RiceMath::Conjunction::library_path() };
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
