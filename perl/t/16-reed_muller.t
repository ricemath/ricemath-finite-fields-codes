package main;
use strict;
use warnings;
use Test2::V0;
use FindBin qw($Bin);
use File::Spec;
use lib File::Spec->catdir( $Bin, 'lib' );
use Fixture                           qw(read_fixture);
use Math::RiceMath::FiniteFieldsCodes qw(rm_encode rm_decode rm1_decode_soft rs_encode rs_decode_erasures);
my $api = 'Math::RiceMath::FiniteFieldsCodes';

sub invoke {
    my ( $name, $text ) = @_;
    my ( @args, %params );
    for ( split m{;}xms, $text ) {
        my ( $key, $v ) = split m{=}xms, $_, 2;
        $params{$key} = $v;
        next if $key eq 'room';
        $v = [ split m{,}xms, substr( $v, 1, length($v) - 2 ) ] if $v =~ m{\A \[}xms;
        $v = Math::RiceMath::FiniteFieldsCodes::Fp->new($v)     if $key eq 'p';
        push @args, $v;
    }
    my @out    = (99) x ( $params{room} // 70 );
    my $buffer = $name =~ m{generator|\A rs_}xms;
    my $v      = $api->can($name)->( @args, $buffer ? \@out : () );
    if ($buffer) {
        my $len
            = $name eq 'rm_generator' || $name eq 'rs_generator' ? $v
            : $name eq 'rs_syndromes'                            ? $params{n} - $params{k}
            :                                                      $params{n};
        ok( !grep( { $_ != 0 } @out[ $len .. $#out ] ), "$name clears tail" );
        my $s = ( $name eq 'rm_generator' ? 'rows' : 'out' ) . '=['
            . join( ',', @out[ 0 .. $len - 1 ] ) . ']';
        return $s . ( $name =~ m{\A rs_decode}xms ? ";errors=$v" : '' );
    }
    return join ';', map { "$_=" . $v->$_ } qw(codeword message errors) if ref $v;
    return "value=$v";
}
my ( %counts, %edges );
for my $file (qw(fixtures/values.tsv data/rm1_ml.tsv data/rs_erasures.tsv)) {
    for my $row ( @{ read_fixture( File::Spec->catfile( $Bin, '..', '..', 'tests', $file ) ) } ) {
        my ($name) = $row->{function} =~ m{\A (?:reed_muller|reed_solomon|rs_decode)::(\w+) \z}xms;
        next if !defined $name;
        my $got;
        my $err   = dies { $got = invoke( $name, $row->{args} ) };
        my $error = $err ? $err->kind . ( $err->can('name') ? ':' . $err->name : '' ) : '-';
        is( "$error|" . ( $got // '-' ), "$row->{error}|$row->{out}", "$name $row->{case}" );
        isa_ok( $err, [ "${api}::Error::" . ( split m{:}xms, $row->{error} )[0] ] ) if $err;
        $counts{$name}++;
        $edges{$name}++ if $err;
    }
}
is( scalar keys %counts, 11, 'all eleven APIs replayed' );
my $total = 0;
$total += $_ for values %counts;
is( $total, 634, 'all fixture rows replayed' );

isa_ok( dies { rm1_decode_soft( 1, [] ) }, ["${api}::Error::InvalidInput"] );
$edges{rm1_decode_soft}++;
# Given boundary/error fixtures for each API, replay verifies the Rust error class and field.
is( scalar keys %edges, 11, 'all APIs have boundary/error coverage' );

# Given all 64 message bits, encoding and majority decoding preserve every digit.
my $full = '18446744073709551615';
is( q{} . rm_encode( 6, 6, 1 ),                           $full, 'full-width word' );
is( rm_decode( 6, 6, rm_encode( 6, 6, $full ) )->message, $full, 'full-width message' );

# Given a prime near u32::MAX, exact modular products survive erasure correction.
my $large = Math::RiceMath::FiniteFieldsCodes::Fp->new(4_294_967_291);
my @sent  = (99) x 4;
rs_encode( $large, 2, 1, $large->modulus - 1, [ $large->modulus - 1 ], \@sent );
my @received = @sent[ 0, 1 ];
$received[0] = ( $received[0] + 1 ) % $large->modulus;
my @corrected = (99) x 4;
is( rs_decode_erasures( $large, 2, 1, $large->modulus - 1, \@received, [0], \@corrected ),
    1, 'large field changed symbol' );
is( \@corrected, \@sent, 'large field exact codeword and cleared tail' );
done_testing();
1;
