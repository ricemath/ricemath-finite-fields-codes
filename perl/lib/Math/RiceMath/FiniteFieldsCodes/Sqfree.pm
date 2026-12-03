package Math::RiceMath::FiniteFieldsCodes::Sqfree;

use strict;
use warnings;
use Exporter qw(import);
use Math::RiceMath::FiniteFieldsCodes::Error;
use Math::RiceMath::FiniteFieldsCodes::Poly;

our $VERSION   = '0.1.0';
our @EXPORT_OK = qw(squarefree_factorization distinct_degree_factorization);

my $ERROR = 'Math::RiceMath::FiniteFieldsCodes::Error::';
my $check   = \&Math::RiceMath::FiniteFieldsCodes::Poly::_check;
my $trim    = \&Math::RiceMath::FiniteFieldsCodes::Poly::_trim;
my $mul     = \&Math::RiceMath::FiniteFieldsCodes::Poly::_mul;
my $div     = \&Math::RiceMath::FiniteFieldsCodes::Poly::_div;
my $mod     = \&Math::RiceMath::FiniteFieldsCodes::Poly::_mod;
my $gcd     = \&Math::RiceMath::FiniteFieldsCodes::Poly::_gcd;
my $pow     = \&Math::RiceMath::FiniteFieldsCodes::Poly::_power;
my $sum     = \&Math::RiceMath::FiniteFieldsCodes::Poly::_sum;
my $inverse = \&Math::RiceMath::FiniteFieldsCodes::Poly::_inverse;

sub _quot { my ( $p, $v, $w ) = @_; my ($q) = $div->( $p, $v, $w ); return $q }

sub _derivative {
    my ( $p, $v ) = @_;
    return $trim->( [ map { ( $_ * $v->[$_] ) % $p } 1 .. $#{$v} ] );
}

sub _write_parts {
    my ( $parts, $out ) = @_;
    my $count = @{$parts};
    ( $ERROR . 'BufferTooSmall' )->throw( name => 'out', needed => $count ) if @{$out} < $count;
    @{$out} = map { { poly => [], multiplicity => 0 } } @{$out};
    for my $i ( 0 .. $count - 1 ) {
        $out->[$i] = { poly => $parts->[$i][1], multiplicity => $parts->[$i][0] };
    }
    return $count;
}

sub _add_part {
    my ( $p, $part, $label, $g ) = @_;
    $part->{$label} = exists $part->{$label} ? $mul->( $p, $part->{$label}, $g ) : $g;
    return;
}

sub _sorted {
    my ($part) = @_;
    return [ map { [ $_, $part->{$_} ] } sort { $a <=> $b } keys %{$part} ];
}

sub squarefree_factorization {
    my ( $field, $f, $out ) = @_;
    my $p = $field->modulus;
    my $t = $check->( $p, $f, 'f', 1 );
    my ( $cur, $k, %part ) = ( $mul->( $p, $t, [ $inverse->( $p, $t->[-1] ) ] ), 1 );
    while ( @{$cur} > 1 ) {
        my $c = $gcd->( $p, $cur, _derivative( $p, $cur ) );
        my ( $w, $i ) = ( _quot( $p, $cur, $c ), 1 );
        while ( @{$w} > 1 ) {
            my $y = $gcd->( $p, $w, $c );
            my $z = _quot( $p, $w, $y );
            _add_part( $p, \%part, $i * $k, $z ) if @{$z} > 1;
            ( $i, $w, $c ) = ( $i + 1, $y, _quot( $p, $c, $y ) );
        }
        last if @{$c} < 2;
        $cur = [ map { $c->[ $_ * $p ] } 0 .. int( $#{$c} / $p ) ];
        $k *= $p;
    }
    return _write_parts( _sorted( \%part ), $out );
}

sub distinct_degree_factorization {
    my ( $field, $f, $out ) = @_;
    my $p = $field->modulus;
    my $g = $check->( $p, $f, 'f', 1 );
    if ( @{$g} > 1 && @{ $gcd->( $p, $g, _derivative( $p, $g ) ) } > 1 ) {
        ( $ERROR . 'InvalidInput' )->throw( name => 'f', reason => 'must be square-free' );
    }
    $g = $mul->( $p, $g, [ $inverse->( $p, $g->[-1] ) ] );
    my ( $x, %part, $d ) = ( [ 0, 1 ] );
    my $h = $mod->( $p, $x, $g );
    while ( $#{$g} >= 2 * ( ++$d ) ) {
        $h = $pow->( $p, $h, $p, $g );
        my $e = $gcd->( $p, $sum->( $p, $h, $x, -1 ), $g );
        next if @{$e} < 2;
        _add_part( $p, \%part, $d, $e );
        $g = _quot( $p, $g, $e );
        $h = $mod->( $p, $h, $g );
    }
    _add_part( $p, \%part, $#{$g}, $g ) if @{$g} > 1;
    return _write_parts( _sorted( \%part ), $out );
}

1;

__END__

=head1 NAME

Math::RiceMath::FiniteFieldsCodes::Sqfree - Square-free and distinct-degree factorization over GF(p)

=head1 SYNOPSIS

    my @out = (undef) x 11;
    my $count = squarefree_factorization( $field, [ 2, 0, 4, 1 ], \@out );

=head1 DESCRIPTION

Port of C<src/sqfree.rs>. Each function takes C<(field, f, out)>, with C<f> an array
ref of coefficients (lowest degree first), and fills C<out> with hash refs
C<{ poly, multiplicity }>, unused entries C<< { poly => [], multiplicity => 0 } >>.
It returns the count of parts.

=head1 FUNCTIONS

C<squarefree_factorization> gives the monic square-free parts with their exponent.
C<distinct_degree_factorization> gives, for a square-free C<f>, the product of the
irreducible factors of each degree (C<multiplicity> is that degree).
Errors: C<InvalidInput> (C<f>), C<BufferTooSmall> (C<out>).

=cut
