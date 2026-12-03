use strict;
use warnings;

use Test2::V0;
use File::Find qw(find);
use File::Spec;
use FindBin qw($Bin);
use Math::RiceMath::Conjunction ();

my $dist = File::Spec->catdir( $Bin, '..' );
my @files;
find(
    {
        no_chdir => 1,
        wanted   => sub {
            return if !-f $File::Find::name;
            push @files, File::Spec->abs2rel( $File::Find::name, $dist );
        },
    },
    $dist
);

open my $manifest_fh, '<', File::Spec->catfile( $dist, 'MANIFEST' )
    or die "Cannot open MANIFEST: $!";
my @manifest = <$manifest_fh>;
close $manifest_fh or die "Cannot close MANIFEST: $!";
chomp @manifest;
is( [ sort @files ], [ sort @manifest ], 'MANIFEST lists exactly the distribution files' );
for my $file (@manifest) {
    ok( -f File::Spec->catfile( $dist, $file ), "MANIFEST entry exists: $file" );
}

open my $cargo_fh, '<', File::Spec->catfile( $dist, '..', 'Cargo.toml' )
    or die "Cannot open Cargo.toml: $!";
my $version;
while ( my $line = <$cargo_fh> ) {
    if ( $line =~ /\A version \s* = \s* " ([^"]+) " /xms ) {
        $version = $1;
        last;
    }
}
close $cargo_fh or die "Cannot close Cargo.toml: $!";
ok( defined $version, 'Cargo.toml declares a version' );
is( $Math::RiceMath::Conjunction::VERSION, $version, 'Perl and Cargo versions match' );
is( \@Math::RiceMath::Conjunction::EXPORT_OK, [], 'Scaffold exports no functions' );

done_testing;
