package main;

use strict;
use warnings;

BEGIN {
    if ( !eval { require Test2::V0; 1 } ) {
        print "1..0 # SKIP Test2::V0 is not installed\n";
        exit 0;
    }
    Test2::V0->import();
}
use Carp       qw(croak);
use File::Find qw(find);
use File::Spec;
use FindBin                     qw($Bin);
use Math::RiceMath::Conjunction ();

my $dist = File::Spec->catdir( $Bin, '..' );
my @files;
find(
    {   no_chdir => 1,
        wanted   => sub {
            return if !-f $File::Find::name;
            return if $File::Find::name =~ m{/(?:blib|_build)/}xms;
            return
                if $File::Find::name
                =~ m{/(?:META\.(?:yml|json)|MYMETA\.[^/]+|Makefile|pm_to_blib)\z}xms;
            push @files, File::Spec->abs2rel( $File::Find::name, $dist );
        },
    },
    $dist
);

open my $manifest_fh, '<', File::Spec->catfile( $dist, 'MANIFEST' )
    or croak "Cannot open MANIFEST: $!";
my @manifest = <$manifest_fh>;
close $manifest_fh or croak "Cannot close MANIFEST: $!";
chomp @manifest;
is( [ sort @files ], [ sort @manifest ], 'MANIFEST lists exactly the distribution files' );
for my $file (@manifest) {
    ok( -f File::Spec->catfile( $dist, $file ), "MANIFEST entry exists: $file" );
}

my $cargo = File::Spec->catfile( $dist, '..', 'Cargo.toml' );
if ( -f $cargo ) {
    open my $cargo_fh, '<', $cargo or croak "Cannot open Cargo.toml: $!";
    my $version;
    while ( my $line = <$cargo_fh> ) {
        if ( $line =~ /\A version \s* = \s* " ([^"]+) " /xms ) {
            $version = $1;
            last;
        }
    }
    close $cargo_fh or croak "Cannot close Cargo.toml: $!";
    ok( defined $version, 'Cargo.toml declares a version' );
    my $perl_version = $Math::RiceMath::Conjunction::VERSION;
    $perl_version =~ s/\Av//xms;
    is( $perl_version, $version, 'Perl and Cargo versions match' );
}
is( scalar @Math::RiceMath::Conjunction::EXPORT_OK, 60, 'Parts 2 and 3 export sixty functions' );

done_testing;

1;
