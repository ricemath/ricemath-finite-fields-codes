package main;

use strict;
use warnings;
use Carp qw(croak);
use File::Spec;
use FindBin                           qw($Bin);
use Math::RiceMath::FiniteFieldsCodes ();
require Test2::V0;

sub read_text {
    my ($path) = @_;
    open my $handle, '<', $path or croak "Cannot open $path: $!";
    my $text = do { local $/ = undef; <$handle> };
    close $handle or croak "Cannot close $path: $!";
    return $text;
}

my $root     = File::Spec->catdir( $Bin, '..', '..' );
my $doc      = read_text( File::Spec->catfile( $root, 'docs', 'perl.md' ) );
my $example  = File::Spec->catfile( $Bin, '..', 'examples', 'example.pl' );
my ($source) = $doc =~ /```perl\n(.*?)```/xms;
Test2::V0::is( $source, read_text($example), 'Document Perl block equals example script' );
my $marker         = '<!-- expected output of perl/examples/example.pl -->';
my $marker_at      = index $doc, $marker;
my $output_section = $marker_at < 0 ? q{} : substr $doc, $marker_at + length $marker;
my ($expected)     = $output_section =~ /\A\s*```text\n(.*?)```/xms;
Test2::V0::ok( defined $expected, 'Expected output marker and text block exist' );
open my $run, '-|', $^X, '-I' . File::Spec->catdir( $Bin, '..', 'lib' ), $example
    or croak "Cannot run example: $!";
my $actual = do { local $/ = undef; <$run> };
Test2::V0::ok( close($run), 'Example exits successfully' );
Test2::V0::is( $actual, $expected, 'Example output equals document exactly' );
my @actual_lines   = split /\n/xms, $actual;
my @expected_lines = split /\n/xms, $expected // q{};

for my $i ( 0 .. $#expected_lines ) {
    Test2::V0::is( $actual_lines[$i], $expected_lines[$i], 'Example output line ' . ( $i + 1 ) );
}
for my $name (@Math::RiceMath::FiniteFieldsCodes::EXPORT_OK) {
    Test2::V0::like( $doc, qr/\b\Q$name\E\b/xms, "API documents $name" );
}
Test2::V0::done_testing();

1;
