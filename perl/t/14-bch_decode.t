package main;
use strict;
use warnings;
use Test2::V0;
use Carp       qw(croak);
use List::Util qw(sum);
use FindBin    qw($Bin);
use File::Spec;
use lib File::Spec->catdir( $Bin, 'lib' );
use Fixture qw(read_fixture);
use Math::RiceMath::FiniteFieldsCodes;

sub invoke {
    my ( $part, $name, @args ) = @_;
    if ( $part eq 'ext' ) {
        my $f = Math::RiceMath::FiniteFieldsCodes::ExtField->new( @args[ 0, 1 ] );
        return 'm=' . $f->degree if $name eq 'new';
        splice @args, 0, 2;
        return 'value=' . $f->$name(@args) if $name =~ m{\A (?:trace|norm|order) \z}xms;
        my @out = (99) x ( @args > 1 && !ref $args[-1] && $name eq 'min_poly' ? pop @args : 40 );
        my $len = $f->$name( @args, \@out );
        $len = $f->degree if $name ne 'min_poly';
        ok( !grep( { $_ != 0 } @out[ $len .. $#out ] ), "$name clears tail" );
        return 'out=[' . join( ',', @out[ 0 .. $len - 1 ] ) . ']';
    }
    my $call = Math::RiceMath::FiniteFieldsCodes->can($name);
    croak "missing $name" if !$call;
    my $v = $call->(@args);
    return "codeword=" . $v->codeword . ';message=' . $v->message . ';errors=' . $v->errors
        if $name eq 'bch_decode';
    return "value=$v";
}
my %counts;
for my $file ( 'fixtures/values.tsv',
    map {"data/$_.tsv"} qw(ext_minpoly poly_counts qr_codes rm1_ml rs_erasures) )
{
    for my $row ( @{ read_fixture( File::Spec->catfile( $Bin, '..', '..', 'tests', $file ) ) } ) {
        my ( $part, $name ) = $row->{function} =~ m{\A (ext|bounds|bch_decode)::(\w+) \z}xms;
        next if !defined $part;
        my @args;
        for my $pair ( split m{;}xms, $row->{args} ) {
            my ( $k, $v ) = split m{=}xms, $pair, 2;
            $v = [ split m{,}xms, substr( $v, 1, length($v) - 2 ) ] if $v =~ m{\A \[}xms;
            $v = Math::RiceMath::FiniteFieldsCodes::Fp->new($v)     if $k eq 'p';
            push @args, $v;
        }
        my $got;
        my $err = dies { $got = invoke( $part, $name, @args ) };
        my $error
            = $err
            ? ref($err)
                ? $err->kind . ( $err->can('name') ? ':' . $err->name : '' )
                : "$err"
            : '-';
        is( $error . '|' . ( $got // '-' ),
            "$row->{error}|$row->{out}",
            "$part $name $row->{case}"
        );
        $counts{"$part\::$name"}++;
    }
}
is( scalar keys %counts,   18,   'all module functions replayed' );
is( sum( values %counts ), 1086, 'all fixture rows replayed' );
for my $case (
    [ 'sphere_volume',           2, 1, 2 ],
    [ 'singleton_bound',         2, 0, 1 ],
    [ 'hamming_bound',           2, 5, 6 ],
    [ 'gilbert_varshamov_bound', 1, 7, 3 ],
    [ 'plotkin_bound',           0, 1 ],
    [ 'griesmer_length',         2, 0, 1 ],
    [ 'bch_decode',              1, 0, 0, 0 ]
    )
{
    my ( $name, @args ) = @{$case};
    isa_ok(
        dies { invoke( 'bounds', $name, @args ) },
        ['Math::RiceMath::FiniteFieldsCodes::Error::InvalidInput'],
        "$name edge"
    );
}
done_testing();
1;
