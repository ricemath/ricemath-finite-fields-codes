package main;
use strict;
use warnings;
use Carp qw(croak);
require Test2::V0;
use FindBin qw($Bin);
use File::Spec;
use lib File::Spec->catdir( $Bin, "lib" );
use Fixture qw(read_fixture);
use Math::RiceMath::FiniteFieldsCodes;
use Math::RiceMath::FiniteFieldsCodes::Poly ();
use Math::RiceMath::FiniteFieldsCodes::Bch  ();
sub list_text { my ( $a, $len ) = @_; return q{[} . join( q{,}, @{$a}[ 0 .. $len - 1 ] ) . q{]} }

sub invoke {
    my ( $module, $name, @args ) = @_;
    my ( @out,    @q,    @r )    = ( (9) x 133 );
    @q = @r = @out;
    my $call = "Math::RiceMath::FiniteFieldsCodes::$module"->can($name);
    croak "missing $module function $name" if !$call;
    return "value=" . ( $call->(@args) // "none" ) if $name eq "degree" || $name eq "eval";
    if ( $name eq "div_rem" ) {
        my ( $lq, $lr ) = $call->( @args, \@q, \@r );
        return "q=" . list_text( \@q, $lq ) . ";r=" . list_text( \@r, $lr );
    }
    if ( $name eq "qr_generators" ) {
        my ( $g1, $g2 ) = $call->(@args);
        return "g1=$g1;g2=$g2";
    }
    return "value=" . $call->(@args) if $module eq "Bch" && $name ne "bch_syndromes";
    my $len = $call->( @args, \@out );
    $len = 2 * $args[2] if $name eq "bch_syndromes";
    Test2::V0::ok( !grep( { $_ != 0 } @out[ $len .. $#out ] ), "$name clears tail" );
    return "out=" . list_text( \@out, $len );
}
my %counts;
for my $file ( "fixtures/values.tsv",
    map {"data/$_.tsv"} qw(ext_minpoly poly_counts qr_codes rm1_ml rs_erasures) )
{
    for my $row ( @{ read_fixture( File::Spec->catfile( $Bin, "..", "..", "tests", $file ) ) } ) {
        my ( $part, $name ) = $row->{function} =~ m{\A (poly|bch)::(\w+) \z}xms;
        next if !defined $part;
        my $module = $part eq "poly" ? "Poly" : "Bch";
        my @args;
        for my $pair ( split m{;}xms, $row->{args} ) {
            my ( $key, $value ) = split m{=}xms, $pair, 2;
            $value = [ split m{,}xms, substr( $value, 1, length($value) - 2 ) ]
                if $value =~ m{\A \[}xms;
            $value = Math::RiceMath::FiniteFieldsCodes::Fp->new($value) if $key eq "p";
            push @args, $value;
        }
        my $got   = eval { invoke( $module, $name, @args ) };
        my $err   = $@;
        my $label = "$row->{function}: $row->{case}";
        if ( $row->{error} eq "-" ) {
            Test2::V0::is( $err, q{},         "$label succeeds" );
            Test2::V0::is( $got, $row->{out}, $label );
        }
        else {
            my ( $kind, $field ) = split m{:}xms, $row->{error}, 2;
            Test2::V0::isa_ok( $err, ["Math::RiceMath::FiniteFieldsCodes::Error::$kind"], $label );
            Test2::V0::is( $err->name, $field, "$label field" ) if defined $field && ref $err;
        }
        $counts{$name}++;
    }
}
Test2::V0::is(
    [ sort values %counts ],
    [ sort ( 6, 52, 52, 50, 52, 51, 51, 45, 52, 51, 50, 51, 252, 26, 26, 58, 214, 10, 31 ) ],
    "all 1180 rows, all 19 functions"
);
my $f = Math::RiceMath::FiniteFieldsCodes::Fp->new(5);
for my $name (qw(add sub mul gcd rem div_rem scale monic eval derivative mul_mod pow_mod)) {
    my %extra = (
        scale      => [1],
        eval       => [1],
        derivative => [],
        monic      => [],
        pow_mod    => [ 0,   [ 1, 1 ] ],
        mul_mod    => [ [1], [ 1, 1 ] ]
    );
    my @args = ( $f, [ (1) x 66 ], @{ $extra{$name} // [ [1] ] } );
    my $err  = eval { invoke( "Poly", $name, @args ); 1 } ? undef : $@;
    Test2::V0::isa_ok(
        $err,
        ["Math::RiceMath::FiniteFieldsCodes::Error::InvalidInput"],
        "$name degree boundary"
    );
}
Test2::V0::is( invoke( "Poly", "degree", [ 0, 0 ] ), "value=none", "zero degree" );
for my $name (qw(bch_generator bch_dimension bch_encode bch_syndromes)) {
    my $err = eval { invoke( "Bch", $name, 1, 0, 0, 0 ); 1 } ? undef : $@;
    Test2::V0::isa_ok(
        $err,
        ["Math::RiceMath::FiniteFieldsCodes::Error::InvalidInput"],
        "$name m boundary"
    );
}
my $qrerr = eval { invoke( "Bch", "qr_generators", 63 ); 1 } ? undef : $@;
Test2::V0::isa_ok( $qrerr, ["Math::RiceMath::FiniteFieldsCodes::Error::InvalidInput"],
    "QR composite" );
Test2::V0::is(
    invoke( "Bch", "cyclic_encode", 63, ( 1 << 63 ) - 1, 1 ),
    "value=" . ( ( 1 << 63 ) - 1 ),
    "63-bit cyclic code"
);
Test2::V0::done_testing();
1;
