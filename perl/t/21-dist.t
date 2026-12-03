package main;

use strict;
use warnings;
use Carp qw(croak);
use Config;
use Cwd        qw(getcwd);
use File::Copy qw(copy);
use File::Path qw(make_path);
use File::Spec;
use File::Temp qw(tempdir);
use FindBin    qw($Bin);
require Test2::V0;

my $make       = $Config{make} || 'make';
my @candidates = map { File::Spec->catfile( $_, $make ) } File::Spec->path;
Test2::V0::skip_all('make is missing; distribution checks require make')
    if !-x $make && !grep { -x $_ && !-d $_ } @candidates;
my $dist = File::Spec->rel2abs( File::Spec->catdir( $Bin, '..' ) );
open my $manifest, '<', File::Spec->catfile( $dist, 'MANIFEST' )
    or croak "Cannot open MANIFEST: $!";
my @entries = <$manifest>;
close $manifest or croak "Cannot close MANIFEST: $!";
chomp @entries;

for my $required ( 'examples/example.pl', 't/20-docs.t', 't/21-dist.t' ) {
    Test2::V0::ok( scalar( grep { $_ eq $required } @entries ), "MANIFEST includes $required" );
}
my $temporary = tempdir( CLEANUP => 1, TMPDIR => 1 );
for my $entry (@entries) {
    my ( $volume, $directory, undef ) = File::Spec->splitpath($entry);
    make_path( File::Spec->catpath( $volume, File::Spec->catdir( $temporary, $directory ), q{} ) );
    copy( File::Spec->catfile( $dist, $entry ), File::Spec->catfile( $temporary, $entry ) )
        or croak "Cannot copy $entry: $!";
}
my $original = getcwd();
chdir $temporary or croak "Cannot enter temporary distribution: $!";
for my $command ( [ $^X, 'Makefile.PL' ], [ $make, 'distcheck' ], [ $make, 'dist' ] ) {
    open my $run, '-|', @{$command} or croak "Cannot run @{$command}: $!";
    my $output  = do { local $/ = undef; <$run> };
    my $success = close $run;
    Test2::V0::ok( $success, "@{$command} succeeds in temporary copy" );
    Test2::V0::diag($output) if !$success;
}
my @archives = glob '*.tar.gz';
Test2::V0::is( scalar @archives, 1, 'One distribution tarball was built' );
Test2::V0::ok( -s $archives[0], 'Distribution tarball is nonempty' ) if @archives;
chdir $original or croak "Cannot restore working directory: $!";
Test2::V0::done_testing();

1;
