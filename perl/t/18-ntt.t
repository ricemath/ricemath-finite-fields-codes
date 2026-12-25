package main;
use strict;
use warnings;
use Test2::V0;
use FindBin qw($Bin);
use File::Spec;
use lib File::Spec->catdir( $Bin, "lib" );
use Fixture qw(read_fixture);
use Math::RiceMath::FiniteFieldsCodes;
use Math::RiceMath::FiniteFieldsCodes::Ntt qw(ntt intt convolve_mod ntt_root convolve_cyclic_mod);

my $fixture = File::Spec->catfile( $Bin, '..', '..', 'tests', 'data', 'ntt.tsv' );
plan( skip_all => 'repository checkout required' ) if !-f $fixture;

sub list_text {
    my @items = @_;
    return q{[} . join( q{,}, @items ) . q{]};
}

sub run_row {
    my ($row) = @_;
    my %arg;
    for my $pair ( split m{;}xms, $row->{args} ) {
        my ( $key, $value ) = split m{=}xms, $pair, 2;
        $value = [ split m{,}xms, substr( $value, 1, length($value) - 2 ) ]
            if $value =~ m{\A \[}xms;
        $arg{$key} = $value;
    }
    my $f = Math::RiceMath::FiniteFieldsCodes::Fp->new( $arg{p} );
    if ( $row->{function} eq 'ntt::convolve_mod' ) {
        my ( @out, @scratch ) = ( (0) x 1024 );
        @scratch = @out;
        my $len = convolve_mod( $f, $arg{a}, $arg{b}, \@out, \@scratch );
        return 'out=' . list_text( @out[ 0 .. $len - 1 ] );
    }
    my $data = $arg{data};
    ( $row->{function} eq 'ntt::ntt' ? \&ntt : \&intt )->( $f, $data, $arg{root} );
    return 'out=' . list_text( @{$data} );
}

my $count = 0;
for my $row ( grep { $_->{function} =~ m{\Antt::}xms } @{ read_fixture($fixture) } ) {
    my $got;
    my $err   = dies { $got = run_row($row) };
    my $error = $err ? $err->kind . ( $err->can('name') ? ':' . $err->name : q{} ) : '-';
    is( $error . '|' . ( $got // '-' ),
        "$row->{error}|$row->{out}",
        "$row->{function} $row->{case}"
    );
    $count++;
}
is( $count, 213, 'all fixture rows' );

# Given values near 2**32, the round trip is exact, and a float or a value at p is an error.
my $big  = Math::RiceMath::FiniteFieldsCodes::Fp->new(2_013_265_921);
my $root = 2_013_265_921 - 1;                                           # order 2
my @d    = ( 2_013_265_920, 2_013_265_919 );
ntt( $big, \@d, $root );
intt( $big, \@d, $root );
is( \@d, [ 2_013_265_920, 2_013_265_919 ], 'exact round trip' );
isa_ok(
    dies { ntt( $big, [ 1e20, 0 ], $root ) },
    ['Math::RiceMath::FiniteFieldsCodes::Error::InvalidInput'],
    'float rejected'
);
isa_ok(
    dies { ntt( $big, [ 2_013_265_921, 0 ], $root ) },
    ['Math::RiceMath::FiniteFieldsCodes::Error::InvalidInput'],
    'value at p rejected'
);

# ntt_root gives a primitive root that ntt accepts; the cyclic convolution wraps the linear one.
my $f17   = Math::RiceMath::FiniteFieldsCodes::Fp->new(17);
my $r4    = ntt_root( $f17, 4 );
my @probe = ( 1, 0, 0, 0 );
ok( lives { ntt( $f17, \@probe, $r4 ) }, 'ntt_root result is accepted by ntt' );
my @lin   = (0) x 8;
my @cyc   = (0) x 4;
my @scr   = (0) x 8;
my @xa    = ( 1, 2, 3, 4 );
my @xb    = ( 5, 6, 7, 8 );
my $n_lin = convolve_mod( $f17, \@xa, \@xb, \@lin, \@scr );
my $n_cyc = convolve_cyclic_mod( $f17, \@xa, \@xb, \@cyc, \@scr );
is( $n_cyc, 4, 'cyclic length' );
my @wrap = (0) x 4;
$wrap[ $_ % 4 ] = ( $wrap[ $_ % 4 ] + $lin[$_] ) % 17 for 0 .. $n_lin - 1;
is( [ @cyc[ 0 .. 3 ] ], \@wrap, 'cyclic equals wrapped linear convolution' );
isa_ok(
    dies { ntt_root( $f17, 3 ) },
    ['Math::RiceMath::FiniteFieldsCodes::Error::InvalidInput'],
    'bad n'
);
isa_ok(
    dies { convolve_cyclic_mod( $f17, [ 1, 2 ], [1], \@cyc, \@scr ) },
    ['Math::RiceMath::FiniteFieldsCodes::Error::InvalidInput'],
    'length mismatch'
);
isa_ok(
    dies { convolve_cyclic_mod( $f17, [ 1, 2 ], [ 1, 2 ], [], \@scr ) },
    ['Math::RiceMath::FiniteFieldsCodes::Error::BufferTooSmall'],
    'small out'
);
done_testing();
1;
