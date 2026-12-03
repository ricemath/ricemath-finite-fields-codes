package main;
use strict;
use warnings;
use Test2::V0;
use FindBin qw($Bin);
use File::Spec;
use lib File::Spec->catdir( $Bin, 'lib' );
use Fixture qw(read_fixture);
use Math::RiceMath::FiniteFieldsCodes;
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
my %counts;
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
    }
}
is( scalar keys %counts, 11, 'all eleven APIs replayed' );
my $total = 0;
$total += $_ for values %counts;
is( $total, 634, 'all fixture rows replayed' );

# Given invalid Rust boundaries, when each API runs, then its error class and field agree.
my $f = Math::RiceMath::FiniteFieldsCodes::Fp->new(7);
for my $case (
    [ rm_dimension    => [ 9, 0 ],                         'InvalidInput',   'm' ],
    [ rm_generator    => [ 1, 3, [] ],                     'BufferTooSmall', 'rows' ],
    [ rm_encode       => [ 0, 2, 2 ],                      'InvalidInput',   'message' ],
    [ rm_decode       => [ 0, 2, 16 ],                     'InvalidInput',   'word' ],
    [ rm1_decode_ml   => [ 0, 0 ],                         'InvalidInput',   'm' ],
    [ rm1_decode_soft => [ 1, [] ],                        'InvalidInput',   'soft' ],
    [ rs_generator    => [ $f, 1, 2, 3, [] ],              'InvalidInput',   'n' ],
    [ rs_encode       => [ $f, 6, 2, 3, [ 1, 7 ], [] ],    'InvalidInput',   'message' ],
    [ rs_syndromes    => [ $f, 6, 2, 3, [ (0) x 6 ], [] ], 'BufferTooSmall', 'out' ],
    [ rs_decode       => [ $f, 6, 2, 3, [ (0) x 5 ], [] ], 'InvalidInput',   'word' ],
    [   rs_decode_erasures => [ $f, 6, 2, 3, [ (0) x 6 ], [ 0, 0 ], [ (0) x 6 ] ],
        'InvalidInput', 'erasures'
    ]
    )
{
    my ( $name, $args, $kind, $field ) = @{$case};
    my $err = dies { $api->can($name)->( @{$args} ) };
    isa_ok( $err, ["${api}::Error::$kind"] );
    is( $err->name, $field, "$name validation order" );
}

# Given all 64 message bits, encoding and majority decoding preserve every digit.
my $word = $api->can('rm_encode')->( 6, 6, 1 );
is( "$word", '18446744073709551615', 'full-width word' );
is( $api->can('rm_decode')->( 6, 6, $api->can('rm_encode')->( 6, 6, '18446744073709551615' ) )
        ->message,
    '18446744073709551615',
    'full-width message'
);

# Given a prime near u32::MAX, exact modular products survive erasure correction.
my $large = Math::RiceMath::FiniteFieldsCodes::Fp->new(4_294_967_291);
my @sent  = (99) x 4;
$api->can('rs_encode')->( $large, 2, 1, $large->modulus - 1, [ $large->modulus - 1 ], \@sent );
my @received = @sent[ 0, 1 ];
$received[0] = ( $received[0] + 1 ) % $large->modulus;
my @corrected = (99) x 4;
is( $api->can('rs_decode_erasures')
        ->( $large, 2, 1, $large->modulus - 1, \@received, [0], \@corrected ),
    1,
    'large field changed symbol'
);
is( \@corrected, \@sent, 'large field exact codeword and cleared tail' );
done_testing();
1;
