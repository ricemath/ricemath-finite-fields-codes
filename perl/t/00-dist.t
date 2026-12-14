package main;

use strict;
use warnings;

use Carp qw(croak);

# Runtime loading keeps syntax checks available without the optional test dependency.
require Test2::V0;
use File::Find qw(find);
use File::Spec;
use FindBin qw($Bin);
use version ();

my $dist          = File::Spec->catdir( $Bin, '..' );
my $manifest_path = File::Spec->catfile( $dist, 'MANIFEST' );
open my $manifest_handle, '<', $manifest_path or croak "Cannot open $manifest_path: $!";
my @manifest = <$manifest_handle>;
close $manifest_handle or croak "Cannot close $manifest_path: $!";
chomp @manifest;

my @files;
find(
    {   no_chdir => 1,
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
Test2::V0::is(
    [ sort @manifest ],
    [ sort @files ],
    'MANIFEST lists every distribution file exactly once'
);
for my $entry (@manifest) {
    Test2::V0::ok( -f File::Spec->catfile( $dist, $entry ), "Manifest entry exists: $entry" );
}

require Math::RiceMath::FiniteFieldsCodes;
Test2::V0::pass('The module loads');
Test2::V0::ok( version::is_strict($Math::RiceMath::FiniteFieldsCodes::VERSION),
    'Distribution version is strict' );
Test2::V0::is( $Math::RiceMath::FiniteFieldsCodes::VERSION, 'v0.1.1', 'Release version' );

my $cargo_path = File::Spec->catfile( $dist, '..', 'Cargo.toml' );
open my $cargo_handle, '<', $cargo_path or croak "Cannot open $cargo_path: $!";
my ($cargo_version) = map { /\A version \s* = \s* " ([^"]+) " /xms ? $1 : () } <$cargo_handle>;
close $cargo_handle or croak "Cannot close $cargo_path: $!";
Test2::V0::is( $Math::RiceMath::FiniteFieldsCodes::VERSION,
    $cargo_version, 'Version matches Cargo.toml' );

Test2::V0::done_testing();

1;
