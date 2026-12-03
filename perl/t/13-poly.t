package main;
use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use List::Util qw(sum);
use FindBin    qw($Bin);
use File::Spec;
use lib File::Spec->catdir( $Bin, "lib" );
use Fixture qw(read_fixture);
use Math::RiceMath::FiniteFieldsCodes;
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
    ok( !grep( { $_ != 0 } @out[ $len .. $#out ] ), "$name clears tail" );
    return "out=" . list_text( \@out, $len );
}

sub replay_fixtures {
    my %counts;
    my $invalid = 'Math::RiceMath::FiniteFieldsCodes::Error::InvalidInput';
    for my $file ( "fixtures/values.tsv",
        map {"data/$_.tsv"} qw(ext_minpoly poly_counts qr_codes rm1_ml rs_erasures) )
    {
        for my $row ( @{ read_fixture( File::Spec->catfile( $Bin, "..", "..", "tests", $file ) ) } )
        {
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
            my $error = '-';
            if ($err) {
                $error = ref $err ? $err->kind : "$err";
                $error .= ':' . $err->name if ref $err && $err->can('name');
            }
            is( $error . '|' . ( $got // '-' ), "$row->{error}|$row->{out}", "$name $row->{case}" );
            if ( !$counts{$name}++ ) {
                ok( Math::RiceMath::FiniteFieldsCodes->can($name), "$name root export" );
                if ( $name eq 'degree' ) {
                    is( invoke( $module, $name, [ 0, 0 ] ), 'value=none', 'zero degree' );
                }
                else {
                    my @edge = @args;
                    $edge[ $part eq 'poly' ? 1 : 0 ]
                        = $part eq 'poly' ? [ (1) x 66 ] : $name eq 'qr_generators' ? 63 : 1;
                    isa_ok( dies { invoke( $module, $name, @edge ) },
                        [$invalid], "$name edge input" );
                }
            }
        }
    }
    is( scalar keys %counts,   19,   'all functions' );
    is( sum( values %counts ), 1180, 'all fixture rows' );
    return;
}
replay_fixtures();
my $maxword = ( 1 << 63 ) - 1;
is( invoke( "Bch", "cyclic_encode", 63, $maxword, 1 ), "value=$maxword", "63-bit cyclic code" );
my $fp = Math::RiceMath::FiniteFieldsCodes::Fp->new(5);
for my $case (
    [ Poly => 'mul', [ $fp, [ 1, 1 ], [ 1, 1 ] ], 2 ],
    [ Bch  => 'bch_syndromes', [ 4, 19, 2, 0 ], 3 ]
    )
{
    my ( $module, $name, $args, $size ) = @{$case};
    my @out  = (99) x $size;
    my $call = "Math::RiceMath::FiniteFieldsCodes::$module"->can($name);
    isa_ok(
        dies { $call->( @{$args}, \@out ) },
        ['Math::RiceMath::FiniteFieldsCodes::Error::BufferTooSmall'],
        "$name short buffer"
    );
    is( \@out, [ (99) x $size ], "$name failure preserves output" );
}
done_testing();
1;
