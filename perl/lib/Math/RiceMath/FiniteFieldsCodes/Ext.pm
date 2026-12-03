package Math::RiceMath::FiniteFieldsCodes::Ext;
use strict;
use warnings;
our $VERSION = '0.1.0';
sub MAX_EXT_DEGREE { return 32 }

package Math::RiceMath::FiniteFieldsCodes::ExtField;    ## no critic (Modules::ProhibitMultiplePackages) -- public quotient-algebra class belongs to Ext
use Math::BigInt;
use List::Util                               qw(first);
use Math::RiceMath::FiniteFieldsCodes::Poly  ();
use Math::RiceMath::FiniteFieldsCodes::Field ();
my $ERROR = 'Math::RiceMath::FiniteFieldsCodes::Error::';

sub _invalid {
    my ( $n, $r ) = @_;
    return ( $ERROR . 'InvalidInput' )->throw( name => $n, reason => $r );
}
sub _trim  { my @v = @_; return Math::RiceMath::FiniteFieldsCodes::Poly::_trim(@v) }     ## no critic (Subroutines::ProtectPrivateSubs) -- reuse exact polynomial arithmetic from the preceding port
sub _sum   { my @v = @_; return Math::RiceMath::FiniteFieldsCodes::Poly::_sum(@v) }      ## no critic (Subroutines::ProtectPrivateSubs) -- reuse exact polynomial arithmetic from the preceding port
sub _mul   { my @v = @_; return Math::RiceMath::FiniteFieldsCodes::Poly::_mul(@v) }      ## no critic (Subroutines::ProtectPrivateSubs) -- reuse exact polynomial arithmetic from the preceding port
sub _mod   { my @v = @_; return Math::RiceMath::FiniteFieldsCodes::Poly::_mod(@v) }      ## no critic (Subroutines::ProtectPrivateSubs) -- reuse exact polynomial arithmetic from the preceding port
sub _power { my @v = @_; return Math::RiceMath::FiniteFieldsCodes::Poly::_power(@v) }    ## no critic (Subroutines::ProtectPrivateSubs) -- reuse exact polynomial arithmetic from the preceding port

sub new {
    my ( $class, $field, $modulus ) = @_;
    _invalid( 'modulus', 'each coefficient must be below p' )
        if grep { $_ >= $field->modulus } @{$modulus};
    my $v = _trim( [ @{$modulus} ] );
    _invalid( 'modulus', 'must be monic of degree 1..=32' )
        if @{$v} < 2 || @{$v} > 33 || $v->[-1] != 1;
    return bless { field => $field, m => $#{$v}, modulus => $v }, $class;
}
sub degree { my ($s) = @_; return $s->{m} }

sub _check {
    my ( $s, $element, $name ) = @_;
    _invalid( $name, 'must have m coefficients below p' )
        if @{$element} != $s->{m} || grep { $_ >= $s->{field}->modulus } @{$element};
    return _trim( [ @{$element} ] );
}

sub _room {
    my ( $s, $out, $extra ) = @_;
    my $needed = $s->{m} + $extra;
    ( $ERROR . 'BufferTooSmall' )->throw( name => 'out', needed => $needed ) if @{$out} < $needed;
    return;
}

sub _inv {
    my ( $s, $element ) = @_;
    my $p = $s->{field}->modulus;
    my ( $r, $next, $v, $w ) = ( $s->{modulus}, $element, [], [1] );
    while ( @{$next} ) {
        ## no critic (Subroutines::ProtectPrivateSubs) -- reuse exact polynomial arithmetic from the preceding port
        my ( $q, $rest ) = Math::RiceMath::FiniteFieldsCodes::Poly::_div( $p, $r, $next );
        ( $r, $next, $v, $w ) = (
            $next, $rest, $w, _sum( $p, $v, _mod( $p, _mul( $p, $q, $w ), $s->{modulus} ), -1 )
        );
    }
    ( $ERROR . 'NoInverse' )->throw if @{$r} != 1;
    ## no critic (Subroutines::ProtectPrivateSubs) -- reuse exact polynomial arithmetic from the preceding port
    return _mul( $p, $v, [ Math::RiceMath::FiniteFieldsCodes::Poly::_inverse( $p, $r->[0] ) ] );
}

sub _run {
    my ( $s, $op, $element, @rest ) = @_;
    my $out = pop @rest;
    $element = $s->_check( $element, 'a' );
    $rest[0] = $s->_check( $rest[0], 'b' ) if $op =~ m{\A (?:add|sub|mul) \z}xms;
    $s->_room( $out, 0 );
    my ( $p, $b, $m ) = ( $s->{field}->modulus, $rest[0], $s->{modulus} );
    my %ops = (
        add       => sub { _sum( $p, $element, $b,  1 ) },
        sub       => sub { _sum( $p, $element, $b, -1 ) },
        mul       => sub { _mod( $p, _mul( $p, $element, $b ), $m ) },
        inv       => sub { $s->_inv($element) },
        pow       => sub { _power( $p, $element, $b, $m ) },
        frobenius => sub { _power( $p, $element, $p, $m ) }
    );
    ## no critic (Subroutines::ProtectPrivateSubs) -- reuse exact polynomial arithmetic from the preceding port
    Math::RiceMath::FiniteFieldsCodes::Poly::_write( $ops{$op}->(), $out, 'out' );
    return;
}
sub add { my ( $s, @v ) = @_; return $s->_run( 'add', @v ) }
## no critic (Subroutines::ProhibitBuiltinHomonyms) -- public Rust API name
sub sub       { my ( $s, @v ) = @_; return $s->_run( 'sub',       @v ) }
sub mul       { my ( $s, @v ) = @_; return $s->_run( 'mul',       @v ) }
sub inv       { my ( $s, @v ) = @_; return $s->_run( 'inv',       @v ) }
sub pow       { my ( $s, @v ) = @_; return $s->_run( 'pow',       @v ) }
sub frobenius { my ( $s, @v ) = @_; return $s->_run( 'frobenius', @v ) }

sub _matrix {
    my ( $s, $element, $powers ) = @_;
    $element = $s->_check( $element, 'a' );
    my $p    = $s->{field}->modulus;
    my $v    = $powers ? [1] : $element;
    my @rows = map { [] } 1 .. $s->{m};
    for my $j ( 0 .. $s->{m} - 1 + $powers ) {
        $rows[$_][$j] = $v->[$_] // 0 for 0 .. $s->{m} - 1;
        $v = _mod( $p, _mul( $p, $v, $powers ? $element : [ 0, 1 ] ), $s->{modulus} );
    }
    return \@rows;
}

sub trace {
    my ( $s, $element ) = @_;
    my $r = $s->_matrix( $element, 0 );
    my $v = 0;
    $v = ( $v + $r->[$_][$_] ) % $s->{field}->modulus for 0 .. $s->{m} - 1;
    return $v;
}

sub _eliminate {
    my ( $s, $r, $k, $pivot, $all ) = @_;
    @{$r}[ $k, $pivot ] = @{$r}[ $pivot, $k ];
    my $p    = $s->{field}->modulus;
    my $lead = $r->[$k][$k];
    my $v
        ## no critic (Subroutines::ProtectPrivateSubs) -- reuse exact polynomial arithmetic from the preceding port
        = _mul( $p, $r->[$k], [ Math::RiceMath::FiniteFieldsCodes::Poly::_inverse( $p, $lead ) ] );
    $r->[$k] = [ map { $v->[$_] // 0 } 0 .. $#{ $r->[$k] } ];
    for my $i ( ( $all ? 0 : $k + 1 ) .. $#{$r} ) {
        next if $i == $k;
        my $row = _sum( $p, $r->[$i], _mul( $p, $r->[$k], [ $r->[$i][$k] ] ), -1 );
        $r->[$i] = [ map { $row->[$_] // 0 } 0 .. $#{ $r->[$i] } ];
    }
    return $lead;
}

sub norm {
    my ( $s, $element ) = @_;
    my $r   = $s->_matrix( $element, 0 );
    my $det = 1;
    my $p   = $s->{field}->modulus;
    for my $k ( 0 .. $#{$r} ) {
        my $pivot = first { $r->[$_][$k] } $k .. $#{$r};
        return 0 if !defined $pivot;
        $det = ( $p - $det ) % $p if $pivot != $k;
        $det = _mul( $p, [$det], [ $s->_eliminate( $r, $k, $pivot, 0 ) ] )->[0] // 0;
    }
    return $det;
}

sub min_poly {
    my ( $s, $element, $out ) = @_;
    $s->_check( $element, 'a' );
    $s->_room( $out, 1 );
    my $r = $s->_matrix( $element, 1 );
    for my $k ( 0 .. $s->{m} ) {
        my $pivot = first { $r->[$_][$k] } $k .. $#{$r};
        if ( !defined $pivot ) {
            my @v = ( map { ( $s->{field}->modulus - $r->[$_][$k] ) % $s->{field}->modulus }
                    0 .. $k - 1 );
            ## no critic (Subroutines::ProtectPrivateSubs) -- reuse exact polynomial arithmetic from the preceding port
            return Math::RiceMath::FiniteFieldsCodes::Poly::_write( [ @v, 1 ], $out, 'out' );
        }
        $s->_eliminate( $r, $k, $pivot, 1 );
    }
    return ( $ERROR . 'NoValue' )->throw( reason => 'no dependence found' );
}

sub order {
    my ( $s, $element ) = @_;
    $element = $s->_check( $element, 'a' );
    my $p = $s->{field}->modulus;
    my $e = Math::BigInt->new($p)->bpow( $s->{m} )->bdec;
    ( $ERROR . 'Overflow' )->throw( reason => 'p^m - 1 exceeds u64' )
        if $e >= Math::BigInt->new(2)->bpow(64);
    my $one = sub {
        my ($v) = @_;
        my $r = _power( $p, $element, $v->bstr, $s->{modulus} );
        return @{$r} == 1 && $r->[0] == 1;
    };
    ( $ERROR . 'NoValue' )->throw( reason => 'a^(p^m - 1) must equal one' ) if !$one->($e);
    my $remaining = $e->copy;
    for ( my $q = 2; $q * $q <= $remaining; $q += $q == 2 ? 1 : 2 ) {
        next if !$remaining->copy->bmod($q)->is_zero;
        $remaining->bdiv($q) while $remaining->copy->bmod($q)->is_zero;
        $e->bdiv($q)         while $e->copy->bmod($q)->is_zero && $one->( $e->copy->bdiv($q) );
    }
    $e->bdiv($remaining)
        while $remaining > 1
        && $e->copy->bmod($remaining)->is_zero
        && $one->( $e->copy->bdiv($remaining) );
    return $e;
}
1;
__END__

=head1 NAME

Math::RiceMath::FiniteFieldsCodes::Ext - Quotient algebras over prime fields

=head1 CLASS

C<Math::RiceMath::FiniteFieldsCodes::ExtField->new(field,modulus)> stores field,
m and modulus. Coefficients are lowest first, below p; trimmed modulus is monic
of degree 1..32. Reducible moduli are accepted. C<degree> returns m.
C<add(a,b,out)>, C<sub(a,b,out)>, C<mul(a,b,out)>, C<inv(a,out)>,
C<pow(a,e,out)> and C<frobenius(a,out)> require exactly m input coefficients;
out has at least m entries and its tail is cleared. Exponents span u64.
C<trace(a)> and C<norm(a)> use the multiplication matrix, even for reducible moduli.
C<min_poly(a,out)> writes the least monic annihilator, requires m+1 output entries,
and returns its length. C<order(a)> returns the order dividing p^m-1 (must fit u64).
Errors: C<InvalidInput>, C<BufferTooSmall>, C<NoInverse> for zero divisors,
C<Overflow> and C<NoValue> for undefined orders.

=cut
