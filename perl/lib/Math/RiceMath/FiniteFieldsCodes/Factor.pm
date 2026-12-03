package Math::RiceMath::FiniteFieldsCodes::Factor;

use strict;
use warnings;
use Exporter qw(import);
use Math::BigInt;
use Math::RiceMath::FiniteFieldsCodes::Error;
use Math::RiceMath::FiniteFieldsCodes::Poly;
use Math::RiceMath::FiniteFieldsCodes::Sqfree qw(squarefree_factorization distinct_degree_factorization);

our $VERSION   = '0.1.0';
our @EXPORT_OK = qw(equal_degree_factorization factor);

my $ERROR   = 'Math::RiceMath::FiniteFieldsCodes::Error::';
my $check   = \&Math::RiceMath::FiniteFieldsCodes::Poly::_check;
my $trim    = \&Math::RiceMath::FiniteFieldsCodes::Poly::_trim;
my $mul     = \&Math::RiceMath::FiniteFieldsCodes::Poly::_mul;
my $div     = \&Math::RiceMath::FiniteFieldsCodes::Poly::_div;
my $mod     = \&Math::RiceMath::FiniteFieldsCodes::Poly::_mod;
my $gcd     = \&Math::RiceMath::FiniteFieldsCodes::Poly::_gcd;
my $pow     = \&Math::RiceMath::FiniteFieldsCodes::Poly::_power;
my $sum     = \&Math::RiceMath::FiniteFieldsCodes::Poly::_sum;
my $inverse = \&Math::RiceMath::FiniteFieldsCodes::Poly::_inverse;
my $write   = \&Math::RiceMath::FiniteFieldsCodes::Sqfree::_write_parts;
my $GAMMA   = Math::BigInt->from_hex('0x9E3779B97F4A7C15');
my $M1      = Math::BigInt->from_hex('0xBF58476D1CE4E5B9');
my $M2      = Math::BigInt->from_hex('0x94D049BB133111EB');
my $MASK    = Math::BigInt->from_hex('0xFFFFFFFFFFFFFFFF');

sub _next {
    my ($state) = @_;
    ${$state} = ( ${$state} + $GAMMA )->band($MASK);
    my $z = ${$state}->copy;
    $z = $z->copy->bxor( $z->copy->brsft(30) )->bmul($M1)->band($MASK);
    $z = $z->copy->bxor( $z->copy->brsft(27) )->bmul($M2)->band($MASK);
    return $z->copy->bxor( $z->copy->brsft(31) );
}

sub _trial {
    my ( $p, $u, $d, $state ) = @_;
    my $a = $trim->( [ map { _next($state)->bmod($p)->numify } 1 .. $#{$u} ] );
    my $b = $p == 2 ? [] : [1];
    for my $i ( 0 .. $d - 1 ) {
        $b = $p == 2 ? $sum->( $p, $b, $a, 1 ) : $mod->( $p, $mul->( $p, $b, $a ), $u );
        $a = $pow->( $p, $a, $p, $u ) if $i + 1 < $d;
    }
    $b = $sum->( $p, $pow->( $p, $b, ( $p - 1 ) / 2, $u ), [1], -1 ) if $p != 2;
    return $gcd->( $p, $b, $u );
}

sub _split {
    my ( $p, $h, $d, $state, $parts, $multiplicity ) = @_;
    my @stack = ($h);
    while (@stack) {
        my $u = pop @stack;
        if ( $#{$u} == $d ) {
            push @{$parts}, [ $multiplicity, $u ];
            next;
        }
        my $g = _trial( $p, $u, $d, $state );
        if ( @{$g} > 1 && @{$g} < @{$u} ) {
            my ($q) = $div->( $p, $u, $g );
            push @stack, $g, $q;
        }
        else { push @stack, $u }
    }
    return;
}

sub _compare {
    my ( $x, $y ) = @_;
    for my $i ( reverse 0 .. $#{$x} ) {
        return $x->[$i] <=> $y->[$i] if $x->[$i] != $y->[$i];
    }
    return 0;
}

sub _finish {
    my ( $parts, $out ) = @_;
    my @sorted = sort { @{ $a->[1] } <=> @{ $b->[1] } or _compare( $a->[1], $b->[1] ) } @{$parts};
    return $write->( \@sorted, $out );
}

sub _invalid {
    my ( $name, $reason ) = @_;
    return ( $ERROR . 'InvalidInput' )->throw( name => $name, reason => $reason );
}

sub equal_degree_factorization {
    my ( $field, $f, $d, $out ) = @_;
    my $p      = $field->modulus;
    my $t      = $check->( $p, $f, 'f', 1 );
    my $degree = $#{$t};
    _invalid( 'f', 'must be nonconstant' ) if $degree == 0;
    _invalid( 'd', 'must divide the degree of f' ) if $d == 0 || $d > $degree || $degree % $d;
    my @groups = (undef) x 11;
    my $count  = distinct_degree_factorization( $field, $t, \@groups );
    if ( $count != 1 || $groups[0]{multiplicity} != $d ) {
        _invalid( 'f', 'all irreducible factors must have degree d' );
    }
    ( $ERROR . 'BufferTooSmall' )->throw( name => 'out', needed => $degree / $d ) if @{$out} < $degree / $d;
    my ( @parts, $state ) = ();
    $state = Math::BigInt->bzero;
    _split( $p, $mul->( $p, $t, [ $inverse->( $p, $t->[-1] ) ] ), $d, \$state, \@parts, 1 );
    return _finish( \@parts, $out );
}

sub factor {
    my ( $field, $f, $out ) = @_;
    my $p     = $field->modulus;
    my $t     = $check->( $p, $f, 'f', 1 );
    my @free  = (undef) x 11;
    my $count = squarefree_factorization( $field, $t, \@free );
    my ( @parts, $state ) = ();
    $state = Math::BigInt->bzero;
    for my $g ( @free[ 0 .. $count - 1 ] ) {
        my @groups = (undef) x 11;
        my $n      = distinct_degree_factorization( $field, $g->{poly}, \@groups );
        for my $h ( @groups[ 0 .. $n - 1 ] ) {
            _split( $p, $h->{poly}, $h->{multiplicity}, \$state, \@parts, $g->{multiplicity} );
        }
    }
    return _finish( \@parts, $out );
}

1;

__END__

=head1 NAME

Math::RiceMath::FiniteFieldsCodes::Factor - Complete factorization over GF(p)

=head1 SYNOPSIS

    my @out = (undef) x 70;
    my $count = factor( $field, [ 1, 0, 1 ], \@out );

=head1 DESCRIPTION

Port of C<src/factor.rs> (Cantor-Zassenhaus with the splitmix64 trial sequence of the Rust code).
C<factor(field, f, out)> and C<equal_degree_factorization(field, f, d, out)> fill C<out>
with hash refs C<{ poly, multiplicity }> ordered by degree, then by the lower coefficients,
and return the count. Errors: C<InvalidInput> (C<f> or C<d>), C<BufferTooSmall> (C<out>).

=cut
