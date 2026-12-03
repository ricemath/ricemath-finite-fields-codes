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
    my ($left) = @_;
    for ( my $i = $#{$left}; $i >= 0; $i-- ) { return $i if $left->[$i] != 0 }
    return;
}
sub _trim { my ($left) = @_; pop @{$left} while @{$left} && $left->[-1] == 0; return $left }

sub _check {
    my ( $p, $left, $name, $nonzero ) = @_;
    _invalid( $name, "each coefficient must be below p" ) if grep { $_ >= $p } @{$left};
    my $d = degree($left);
    _invalid( $name, "degree above MAX_DEGREE" ) if defined $d && $d > 64;
    _invalid( $name, "is the zero polynomial" )  if $nonzero   && !defined $d;
    return _trim( [ @{$left} ] );
}

sub _write {
    my ( $left, $out, $name ) = @_;
    Math::RiceMath::FiniteFieldsCodes::Error::BufferTooSmall->throw(
        name   => $name,
        needed => scalar @{$left}
    ) if @{$out} < @{$left};
    @{$out} = ( @{$left}, (0) x ( @{$out} - @{$left} ) );
    return scalar @{$left};
}
sub _times { my ( $p, $left, $right ) = @_; return ( $left * $right ) % $p }
sub _inverse { my ( $p, $left ) = @_; return 0 + Math::BigInt->new($left)->bmodinv($p)->bstr }

sub _sum {
    my ( $p, $left, $right, $sign ) = @_;
    my @r;
    for my $i ( 0 .. ( @{$left} > @{$right} ? $#{$left} : $#{$right} ) ) {
        push @r, ( ( $left->[$i] // 0 ) + $sign * ( $right->[$i] // 0 ) + $p ) % $p;
    }
    return _trim( \@r );
}

sub _scale {
    my ( $p, $left, $c ) = @_;
    return _trim( [ map { _times( $p, $_, $c % $p ) } @{$left} ] );
}

sub _mul {
    my ( $p, $left, $right ) = @_;
    return [] if !@{$left} || !@{$right};
    my @r = (0) x ( @{$left} + @{$right} - 1 );
    for my $i ( 0 .. $#{$left} ) {
        for my $j ( 0 .. $#{$right} ) {
            $r[ $i + $j ] = ( $r[ $i + $j ] + _times( $p, $left->[$i], $right->[$j] ) ) % $p;
        }
    }
    return _trim( \@r );
}

sub _divide {
    my ( $p, $left, $right ) = @_;
    my ( @q, @r );
    @r = @{$left};
    my $inv = _inverse( $p, $right->[-1] );
    while ( @r >= @{$right} ) {
        my $shift = @r - @{$right};
        my $t     = _times( $p, $r[-1], $inv );
        $q[$shift] = $t;
        for my $j ( 0 .. $#{$right} ) {
            $r[ $shift + $j ] = ( $r[ $shift + $j ] + $p - _times( $p, $t, $right->[$j] ) ) % $p;
        }
        _trim( \@r );
    }
    return ( [ map { $_ // 0 } @q ], \@r );
}

sub _remainder {
    my ( $p, $left, $right ) = @_;
    my ( undef, $r ) = _divide( $p, $left, $right );
    return $r;
}

sub _monic {
    my ( $p, $left ) = @_;
    return @{$left} ? _scale( $p, $left, _inverse( $p, $left->[-1] ) ) : [];
}

sub _gcd {
    my ( $p, $left, $right ) = @_;
    while ( @{$right} ) { ( $left, $right ) = ( $right, _remainder( $p, $left, $right ) ) }
    return _monic( $p, $left );
}

sub _power {
    my ( $p, $left, $e, $m ) = @_;
    my $rightase = _remainder( $p, $left, $m );
    my $r        = _remainder( $p, [1],   $m );
    my $rightits = Math::BigInt->new($e)->as_bin;
    $rightits = substr( $rightits, 2 );
    for my $rightit ( split m{}xms, $rightits ) {
        $r = _remainder( $p, _mul( $p, $r, $r ),        $m );
        $r = _remainder( $p, _mul( $p, $r, $rightase ), $m ) if $rightit eq "1";
    }
    return $r;
}

sub _run {
    my ( $op, $field, $left, @rest ) = @_;
    my $out = pop @rest;
    my $p   = $field->modulus;
    $left = _check( $p, $left, "a", $op eq "monic" );
    my %names = ( scale => ["c"], pow_mod => [ "e", "m" ], mul_mod => [ "b", "m" ] );
    my $names = $names{$op} // ["b"];
    for my $i ( 0 .. $#rest ) {
        my $name = $names->[$i];
        $rest[$i] = _check( $p, $rest[$i], $name, $name eq "m" || $op eq "rem" ) if ref $rest[$i];
    }
    my ( $right, $m ) = @rest;
    my %ops = (
        add        => sub { _sum( $p, $left, $right,  1 ) },
        sub        => sub { _sum( $p, $left, $right, -1 ) },
        mul        => sub { _mul( $p, $left, $right ) },
        gcd        => sub { _gcd( $p, $left, $right ) },
        rem        => sub { _remainder( $p, $left, $right ) },
        scale      => sub { _scale( $p, $left, $right ) },
        monic      => sub { _monic( $p, $left ) },
        derivative => sub {
            _trim( [ map { _times( $p, $_, $left->[$_] ) } 1 .. $#{$left} ] );
        },
        mul_mod => sub { _remainder( $p, _mul( $p, $left, $right ), $m ) },
        pow_mod => sub { _power( $p, $left, $right, $m ) }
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
    my ( $f, $left, $right, $q, $r ) = @_;
    my $p = $f->modulus;
    $left  = _check( $p, $left,  "a", 0 );
    $right = _check( $p, $right, "b", 1 );
    my ( $qb, $rb ) = _divide( $p, $left, $right );
    my $lq = _write( $qb, $q, "q" );
    my $lr = _write( $rb, $r, "r" );
    return ( $lq, $lr );
}
## no critic (Subroutines::ProhibitBuiltinHomonyms, ErrorHandling::RequireCheckingReturnValueOfEval) -- public Rust API name, not an eval block
sub eval {
    my ( $f, $left, $x ) = @_;
    my $p = $f->modulus;
    $left = _check( $p, $left, "a", 0 );
    my $r = 0;
    for my $c ( reverse @{$left} ) { $r = ( _times( $p, $r, $x % $p ) + $c ) % $p }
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
