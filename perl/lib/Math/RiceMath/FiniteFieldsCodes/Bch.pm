package Math::RiceMath::FiniteFieldsCodes::Bch;
use strict;
use warnings;
use Exporter                                 qw(import);
use Math::RiceMath::FiniteFieldsCodes::Field qw(is_prime);
use Math::RiceMath::FiniteFieldsCodes::Poly  ();
our $VERSION = "0.1.0";
our @EXPORT_OK
    = qw(bch_generator bch_dimension bch_encode bch_syndromes qr_generators cyclic_encode);

sub _invalid {
    my ( $name, $reason ) = @_;
    return Math::RiceMath::FiniteFieldsCodes::Error::InvalidInput->throw(
        name   => $name,
        reason => $reason
    );
}

sub _degree {
    my ($left) = @_;
    my $d = -1;
    while ($left) { $left >>= 1; $d++ }
    return $d;
}

sub _gf_mul {
    my ( $left, $right, $prim, $m ) = @_;
    my $r = 0;
    while ($right) {
        $r ^= $left if $right & 1;
        $right >>= 1;
        $left <<= 1;
        $left ^= $prim if $left & ( 1 << $m );
    }
    return $r;
}

sub _carryless {
    my ( $left, $right ) = @_;
    my $r = 0;
    while ($right) { $r ^= $left if $right & 1; $left <<= 1; $right >>= 1 }
    return $r;
}

sub _generator {
    my ( $n, $prim, $m, $t ) = @_;
    my ( $used, $g ) = ( 0, 1 );
    for my $e ( 1 .. 2 * $t ) {
        next if $used & ( 1 << $e );
        my $beta = 1;
        for ( 1 .. $e ) { $beta = _gf_mul( $beta, 2, $prim, $m ) }
        my @c = ( 1, (0) x 6 );
        my ( $degree, $j ) = ( 0, $e );
        while (1) {
            $used |= 1 << $j;
            my $previous = 0;
            for my $i ( 0 .. $degree + 1 ) {
                my $old = $c[$i];
                $c[$i] = _gf_mul( $old, $beta, $prim, $m ) ^ $previous;
                $previous = $old;
            }
            $degree++;
            $j    = ( 2 * $j ) % $n;
            $beta = _gf_mul( $beta, $beta, $prim, $m );
            last if $j == $e;
        }
        my $minimal = 0;
        for my $i ( 0 .. $#c ) { $minimal |= $c[$i] << $i }
        $g = _carryless( $g, $minimal );
    }
    return $g;
}

sub _code {
    my ( $m, $prim, $t ) = @_;
    _invalid( "m", "must be in 2..=6" ) if $m < 2 || $m > 6;
    my $n = ( 1 << $m ) - 1;
    _invalid( "prim", "must have degree m" ) if $prim >> $m != 1;
    my $power = 1;
    for my $order ( 1 .. $n ) {
        $power = _gf_mul( $power, 2, $prim, $m );
        _invalid( "prim", "x must have order 2^m - 1" )
            if ( $power == 1 && $order != $n ) || ( $order == $n && $power != 1 );
    }
    _invalid( "t", "must be positive with generator degree below n" )
        if $t == 0 || $t > ( $n - 1 ) / 2;
    my $g = _generator( $n, $prim, $m, $t );
    _invalid( "t", "generator degree must be below n" ) if _degree($g) >= $n;
    return ( $n, $g );
}
sub bch_generator { my @args = @_; my ( undef, $g ) = _code(@args); return $g }
sub bch_dimension { my @args = @_; my ( $n,    $g ) = _code(@args); return $n - _degree($g) }

sub _rem {
    my ( $left, $right ) = @_;
    my $db = _degree($right);
    while ( $left && _degree($left) >= $db ) { $left ^= $right << ( _degree($left) - $db ) }
    return $left;
}

sub _encode {
    my ( $n, $g, $message ) = @_;
    my $d = _degree($g);
    _invalid( "message", "must be below 2^k" ) if $message >= 1 << ( $n - $d );
    my $shifted = $message << $d;
    return $shifted ^ _rem( $shifted, $g );
}

sub bch_encode {
    my ( $m, $prim, $t, $message ) = @_;
    my ( $n, $g ) = _code( $m, $prim, $t );
    return _encode( $n, $g, $message );
}

sub bch_syndromes {
    my ( $m, $prim, $t, $word, $out ) = @_;
    my ($n) = _code( $m, $prim, $t );
    _invalid( "word", "must be below 2^n" ) if $word >= 1 << $n;
    Math::RiceMath::FiniteFieldsCodes::Error::BufferTooSmall->throw(
        name   => "out",
        needed => 2 * $t
    ) if @{$out} < 2 * $t;
    @{$out} = (0) x @{$out};
    my $beta = 1;
    for my $j ( 0 .. 2 * $t - 1 ) {
        $beta = _gf_mul( $beta, 2, $prim, $m );
        for my $i ( reverse 0 .. $n - 1 ) {
            $out->[$j] = _gf_mul( $out->[$j], $beta, $prim, $m ) ^ ( ( $word >> $i ) & 1 );
        }
    }
    return;
}

sub qr_generators {
    my ($n) = @_;
    _invalid( "n", "must be prime in 7..=63 and congruent to 1 or 7 modulo 8" )
        if $n < 7 || $n > 63 || ( $n % 8 != 1 && $n % 8 != 7 ) || !is_prime($n);
    my $modulus = ( 1 << $n ) | 1;
    my $squares = 0;
    for my $r ( 1 .. $n - 1 ) { $squares |= 1 << ( $r * $r % $n ) }
    my $nonsquares = ( ( 1 << $n ) - 2 ) ^ $squares;
    my @g;
    for my $e ( $squares, $squares ^ 1, $nonsquares, $nonsquares ^ 1 ) {
        my ( $left, $right ) = ( $modulus, $e );
        while ($right) { ( $left, $right ) = ( $right, _rem( $left, $right ) ) }
        push @g, $left if _degree($left) == ( $n - 1 ) / 2;
    }
    Math::RiceMath::FiniteFieldsCodes::Error::NoValue->throw(
        reason => "expected two QR generators" )
        if @g != 2;
    @g = sort { $a <=> $b } @g;
    return @g;
}

sub cyclic_encode {
    my ( $n, $g, $message ) = @_;
    _invalid( "n", "must be in 2..=63" ) if $n < 2 || $n > 63;
    _invalid( "g", "must have degree in 1..n and divide x^n + 1" )
        if $g < 2 || _degree($g) >= $n || _rem( ( 1 << $n ) | 1, $g ) != 0;
    return _encode( $n, $g, $message );
}
1;
__END__

=head1 NAME

Math::RiceMath::FiniteFieldsCodes::Bch - Binary BCH and quadratic residue codes

=head1 FUNCTIONS

C<bch_generator(m,prim,t)> returns generator bits; C<bch_dimension(m,prim,t)>
returns k. C<bch_encode(m,prim,t,message)> returns a systematic codeword,
with parity in the low positions. C<bch_syndromes(m,prim,t,word,out)>
writes 2t syndromes to a caller array and clears its tail, returning undef.
The primitive polynomial must have degree m and x of order 2^m-1;
m is 2 through 6 and t is positive with generator degree below n.

C<qr_generators(n)> returns two generator words in ascending order, as a list,
for prime n from 7 through 63 congruent to 1 or 7 modulo 8.
C<cyclic_encode(n,g,message)> encodes with a nonconstant generator dividing
x^n+1, for n from 2 through 63. Messages must fit k bits and words n bits.
Invalid arguments throw C<InvalidInput>; short output arrays throw
C<BufferTooSmall>. All binary results are exact integers.

=cut
