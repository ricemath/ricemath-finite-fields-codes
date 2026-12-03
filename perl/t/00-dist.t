use strict;
use warnings;

use Test2::V0;
use File::Find qw(find);
use File::Spec;
use FindBin qw($Bin);

my $dist = File::Spec->catdir( $Bin, '..' );
my $manifest_path = File::Spec->catfile( $dist, 'MANIFEST' );
open my $manifest_handle, '<', $manifest_path or die "Cannot open $manifest_path: $!";
my @manifest = <$manifest_handle>;
close $manifest_handle or die "Cannot close $manifest_path: $!";
chomp @manifest;

my @files;
find(
    {
        no_chdir => 1,
        wanted   => sub {
            return if !-f $File::Find::name;
            my $relative = File::Spec->abs2rel( $File::Find::name, $dist );
            $relative =~ s{\\}{/}gxms;
            push @files, $relative;
            return;
        },
    },
    $dist
);
is( [ sort @manifest ], [ sort @files ], 'MANIFEST lists every distribution file exactly once' );
for my $entry (@manifest) {
    ok( -f File::Spec->catfile( $dist, $entry ), "Manifest entry exists: $entry" );
}

require Math::RiceMath::FiniteFieldsCodes;
pass('The module loads');

my $cargo_path = File::Spec->catfile( $dist, '..', 'Cargo.toml' );
open my $cargo_handle, '<', $cargo_path or die "Cannot open $cargo_path: $!";
my ($cargo_version) = map { /\A version \s* = \s* " ([^"]+) " /xms ? $1 : () } <$cargo_handle>;
close $cargo_handle or die "Cannot close $cargo_path: $!";
is( $Math::RiceMath::FiniteFieldsCodes::VERSION, $cargo_version, 'Version matches Cargo.toml' );

done_testing;
