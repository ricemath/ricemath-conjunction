package main;
use strict;
use warnings;
use Test2::V0;
use Carp qw(croak);
use Config;
use Cwd                qw(getcwd);
use ExtUtils::Manifest qw(maniread);
use File::Copy         qw(copy);
use File::Path         qw(make_path);
use File::Spec;
use File::Temp qw(tempdir);
use FindBin    qw($Bin);
use IPC::Open3 qw(open3);
use Symbol     qw(gensym);

plan skip_all => 'repository checkout required'
    if !-e File::Spec->catfile( $Bin, '..', '..', '.git' );

my $make         = $Config{make} || 'make';
my @dirs         = File::Spec->path();
my ($executable) = grep { -f $_ && -x $_ }
    map { File::Spec->catfile( $_, $make ) } @dirs;
$executable = $make if File::Spec->file_name_is_absolute($make) && -x $make;
plan skip_all => 'make is not installed' if !$executable;

my $dist     = File::Spec->rel2abs( File::Spec->catdir( $Bin, '..' ) );
my $manifest = maniread( File::Spec->catfile( $dist, 'MANIFEST' ) );

# Given the distribution manifest, When packaging, Then the example and checks ship.
for my $file (qw(examples/example.pl t/20-docs.t t/21-dist.t)) {
    ok( exists $manifest->{$file}, "MANIFEST includes $file" );
}

# Given the checkout, When building a tarball, Then all writes stay in a temporary copy.
my $temp = tempdir( TMPDIR => 1, CLEANUP => 1 );
for my $file ( sort keys %{$manifest} ) {
    my $target = File::Spec->catfile( $temp, $file );
    my ( $volume, $directory ) = File::Spec->splitpath($target);
    make_path( File::Spec->catpath( $volume, $directory, q{} ) );
    copy( File::Spec->catfile( $dist, $file ), $target ) or croak "Cannot copy $file: $!";
}
my $original = getcwd();
chdir $temp or croak "Cannot enter temporary distribution: $!";
for my $command ( [ $^X, 'Makefile.PL' ], [ $executable, 'distcheck' ], [ $executable, 'dist' ] ) {
    my $output = gensym;
    my $pid    = open3( my $input, $output, $output, @{$command} );
    close $input or croak "Cannot close command input: $!";
    my $text = do { local $/ = undef; <$output> };
    close $output or croak "Cannot close command output: $!";
    waitpid $pid, 0;
    my $status = $?;
    is( $status, 0, join q{ }, @{$command} ) or diag($text);
    unlike(
        $text,
        qr/(?:Not[ ]in[ ]MANIFEST:|No[ ]such[ ]file:)/xms,
        'distribution has no missing or unlisted files'
    );
}
my @archives = glob 'Math-RiceMath-Conjunction-*.tar.gz';
is( \@archives, ['Math-RiceMath-Conjunction-v0.1.1.tar.gz'], 'release tarball name' );
chdir $original or croak "Cannot restore working directory: $!";
done_testing;
1;
