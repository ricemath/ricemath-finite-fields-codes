package main;
use strict;
use warnings;
use Test2::V0;
use List::Util qw(sum);
use FindBin    qw($Bin);
use File::Spec;
use lib File::Spec->catdir( $Bin, "lib" );
use Fixture qw(read_fixture);
use Math::RiceMath::FiniteFieldsCodes;

sub invoke {
    my ( $name, @args ) = @_;
    my $call = Math::RiceMath::FiniteFieldsCodes->can($name);
    if ( $name =~ m{\A first_}xms ) {
        my @out = (99) x 70;
        my $len = $call->( @args, \@out );
        is( $len, $args[1] + 1, "$name length" );
        ok( !grep( { $_ != 0 } @out[ $len .. $#out ] ), "$name clears tail" );
        return "out=[" . join( ",", @out[ 0 .. $len - 1 ] ) . "]";
    }
    my $v = $call->(@args);
    return join ";", map { "$_=" . $v->$_ } qw(codeword message errors)
        if $name =~ m{decode \z}xms;
    $v = $v ? "true" : "false" if $name =~ m{\A is_}xms;
    return "value=$v";
}
my %counts;
for my $file (qw(fixtures/values.tsv data/ext_minpoly.tsv data/poly_counts.tsv)) {
    for my $row ( @{ read_fixture( File::Spec->catfile( $Bin, "..", "..", "tests", $file ) ) } ) {
        my ($name) = $row->{function} =~ m{\A (?:hamming|irreducible)::(\w+) \z}xms;
        next if !defined $name;
        my @args;
        for my $pair ( split m{;}xms, $row->{args} ) {
            my ( $k, $v ) = split m{=}xms, $pair, 2;
            $v = [ split m{,}xms, substr( $v, 1, length($v) - 2 ) ] if $v =~ m{\A \[}xms;
            $v = Math::RiceMath::FiniteFieldsCodes::Fp->new($v)     if $k eq "p";
            push @args, $v;
        }
        my $got;
        my $err   = dies { $got = invoke( $name, @args ) };
        my $error = $err ? $err->kind . ( $err->can("name") ? ":" . $err->name : "" ) : "-";
        is( $error . "|" . ( $got // "-" ), "$row->{error}|$row->{out}", "$name $row->{case}" );
        isa_ok( $err,
            [ "Math::RiceMath::FiniteFieldsCodes::Error::" . ( split m{:}xms, $row->{error} )[0] ] )
            if $err;
        $counts{$name}++;
    }
}
is( scalar keys %counts,   12,  "all functions replayed" );
is( sum( values %counts ), 575, "all fixture rows replayed" );
my $f = Math::RiceMath::FiniteFieldsCodes::Fp->new(2);
for my $name (qw(first_irreducible first_primitive)) {
    my @out = (7) x 3;
    my $err = dies { Math::RiceMath::FiniteFieldsCodes->can($name)->( $f, 3, \@out ) };
    isa_ok( $err, ["Math::RiceMath::FiniteFieldsCodes::Error::BufferTooSmall"] );
    is( \@out, [ (7) x 3 ], "$name preserves short output" );
}
done_testing();
1;
