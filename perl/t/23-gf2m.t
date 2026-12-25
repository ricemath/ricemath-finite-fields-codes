package main;
## no critic (Modules::ProhibitExcessMainComplexity, ControlStructures::ProhibitCascadingIfElse) -- table-driven replay
use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use FindBin qw($Bin);
use File::Spec;
use Math::RiceMath::FiniteFieldsCodes;
my $api  = 'Math::RiceMath::FiniteFieldsCodes';
my $root = File::Spec->catdir( $Bin, '..', '..' );

sub slurp {
    my ($path) = @_;
    open my $handle, '<', $path or croak "Cannot open $path: $!";
    my @lines = <$handle>;
    close $handle or croak "Cannot close $path: $!";
    chomp @lines;
    return @lines;
}

sub list { my ($t) = @_; return $t eq q{-} ? [] : [ split /,/xms, $t ] }

my $call = sub { my ( $name, @a ) = @_; return $api->can($name)->(@a) };

# The rows of tests/data/rs_gf2m.tsv, read in place; every result is compared exactly.
my $file = File::Spec->catfile( $root, 'tests', 'data', 'rs_gf2m.tsv' );
skip_all('repository checkout required') if !-f $file;
my $rows = 0;
for my $line ( slurp($file) ) {
    next if $line =~ m{\A(?:\#|kind)}xms;
    my ( $kind, $m, $poly, $fr, $n, $k, $x, $y, $want ) = split /\t/xms, $line;
    my $byte = $m == 8;
    $rows++;
    if ( $kind eq 'mul' ) {
        is( $call->( 'gf2m_mul', $m, $poly, $x, $y ), $want, $line );
        is( $call->( 'gf2m_add', $m, $poly, $x, $y ), ( $x + 0 ) ^ ( $y + 0 ), $line );
        my ( @exp, @log );
        @exp = (0) x ( ( 1 << $m ) - 1 );
        @log = (0) x ( 1 << $m );
        $call->( 'gf2m_fill_tables', $m, $poly, \@exp, \@log );
        is( $call->( 'gf2m_mul_tables', $m, $poly, \@exp, \@log, $x, $y ), $want, $line );
    }
    elsif ( $kind eq 'inv' ) { is( $call->( 'gf2m_inv', $m, $poly, $x ), $want, $line ) }
    elsif ( $kind eq 'pow' ) { is( $call->( 'gf2m_pow', $m, $poly, $x, $y ), $want, $line ) }
    elsif ( $kind eq 'prim' ) {
        my $got = eval { $call->( 'gf2m_mul', $m, $poly, 1, 1 ); 1 } ? 1 : 0;
        is( $got, $want, $line );
    }
    elsif ( $kind eq 'gen' ) {
        my @out = (0) x 300;
        my $len = $call->( 'rs2m_generator', $m, $poly, $n - $k, $fr, \@out );
        is( [ @out[ 0 .. $len - 1 ] ], list($want), $line );
    }
    elsif ( $kind eq 'enc' || $kind eq 'syn' ) {
        my $long = $kind eq 'enc' ? 'rs2m_encode' : 'rs2m_syndromes';
        for my $name ( $byte ? ( $long, $long . '_bytes' ) : ($long) ) {
            my @out = (0) x 300;
            $call->( $name, $m, $poly, $n, $k, $fr, list($x), \@out );
            my $count = @{ list($want) };
            is( [ @out[ 0 .. $count - 1 ] ], list($want), "$name $line" );
        }
    }
    elsif ( $kind eq 'dec' ) {
        for my $name ( $byte ? ( 'rs2m_decode', 'rs2m_decode_bytes' ) : ('rs2m_decode') ) {
            my @out = (0) x $n;
            my $ok
                = eval { $call->( $name, $m, $poly, $n, $k, $fr, list($x), list($y), \@out ); 1 };
            if ( $want eq 'FAIL' ) {
                isa_ok( $@, ["${api}::Error::DecodingFailure"], "$name $line" );
            }
            else { is( \@out, list($want), "$name $line" ) }
        }
    }
    else { fail("unknown kind $kind") }
}
ok( $rows > 1000, "replayed $rows rows" );

# Invalid input: the error classes of the other Perl functions.
my @out = (0) x 20;
my $err = sub {
    my ( $class, $name, @args ) = @_;
    my $ok = eval { $call->( $name, @args ); 1 };
    isa_ok( $@, ["${api}::Error::$class"],
        "$name @{[ join ',', map { ref $_ ? 'ref' : $_ } @args ]}" );
    return;
};
$err->( 'NoInverse',      'gf2m_inv',             4, 19, 0 );
$err->( 'InvalidInput',   'gf2m_add',             1, 19, 1,        1 );
$err->( 'InvalidInput',   'gf2m_add',             4, 19, 16,       1 );
$err->( 'InvalidInput',   'gf2m_mul',             4, 21, 1,        1 );
$err->( 'BufferTooSmall', 'gf2m_fill_tables',     4, 19, [],       [] );
$err->( 'InvalidInput',   'gf2m_mul_tables',      4, 19, [ 1, 2 ], [ 1, 2 ], 1, 1 );
$err->( 'InvalidInput',   'rs2m_generator',       4, 19, 15,       0,        \@out );
$err->( 'InvalidInput',   'rs2m_encode',          4, 19, 15,       11, 0, [ 1, 2, 3 ],  \@out );
$err->( 'InvalidInput',   'rs2m_syndromes',       4, 19, 11,       15, 0, [ (0) x 11 ], \@out );
$err->( 'InvalidInput',   'rs2m_decode',          4, 19, 15, 11, 0, [ (0) x 15 ], [99],     \@out );
$err->( 'InvalidInput',   'rs2m_decode',          4, 19, 15, 11, 0, [ (0) x 15 ], [ 1, 1 ], \@out );
$err->( 'InvalidInput',   'rs2m_encode_bytes',    4, 19, 15, 11, 0, [ (0) x 11 ], \@out );
$err->( 'InvalidInput',   'rs2m_syndromes_bytes', 4, 19, 15, 11, 0, [ (0) x 15 ], \@out );
$err->( 'InvalidInput',   'rs2m_decode_bytes',    4, 19, 15, 11, 0, [ (0) x 15 ], [], \@out );
$err->( 'BufferTooSmall', 'rs2m_encode',          4, 19, 15, 11, 0, [ (0) x 11 ], [] );

# Coverage: every function of the C header is in Perl, or is named here with a reason.
my $header = File::Spec->catfile( $root, 'capi', 'include', 'ricemath_finitefieldscodes.h' );
my %reason = (
    version         => 'the Perl dist has $VERSION',
    error_kind      => 'Perl errors are objects with kind()',
    error_kind_name => 'Perl errors are objects with kind()',
);
my %have = map { $_ => 1 } @Math::RiceMath::FiniteFieldsCodes::EXPORT_OK;

# The polynomial functions are in Perl as Poly::degree, Poly::add and so on (no poly_ prefix).
$have{ 'poly_' . $_ } = 1 for @Math::RiceMath::FiniteFieldsCodes::Poly::EXPORT_OK;
my %seen;
my @missing = grep { !$seen{$_}++ && !$have{$_} && !$reason{$_} }
    map { m{rm_finitefieldscodes_(\w+)\(}xms ? $1 : () } slurp($header);
is( \@missing, [], 'each C function is in Perl or has a reason' );
done_testing;
1;
