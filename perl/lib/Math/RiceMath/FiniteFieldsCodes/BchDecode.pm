package Math::RiceMath::FiniteFieldsCodes::BchDecode;
use strict;
use warnings;
use List::Util                             qw(first);
use Exporter                               qw(import);
use Math::RiceMath::FiniteFieldsCodes::Bch qw(bch_syndromes);
use Math::RiceMath::FiniteFieldsCodes::Types;
our $VERSION   = '0.1.0';
our @EXPORT_OK = qw(bch_decode);
sub _mul  { my @v = @_; return Math::RiceMath::FiniteFieldsCodes::Bch::_gf_mul(@v) }    ## no critic (Subroutines::ProtectPrivateSubs) -- shared binary field arithmetic from the preceding port
sub _fail { return Math::RiceMath::FiniteFieldsCodes::Error::DecodingFailure->throw }

sub _inverse {
    my ( $a, $n, $prim, $m ) = @_;
    return first { _mul( $a, $_, $prim, $m ) == 1 } 1 .. $n;
}

sub _locator {
    my ( $s, $n, $prim, $m ) = @_;
    my ( @lambda, @previous );
    @lambda = @previous = ( 1, (0) x 64 );
    my ( $length, $shift, $prior ) = ( 0, 1, 1 );
    for my $i ( 0 .. $#{$s} ) {
        my $d = $s->[$i];
        for my $j ( 1 .. $length ) { $d ^= _mul( $lambda[$j], $s->[ $i - $j ], $prim, $m ) }
        if ( !$d ) { $shift++; next }
        my @old   = @lambda;
        my $scale = _mul( $d, _inverse( $prior, $n, $prim, $m ), $prim, $m );
        for my $j ( $shift .. 64 ) {
            $lambda[$j] ^= _mul( $scale, $previous[ $j - $shift ], $prim, $m );
        }
        if ( 2 * $length <= $i ) {
            ( $length, $prior, $shift ) = ( $i + 1 - $length, $d, 1 );
            @previous = @old;
        }
        else { $shift++ }
    }
    _fail() if $length > @{$s} / 2 || grep {$_} @lambda[ $length + 1 .. 64 ];
    _fail() if !$lambda[$length];
    return [ @lambda[ 0 .. $length ] ];
}

sub bch_decode {
    my ( $m, $prim, $t, $word ) = @_;
    ## no critic (Subroutines::ProtectPrivateSubs) -- preserve shared BCH validation order
    my ( $n, $g ) = Math::RiceMath::FiniteFieldsCodes::Bch::_code( $m, $prim, $t );
    my @s = (0) x ( 2 * $t );
    bch_syndromes( $m, $prim, $t, $word, \@s );
    my ( $codeword, $errors ) = ( $word, 0 );
    if ( grep {$_} @s ) {
        my $lambda = _locator( \@s, $n, $prim, $m );
        my ( $point, $step ) = ( 1, _inverse( 2, $n, $prim, $m ) );
        for my $i ( 0 .. $n - 1 ) {
            my $v = 0;
            for my $c ( reverse @{$lambda} ) { $v = _mul( $v, $point, $prim, $m ) ^ $c }
            if ( !$v ) { $codeword ^= 1 << $i; $errors++ }
            $point = _mul( $point, $step, $prim, $m );
        }
        _fail() if $errors != $#{$lambda};
        bch_syndromes( $m, $prim, $t, $codeword, \@s );
        _fail() if grep {$_} @s;
    }
    return Math::RiceMath::FiniteFieldsCodes::BinaryDecoded->new(
        codeword => $codeword,
        ## no critic (Subroutines::ProtectPrivateSubs) -- degree of the checked BCH generator
        message => $codeword >> Math::RiceMath::FiniteFieldsCodes::Bch::_degree($g),
        errors  => $errors
    );
}
1;
__END__

=head1 NAME

Math::RiceMath::FiniteFieldsCodes::BchDecode - Bounded-distance binary BCH decoding

=head1 FUNCTIONS

C<bch_decode(m,prim,t,word)> returns C<BinaryDecoded> with codeword, systematic message and
corrected bit count. Uses Berlekamp-Massey and Chien search. m=2..6, prim primitive of degree m, t
positive with generator degree<n, word below 2^n. Throws C<InvalidInput> or C<DecodingFailure>.
Beyond radius t it may return another nearby codeword.

=cut
