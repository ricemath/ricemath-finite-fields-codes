package Math::RiceMath::FiniteFieldsCodes::Poly;
use strict;
use warnings;
use Exporter qw(import);
use Math::BigInt;
use Math::RiceMath::FiniteFieldsCodes::Error;
my $ERROR = 'Math::RiceMath::FiniteFieldsCodes::Error::';
our $VERSION   = "0.1.0";
our @EXPORT_OK = qw(degree add sub scale mul div_rem rem monic gcd eval derivative mul_mod pow_mod);

sub _invalid {
    my ( $n, $why ) = @_;
    return ( $ERROR . 'InvalidInput' )->throw( name => $n, reason => $why );
}

sub degree {
    my ($pa) = @_;
    for ( my $i = $#{$pa}; $i >= 0; $i-- ) { return $i if $pa->[$i] != 0 }
    return;
}
sub _trim { my ($pa) = @_; pop @{$pa} while @{$pa} && $pa->[-1] == 0; return $pa }

sub _check {
    my ( $p, $pa, $name, $nonzero ) = @_;
    _invalid( $name, "each coefficient must be below p" ) if grep { $_ >= $p } @{$pa};
    my $d = degree($pa);
    _invalid( $name, "degree above MAX_DEGREE" ) if defined $d && $d > 64;
    _invalid( $name, "is the zero polynomial" )  if $nonzero   && !defined $d;
    return _trim( [ @{$pa} ] );
}

sub _write {
    my ( $pa, $out, $name ) = @_;
    ( $ERROR . 'BufferTooSmall' )->throw(
        name   => $name,
        needed => scalar @{$pa}
    ) if @{$out} < @{$pa};
    @{$out} = ( @{$pa}, (0) x ( @{$out} - @{$pa} ) );
    return scalar @{$pa};
}
sub _times { my ( $p, $pa, $pb ) = @_; return ( $pa * $pb ) % $p }
sub _inverse { my ( $p, $pa ) = @_; return 0 + Math::BigInt->new($pa)->bmodinv($p)->bstr }

sub _sum {
    my ( $p, $pa, $pb, $sign ) = @_;
    my @r;
    for my $i ( 0 .. ( @{$pa} > @{$pb} ? $#{$pa} : $#{$pb} ) ) {
        push @r, ( ( $pa->[$i] // 0 ) + $sign * ( $pb->[$i] // 0 ) + $p ) % $p;
    }
    return _trim( \@r );
}

sub _scale {
    my ( $p, $pa, $c ) = @_;
    return _trim( [ map { _times( $p, $_, $c % $p ) } @{$pa} ] );
}

sub _mul {
    my ( $p, $pa, $pb ) = @_;
    return [] if !@{$pa} || !@{$pb};
    my @r = (0) x ( @{$pa} + @{$pb} - 1 );
    for my $i ( 0 .. $#{$pa} ) {
        for my $j ( 0 .. $#{$pb} ) {
            $r[ $i + $j ] = ( $r[ $i + $j ] + _times( $p, $pa->[$i], $pb->[$j] ) ) % $p;
        }
    }
    return _trim( \@r );
}

sub _divide {
    my ( $p, $pa, $pb ) = @_;
    my ( @q, @r );
    @r = @{$pa};
    my $inv = _inverse( $p, $pb->[-1] );
    while ( @r >= @{$pb} ) {
        my $shift = @r - @{$pb};
        my $t     = _times( $p, $r[-1], $inv );
        $q[$shift] = $t;
        for my $j ( 0 .. $#{$pb} ) {
            $r[ $shift + $j ] = ( $r[ $shift + $j ] + $p - _times( $p, $t, $pb->[$j] ) ) % $p;
        }
        _trim( \@r );
    }
    return ( [ map { $_ // 0 } @q ], \@r );
}

sub _remainder {
    my ( $p, $pa, $pb ) = @_;
    my ( undef, $r ) = _divide( $p, $pa, $pb );
    return $r;
}

sub _monic {
    my ( $p, $pa ) = @_;
    return @{$pa} ? _scale( $p, $pa, _inverse( $p, $pa->[-1] ) ) : [];
}

sub _gcd {
    my ( $p, $pa, $pb ) = @_;
    while ( @{$pb} ) { ( $pa, $pb ) = ( $pb, _remainder( $p, $pa, $pb ) ) }
    return _monic( $p, $pa );
}

sub _power {
    my ( $p, $pa, $e, $m ) = @_;
    my $base = _remainder( $p, $pa, $m );
    my $r    = _remainder( $p, [1], $m );
    my $bits = Math::BigInt->new($e)->as_bin;
    $bits = substr( $bits, 2 );
    for my $bit ( split m{}xms, $bits ) {
        $r = _remainder( $p, _mul( $p, $r, $r ),    $m );
        $r = _remainder( $p, _mul( $p, $r, $base ), $m ) if $bit eq "1";
    }
    return $r;
}

sub _run {
    my ( $op, $field, $pa, @rest ) = @_;
    my $out = pop @rest;
    my $p   = $field->modulus;
    $pa = _check( $p, $pa, "a", $op eq "monic" );
    my %names = ( scale => ["c"], pow_mod => [ "e", "m" ], mul_mod => [ "b", "m" ] );
    my $names = $names{$op} // ["b"];
    for my $i ( 0 .. $#rest ) {
        my $name = $names->[$i];
        $rest[$i] = _check( $p, $rest[$i], $name, $name eq "m" || $op eq "rem" ) if ref $rest[$i];
    }
    my ( $pb, $m ) = @rest;
    my %ops = (
        add        => sub { _sum( $p, $pa, $pb,  1 ) },
        sub        => sub { _sum( $p, $pa, $pb, -1 ) },
        mul        => sub { _mul( $p, $pa, $pb ) },
        gcd        => sub { _gcd( $p, $pa, $pb ) },
        rem        => sub { _remainder( $p, $pa, $pb ) },
        scale      => sub { _scale( $p, $pa, $pb ) },
        monic      => sub { _monic( $p, $pa ) },
        derivative => sub {
            _trim( [ map { _times( $p, $_, $pa->[$_] ) } 1 .. $#{$pa} ] );
        },
        mul_mod => sub { _remainder( $p, _mul( $p, $pa, $pb ), $m ) },
        pow_mod => sub { _power( $p, $pa, $pb, $m ) }
    );
    return _write( $ops{$op}->(), $out, "out" );
}
sub add { my @args = @_; return _run( "add", @args ) }
## no critic (Subroutines::ProhibitBuiltinHomonyms) -- public Rust API name
sub sub        { my @args = @_; return _run( "sub",        @args ) }
sub mul        { my @args = @_; return _run( "mul",        @args ) }
sub gcd        { my @args = @_; return _run( "gcd",        @args ) }
sub rem        { my @args = @_; return _run( "rem",        @args ) }
sub scale      { my @args = @_; return _run( "scale",      @args ) }
sub monic      { my @args = @_; return _run( "monic",      @args ) }
sub derivative { my @args = @_; return _run( "derivative", @args ) }
sub mul_mod    { my @args = @_; return _run( "mul_mod",    @args ) }
sub pow_mod    { my @args = @_; return _run( "pow_mod",    @args ) }

sub div_rem {
    my ( $f, $pa, $pb, $q, $r ) = @_;
    my $p = $f->modulus;
    $pa = _check( $p, $pa, "a", 0 );
    $pb = _check( $p, $pb, "b", 1 );
    my ( $qb, $rb ) = _divide( $p, $pa, $pb );
    my $lq = _write( $qb, $q, "q" );
    my $lr = _write( $rb, $r, "r" );
    return ( $lq, $lr );
}
## no critic (Subroutines::ProhibitBuiltinHomonyms, ErrorHandling::RequireCheckingReturnValueOfEval) -- public Rust API name, not an eval block
sub eval {
    my ( $f, $pa, $x ) = @_;
    my $p = $f->modulus;
    $pa = _check( $p, $pa, "a", 0 );
    my $r = 0;
    for my $c ( reverse @{$pa} ) { $r = ( _times( $p, $r, $x % $p ) + $c ) % $p }
    return $r;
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
