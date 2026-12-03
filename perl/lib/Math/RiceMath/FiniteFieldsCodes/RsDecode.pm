package Math::RiceMath::FiniteFieldsCodes::RsDecode;
use strict;
use warnings;
use Exporter                                       qw(import);
use Math::RiceMath::FiniteFieldsCodes::ReedSolomon ();
our $VERSION   = '0.1.0';
our @EXPORT_OK = qw(rs_decode rs_decode_erasures);
sub _mul   { my @args = @_; return Math::RiceMath::FiniteFieldsCodes::ReedSolomon::product(@args) }
sub _power { my @args = @_; return Math::RiceMath::FiniteFieldsCodes::ReedSolomon::power(@args) }
sub _poly  { my @args = @_; return Math::RiceMath::FiniteFieldsCodes::ReedSolomon::multiply(@args) }
sub _eval  { my @args = @_; return Math::RiceMath::FiniteFieldsCodes::ReedSolomon::evaluate(@args) }
sub _fail  { return Math::RiceMath::FiniteFieldsCodes::Error::DecodingFailure->throw }

sub _locator {
    my ( $p, $s, $lambda, $erased ) = @_;
    my @previous = @{$lambda};
    my ( $length, $shift, $prior ) = ( $erased, 1, 1 );
    for my $i ( $erased .. $#{$s} ) {
        my $d = $s->[$i];
        for my $j ( 1 .. $length ) {
            $d = ( $d + _mul( $p, $lambda->[$j] // 0, $s->[ $i - $j ] // 0 ) ) % $p;
        }
        if ( !$d ) { $shift++; next }
        my @old   = map { $_ // 0 } @{$lambda};
        my $scale = _mul( $p, $d, _power( $p, $prior, $p - 2 ) );
        for my $j ( 0 .. $#previous ) {
            my $at = $j + $shift;
            $lambda->[$at]
                = ( ( $lambda->[$at] // 0 ) - _mul( $p, $scale, $previous[$j] ) + $p ) % $p;
        }
        if ( 2 * $length <= $i + $erased ) {
            ( $length, $prior, $shift ) = ( $i + 1 + $erased - $length, $d, 1 );
            @previous = @old;
        }
        else { $shift++ }
    }
    pop @{$lambda} while @{$lambda} && !$lambda->[-1];
    _fail() if 2 * $length > @{$s} + $erased || $#{$lambda} != $length;
    return [ map { $_ // 0 } @{$lambda} ];
}

sub rs_decode {    ## no critic (Subroutines::ProhibitManyArgs) -- preserve the public Rust signature

    my ( $f, $n, $k, $a, $w, $out ) = @_;
    return rs_decode_erasures( $f, $n, $k, $a, $w, [], $out );
}

sub _correct {
    my ( $code, $word, $erasures, $s, $lambda ) = @_;
    my ( $p, $n, $a ) = @{$code};
    my $omega = _poly( $p, $s, $lambda );
    splice @{$omega}, scalar @{$s};
    my @derivative = map { _mul( $p, $_, $lambda->[$_] ) } 1 .. $#{$lambda};
    my ( $root, $roots, $changed, $errors ) = ( 1, 0, 0, 0 );
    my @w      = @{$word};
    my %erased = map { $_ => 1 } @{$erasures};
    my $inv    = _power( $p, $a, $p - 2 );

    for my $i ( 0 .. $n - 1 ) {
        if ( !_eval( $p, $lambda, $root ) ) {
            $roots++;
            my $den = _eval( $p, \@derivative, $root );
            _fail() if !$den;
            my $v
                = _mul( $p, ( $p - _eval( $p, $omega, $root ) ) % $p, _power( $p, $den, $p - 2 ) );
            $w[$i] = ( $w[$i] - $v + $p ) % $p;
            if ($v) { $changed++; $errors++ if !$erased{$i} }
        }
        $root = _mul( $p, $root, $inv );
    }
    _fail() if $roots != $#{$lambda} || 2 * $errors + @{$erasures} > @{$s};
    return ( \@w, $changed );
}

sub rs_decode_erasures {    ## no critic (Subroutines::ProhibitManyArgs) -- preserve the public Rust signature

    my ( $f, $n, $k, $a, $word, $erasures, $out ) = @_;
    my $p = Math::RiceMath::FiniteFieldsCodes::ReedSolomon::check_code( $f, $n, $k, $a );
    Math::RiceMath::FiniteFieldsCodes::ReedSolomon::symbols( $p, $word, $n, 'word' );
    Math::RiceMath::FiniteFieldsCodes::ReedSolomon::room( $out, $n );
    my %seen;
    Math::RiceMath::FiniteFieldsCodes::ReedSolomon::invalid('erasures')
        if @{$erasures} > $n - $k || grep { $_ < 0 || $_ >= $n || $seen{$_}++ } @{$erasures};
    my $gamma = [1];
    for ( @{$erasures} ) { $gamma = _poly( $p, $gamma, [ 1, ( $p - _power( $p, $a, $_ ) ) % $p ] ) }
    my @s = (0) x ( $n - $k );
    Math::RiceMath::FiniteFieldsCodes::ReedSolomon::rs_syndromes( $f, $n, $k, $a, $word, \@s );
    my $lambda = _locator( $p, \@s, $gamma, scalar @{$erasures} );
    my ( $w, $changed ) = _correct( [ $p, $n, $a ], $word, $erasures, \@s, $lambda );
    Math::RiceMath::FiniteFieldsCodes::ReedSolomon::write_out( $w, $out );
    Math::RiceMath::FiniteFieldsCodes::ReedSolomon::rs_syndromes( $f, $n, $k, $a, $w, \@s );
    _fail() if grep {$_} @s;
    return $changed;
}
1;
__END__

=head1 NAME

Math::RiceMath::FiniteFieldsCodes::RsDecode - Reed-Solomon error and erasure decoding

=head1 FUNCTIONS

C<rs_decode(field,n,k,alpha,word,out)> corrects at most floor((n-k)/2)
errors. C<rs_decode_erasures(field,n,k,alpha,word,erasures,out)> accepts
distinct erased positions and corrects 2e+f <= n-k. Both return the number
of changed symbols, write n symbols and clear output tails. Parameters and
validation match ReedSolomon, with erasures checked after output capacity.
Throws C<InvalidInput>, C<BufferTooSmall> or C<DecodingFailure>.
Uses Berlekamp-Massey, Chien search and Forney magnitudes over the prime field.

=cut
