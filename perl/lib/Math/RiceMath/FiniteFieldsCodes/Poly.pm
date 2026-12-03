package Math::RiceMath::FiniteFieldsCodes::Poly;
use strict;
use warnings;
use Exporter qw(import);
use Math::BigInt;
use Math::RiceMath::FiniteFieldsCodes::Error;
our $VERSION   = "0.1.0";
our @EXPORT_OK = qw(degree add sub scale mul div_rem rem monic gcd eval derivative mul_mod pow_mod);

sub _invalid {
    my ( $name, $reason ) = @_;
    return Math::RiceMath::FiniteFieldsCodes::Error::InvalidInput->throw(
        name   => $name,
        reason => $reason
    );
}

sub degree {
    my ($a) = @_;
    for ( my $i = $#{$a}; $i >= 0; $i-- ) { return $i if $a->[$i] != 0 }
    return;
}
sub _trim { my ($a) = @_; pop @{$a} while @{$a} && $a->[-1] == 0; return $a }

sub _check {
    my ( $p, $a, $name, $nonzero ) = @_;
    _invalid( $name, "each coefficient must be below p" ) if grep { $_ >= $p } @{$a};
    my $d = degree($a);
    _invalid( $name, "degree above MAX_DEGREE" ) if defined $d && $d > 64;
    _invalid( $name, "is the zero polynomial" )  if $nonzero   && !defined $d;
    return _trim( [ @{$a} ] );
}

sub _write {
    my ( $a, $out, $name ) = @_;
    Math::RiceMath::FiniteFieldsCodes::Error::BufferTooSmall->throw(
        name   => $name,
        needed => scalar @{$a}
    ) if @{$out} < @{$a};
    @{$out} = ( @{$a}, (0) x ( @{$out} - @{$a} ) );
    return scalar @{$a};
}
sub _times { my ( $p, $a, $b ) = @_; return ( $a * $b ) % $p }
sub _inverse { my ( $p, $a ) = @_; return 0 + Math::BigInt->new($a)->bmodinv($p)->bstr }

sub _sum {
    my ( $p, $a, $b, $sign ) = @_;
    my @r;
    for my $i ( 0 .. ( @{$a} > @{$b} ? $#{$a} : $#{$b} ) ) {
        push @r, ( ( $a->[$i] // 0 ) + $sign * ( $b->[$i] // 0 ) + $p ) % $p;
    }
    return _trim( \@r );
}

sub _scale {
    my ( $p, $a, $c ) = @_;
    return _trim( [ map { _times( $p, $_, $c % $p ) } @{$a} ] );
}

sub _mul {
    my ( $p, $a, $b ) = @_;
    return [] if !@{$a} || !@{$b};
    my @r = (0) x ( @{$a} + @{$b} - 1 );
    for my $i ( 0 .. $#{$a} ) {
        for my $j ( 0 .. $#{$b} ) {
            $r[ $i + $j ] = ( $r[ $i + $j ] + _times( $p, $a->[$i], $b->[$j] ) ) % $p;
        }
    }
    return _trim( \@r );
}

sub _divide {
    my ( $p, $a, $b ) = @_;
    my ( @q, @r );
    @r = @{$a};
    my $inv = _inverse( $p, $b->[-1] );
    while ( @r >= @{$b} ) {
        my $shift = @r - @{$b};
        my $t     = _times( $p, $r[-1], $inv );
        $q[$shift] = $t;
        for my $j ( 0 .. $#{$b} ) {
            $r[ $shift + $j ] = ( $r[ $shift + $j ] + $p - _times( $p, $t, $b->[$j] ) ) % $p;
        }
        _trim( \@r );
    }
    return ( [ map { $_ // 0 } @q ], \@r );
}
sub _remainder { my ( $p, $a, $b ) = @_; my ( undef, $r ) = _divide( $p, $a, $b ); return $r }
sub _monic { my ( $p, $a ) = @_; return @{$a} ? _scale( $p, $a, _inverse( $p, $a->[-1] ) ) : [] }

sub _gcd {
    my ( $p, $a, $b ) = @_;
    while ( @{$b} ) { ( $a, $b ) = ( $b, _remainder( $p, $a, $b ) ) }
    return _monic( $p, $a );
}

sub _power {
    my ( $p, $a, $e, $m ) = @_;
    my $base = _remainder( $p, $a,  $m );
    my $r    = _remainder( $p, [1], $m );
    my $bits = Math::BigInt->new($e)->as_bin;
    $bits = substr( $bits, 2 );
    for my $bit ( split m{}xms, $bits ) {
        $r = _remainder( $p, _mul( $p, $r, $r ),    $m );
        $r = _remainder( $p, _mul( $p, $r, $base ), $m ) if $bit eq "1";
    }
    return $r;
}

sub _binary {
    my ( $op, $field, $a, $b, $out ) = @_;
    my $p = $field->modulus;
    $a = _check( $p, $a, "a", 0 );
    $b = _check( $p, $b, "b", $op eq "rem" );
    my %ops = (
        add => sub { _sum( $p, $a, $b,  1 ) },
        sub => sub { _sum( $p, $a, $b, -1 ) },
        mul => sub { _mul( $p, $a, $b ) },
        gcd => sub { _gcd( $p, $a, $b ) },
        rem => sub { _remainder( $p, $a, $b ) }
    );
    return _write( $ops{$op}->(), $out, "out" );
}
sub add { return _binary( "add", @_ ) }
sub sub { return _binary( "sub", @_ ) }
sub mul { return _binary( "mul", @_ ) }
sub gcd { return _binary( "gcd", @_ ) }
sub rem { return _binary( "rem", @_ ) }

sub scale {
    my ( $f, $a, $c, $out ) = @_;
    my $p = $f->modulus;
    return _write( _scale( $p, _check( $p, $a, "a", 0 ), $c ), $out, "out" );
}

sub monic {
    my ( $f, $a, $out ) = @_;
    my $p = $f->modulus;
    return _write( _monic( $p, _check( $p, $a, "a", 1 ) ), $out, "out" );
}

sub div_rem {
    my ( $f, $a, $b, $q, $r ) = @_;
    my $p = $f->modulus;
    $a = _check( $p, $a, "a", 0 );
    $b = _check( $p, $b, "b", 1 );
    my ( $qb, $rb ) = _divide( $p, $a, $b );
    my $lq = _write( $qb, $q, "q" );
    my $lr = _write( $rb, $r, "r" );
    return ( $lq, $lr );
}

sub eval {
    my ( $f, $a, $x ) = @_;
    my $p = $f->modulus;
    $a = _check( $p, $a, "a", 0 );
    my $r = 0;
    for my $c ( reverse @{$a} ) { $r = ( _times( $p, $r, $x % $p ) + $c ) % $p }
    return $r;
}

sub derivative {
    my ( $f, $a, $out ) = @_;
    my $p = $f->modulus;
    $a = _check( $p, $a, "a", 0 );
    return _write( _trim( [ map { _times( $p, $_, $a->[$_] ) } 1 .. $#{$a} ] ), $out, "out" );
}

sub mul_mod {
    my ( $f, $a, $b, $m, $out ) = @_;
    my $p = $f->modulus;
    $a = _check( $p, $a, "a", 0 );
    $b = _check( $p, $b, "b", 0 );
    $m = _check( $p, $m, "m", 1 );
    return _write( _remainder( $p, _mul( $p, $a, $b ), $m ), $out, "out" );
}

sub pow_mod {
    my ( $f, $a, $e, $m, $out ) = @_;
    my $p = $f->modulus;
    $a = _check( $p, $a, "a", 0 );
    $m = _check( $p, $m, "m", 1 );
    return _write( _power( $p, $a, $e, $m ), $out, "out" );
}
1;
__END__

=head1 NAME

Math::RiceMath::FiniteFieldsCodes::Poly - Exact dense polynomials over GF(p)

=head1 FUNCTIONS

Coefficients are array references, lowest degree first. Field arguments are
C<Fp> objects. Inputs have degree at most 64 and coefficients below p.
Caller output arrays keep their size, with unused entries cleared to zero;
insufficient capacity throws C<BufferTooSmall>. Invalid inputs throw C<InvalidInput>.

C<degree(a)> returns undef for zero. C<add(field,a,b,out)>,
C<sub(field,a,b,out)>, C<scale(field,a,c,out)>, C<mul(field,a,b,out)>,
C<rem(field,a,b,out)>, C<monic(field,a,out)>, C<gcd(field,a,b,out)>,
C<derivative(field,a,out)>, C<mul_mod(field,a,b,m,out)> and
C<pow_mod(field,a,e,m,out)> return the trimmed output length.
C<div_rem(field,a,b,q,r)> returns the two lengths as a list.
C<eval(field,a,x)> returns the field value. Divisors and moduli must be nonzero;
C<monic> also requires nonzero input. Exponents may span the full u64 range.

=cut
