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

sub degree { my ($v) = @_; my $n = @{ _trim( [ @{$v} ] ) }; return $n ? $n - 1 : undef }

sub _trim { my ($xv) = @_; pop @{$xv} while @{$xv} && $xv->[-1] == 0; return $xv }

sub _check {
    my ( $p, $xv, $name, $nonzero ) = @_;
    _invalid( $name, "each coefficient must be below p" ) if grep { $_ >= $p } @{$xv};
    my $d = degree($xv);
    _invalid( $name, "degree above MAX_DEGREE" ) if defined $d && $d > 64;
    _invalid( $name, "is the zero polynomial" )  if $nonzero   && !defined $d;
    return _trim( [ @{$xv} ] );
}

sub _write {
    my ( $xv, $out, $name ) = @_;
    ( $ERROR . 'BufferTooSmall' )->throw(
        name   => $name,
        needed => scalar @{$xv}
    ) if @{$out} < @{$xv};
    @{$out} = ( @{$xv}, (0) x ( @{$out} - @{$xv} ) );
    return scalar @{$xv};
}

sub _inverse { my ( $p, $xv ) = @_; return 0 + Math::BigInt->new($xv)->bmodinv($p)->bstr }

sub _sum {
    my ( $p, $xv, $yv, $sign ) = @_;
    my @r;
    for my $i ( 0 .. ( @{$xv} > @{$yv} ? $#{$xv} : $#{$yv} ) ) {
        push @r, ( ( $xv->[$i] // 0 ) + $sign * ( $yv->[$i] // 0 ) + $p ) % $p;
    }
    return _trim( \@r );
}

sub _scale {
    my ( $p, $xv, $c ) = @_;
    return _trim( [ map { ( $_ * ( $c % $p ) ) % $p } @{$xv} ] );
}

sub _mul {
    my ( $p, $xv, $yv ) = @_;
    return [] if !@{$xv} || !@{$yv};
    my @r = (0) x ( @{$xv} + @{$yv} - 1 );
    for my $i ( 0 .. $#{$xv} ) {
        for my $j ( 0 .. $#{$yv} ) {
            $r[ $i + $j ] = ( $r[ $i + $j ] + ( $xv->[$i] * $yv->[$j] ) % $p ) % $p;
        }
    }
    return _trim( \@r );
}

sub _div {
    my ( $p, $xv, $yv ) = @_;
    my ( @q, @r );
    @r = @{$xv};
    my $inv = _inverse( $p, $yv->[-1] );
    while ( @r >= @{$yv} ) {
        my $shift = @r - @{$yv};
        my $t     = ( $r[-1] * $inv ) % $p;
        $q[$shift] = $t;
        for my $j ( 0 .. $#{$yv} ) {
            $r[ $shift + $j ] = ( $r[ $shift + $j ] + $p - ( $t * $yv->[$j] ) % $p ) % $p;
        }
        _trim( \@r );
    }
    return ( [ map { $_ // 0 } @q ], \@r );
}

sub _mod { my ( $p, $xv, $yv ) = @_; my ( undef, $r ) = _div( $p, $xv, $yv ); return $r; }

sub _monic {
    my ( $p, $xv ) = @_;
    return @{$xv} ? _scale( $p, $xv, _inverse( $p, $xv->[-1] ) ) : [];
}

sub _gcd {
    my ( $p, $xv, $yv ) = @_;
    while ( @{$yv} ) { ( $xv, $yv ) = ( $yv, _mod( $p, $xv, $yv ) ) }
    return _monic( $p, $xv );
}

sub _power {
    my ( $p, $xv, $e, $m ) = @_;
    my ( $base, $r ) = ( _mod( $p, $xv, $m ), _mod( $p, [1], $m ) );
    my $bits = substr( Math::BigInt->new($e)->as_bin, 2 );
    for my $bit ( split m{}xms, $bits ) {
        $r = _mod( $p, _mul( $p, $r, $r ),    $m );
        $r = _mod( $p, _mul( $p, $r, $base ), $m ) if $bit eq "1";
    }
    return $r;
}

sub _run {
    my ( $op, $field, $xv, @rest ) = @_;
    my ( $out, $p ) = ( pop @rest, $field->modulus );
    $xv = _check( $p, $xv, "a", $op eq "monic" );
    my %names = ( scale => ["c"], pow_mod => [ "e", "m" ], mul_mod => [ "b", "m" ] );
    my $names = $names{$op} // ["b"];
    for my $i ( 0 .. $#rest ) {
        my $name = $names->[$i];
        $rest[$i] = _check( $p, $rest[$i], $name, $name eq "m" || $op eq "rem" ) if ref $rest[$i];
    }
    my ( $yv, $m ) = @rest;
    my %ops = (
        add        => sub { _sum( $p, $xv, $yv,  1 ) },
        sub        => sub { _sum( $p, $xv, $yv, -1 ) },
        mul        => sub { _mul( $p, $xv, $yv ) },
        gcd        => sub { _gcd( $p, $xv, $yv ) },
        rem        => sub { _mod( $p, $xv, $yv ) },
        scale      => sub { _scale( $p, $xv, $yv ) },
        monic      => sub { _monic( $p, $xv ) },
        derivative => sub {
            _trim( [ map { ( $_ * $xv->[$_] ) % $p } 1 .. $#{$xv} ] );
        },
        mul_mod => sub { _mod( $p, _mul( $p, $xv, $yv ), $m ) },
        pow_mod => sub { _power( $p, $xv, $yv, $m ) }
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
    my ( $f, $xv, $yv, $q, $r ) = @_;
    my $p = $f->modulus;
    $xv = _check( $p, $xv, "a", 0 );
    $yv = _check( $p, $yv, "b", 1 );
    my ( $qb, $rb ) = _div( $p, $xv, $yv );
    my ( $lq, $lr ) = ( _write( $qb, $q, "q" ), _write( $rb, $r, "r" ) );
    return ( $lq, $lr );
}
## no critic (Subroutines::ProhibitBuiltinHomonyms, ErrorHandling::RequireCheckingReturnValueOfEval) -- public Rust API name, not an eval block
sub eval {
    my ( $f, $xv, $x ) = @_;
    my $p = $f->modulus;
    $xv = _check( $p, $xv, "a", 0 );
    my $r = 0;
    for my $c ( reverse @{$xv} ) { $r = ( ( $r * ( $x % $p ) ) % $p + $c ) % $p }
    return $r;
}
1;
__END__

=head1 NAME

Math::RiceMath::FiniteFieldsCodes::Poly - Exact dense polynomials over GF(p)

=head1 FUNCTIONS

Arrays list coefficients lowest degree first; fields are C<Fp> objects.
Inputs have degree at most 64 and coefficients below p. Output arrays keep their
size and clear unused entries. Errors are C<InvalidInput> and C<BufferTooSmall>.

C<degree(a)> returns undef for zero. C<add(field,a,b,out)>,
C<sub(field,a,b,out)>, C<scale(field,a,c,out)>, C<mul(field,a,b,out)>,
C<rem(field,a,b,out)>, C<monic(field,a,out)>, C<gcd(field,a,b,out)>,
C<derivative(field,a,out)>, C<mul_mod(field,a,b,m,out)> and
C<pow_mod(field,a,e,m,out)> return the trimmed output length.
C<div_rem(field,a,b,q,r)> returns the two lengths as a list.
C<eval(field,a,x)> returns the field value. Divisors and moduli must be nonzero;
C<monic> also requires nonzero input. Exponents may span the full u64 range.

=cut
