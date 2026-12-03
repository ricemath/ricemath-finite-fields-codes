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
for my $case (
    [ rm_dimension    => 'r=9;m=0',                                       'InvalidInput:m' ],
    [ rm_generator    => 'r=1;m=3;room=0',                                'BufferTooSmall:rows' ],
    [ rm_encode       => 'r=0;m=2;message=2',                             'InvalidInput:message' ],
    [ rm_decode       => 'r=0;m=2;word=16',                               'InvalidInput:word' ],
    [ rm1_decode_ml   => 'm=0;word=0',                                    'InvalidInput:m' ],
    [ rm1_decode_soft => 'm=1;soft=[]',                                   'InvalidInput:soft' ],
    [ rs_generator    => 'p=7;n=1;k=2;alpha=3;room=0',                    'InvalidInput:n' ],
    [ rs_encode       => 'p=7;n=6;k=2;alpha=3;message=[1,7];room=0',      'InvalidInput:message' ],
    [ rs_syndromes    => 'p=7;n=6;k=2;alpha=3;word=[0,0,0,0,0,0];room=0', 'BufferTooSmall:out' ],
    [ rs_decode       => 'p=7;n=6;k=2;alpha=3;word=[0,0,0,0,0];room=0',   'InvalidInput:word' ],
    [   rs_decode_erasures => 'p=7;n=6;k=2;alpha=3;word=[0,0,0,0,0,0];erasures=[0,0]',
        'InvalidInput:erasures'
    ]
    )
{
    my ( $name, $args, $error ) = @{$case};
    my $err = dies { invoke( $name, $args ) };
    my ( $kind, $field ) = split m{:}xms, $error;
    isa_ok( $err, ["${api}::Error::$kind"] );
    is( $err->name, $field, "$name validation order" );
}

# Given all 64 message bits, encoding and majority decoding preserve every digit.
my $full   = '18446744073709551615';
my $encode = $api->can('rm_encode');
is( q{} . $encode->( 6, 6, 1 ), $full, 'full-width word' );
is( $api->can('rm_decode')->( 6, 6, $encode->( 6, 6, $full ) )->message,
    $full, 'full-width message' );

# Given a prime near u32::MAX, exact modular products survive erasure correction.
my $large = Math::RiceMath::FiniteFieldsCodes::Fp->new(4_294_967_291);
my @sent  = (99) x 4;
$api->can('rs_encode')->( $large, 2, 1, $large->modulus - 1, [ $large->modulus - 1 ], \@sent );
my @received = @sent[ 0, 1 ];
$received[0] = ( $received[0] + 1 ) % $large->modulus;
my @corrected = (99) x 4;
my $decode    = $api->can('rs_decode_erasures');
is( $decode->( $large, 2, 1, $large->modulus - 1, \@received, [0], \@corrected ),
    1, 'large field changed symbol' );
is( \@corrected, \@sent, 'large field exact codeword and cleared tail' );
done_testing();
1;
