package Math::RiceMath::FiniteFieldsCodes::Weights;

use strict;
use warnings;
use Exporter qw(import);
use Math::BigInt;
use Math::RiceMath::FiniteFieldsCodes::Error;

our $VERSION   = '0.1.0';
our @EXPORT_OK = qw(weight_distribution krawtchouk macwilliams);

my $ERROR = 'Math::RiceMath::FiniteFieldsCodes::Error::';
my $I_MAX = Math::BigInt->new(2)->bpow(127)->bdec;
my $I_MIN = Math::BigInt->new(2)->bpow(127)->bneg;
my $U_MAX = Math::BigInt->new(2)->bpow(128)->bdec;

sub _invalid {
    my ( $name, $reason ) = @_;
    return ( $ERROR . 'InvalidInput' )->throw( name => $name, reason => $reason );
}

sub _room {
    my ( $out, $needed ) = @_;
    ( $ERROR . 'BufferTooSmall' )->throw( name => 'out', needed => $needed ) if @{$out} < $needed;
    return;
}

sub _fit {
    my ($v) = @_;
    return $v if $v->bcmp($I_MIN) >= 0 && $v->bcmp($I_MAX) <= 0;
    return ( $ERROR . 'Overflow' )->throw( reason => 'weight arithmetic' );
}

sub weight_distribution {
    my ( $field, $n, $k, $generator, $out ) = @_;
    my $p = $field->modulus;
    _invalid( 'n', 'must be in 1..=64' ) if $n < 1 || $n > 64;
    _invalid( 'k', 'must be in 1..=n' ) if $k < 1 || $k > $n;
    my $messages = 1;
    for ( 1 .. $k ) {
        $messages *= $p;
        _invalid( 'k', 'too many messages' ) if $messages > 1 << 24;
    }
    if ( @{$generator} != $k * $n || grep { $_ >= $p } @{$generator} ) {
        _invalid( 'generator', 'must have k*n entries below p' );
    }
    _room( $out, $n + 1 );
    @{$out} = (0) x @{$out};
    my @rows = map { my $r = $_ * $n; [ @{$generator}[ $r .. $r + $n - 1 ] ] } 0 .. $k - 1;
    my ( @digit, @word ) = ( (0) x $k );
    @word = (0) x $n;
    for ( 1 .. $messages ) {
        $out->[ scalar grep { $_ } @word ]++;
        for my $r ( 0 .. $k - 1 ) {
            my $row = $rows[$r];
            $word[$_] = ( $word[$_] + $row->[$_] ) % $p for 0 .. $n - 1;
            last if ++$digit[$r] < $p;
            $digit[$r] = 0;
        }
    }
    return;
}

sub _binomials {
    my ($n) = @_;
    my @c = ( [1] );
    for my $i ( 1 .. $n ) {
        $c[$i] = [ 1, ( map { $c[ $i - 1 ][ $_ - 1 ] + ( $c[ $i - 1 ][$_] // 0 ) } 1 .. $i - 1 ), 1 ];
    }
    return \@c;
}

sub _kraw {
    my ( $q, $n, $j, $x, $c, $pw ) = @_;
    my $sum = Math::BigInt->bzero;
    my ( $lo, $hi ) = ( $j > $n - $x ? $j - ( $n - $x ) : 0, $j < $x ? $j : $x );
    for my $s ( $lo .. $hi ) {
        my $term = _fit( $pw->[ $j - $s ]->copy->bmul( $c->[$x][$s] ) );
        $term = _fit( $term->bmul( $c->[ $n - $x ][ $j - $s ] ) );
        $sum  = _fit( $s % 2 ? $sum->bsub($term) : $sum->badd($term) );
    }
    return $sum;
}

sub _powers {
    my ( $q, $n ) = @_;
    return [ map { Math::BigInt->new( $q - 1 )->bpow($_) } 0 .. $n ];
}

sub _check_range {
    my ( $q, $n ) = @_;
    _invalid( 'q', 'must be at least 2' ) if $q < 2;
    _invalid( 'n', 'must be at most 64' ) if $n > 64;
    return;
}

sub krawtchouk {
    my ( $q, $n, $j, $x ) = @_;
    _check_range( $q, $n );
    _invalid( 'j', 'must be at most n' ) if $j > $n;
    _invalid( 'x', 'must be at most n' ) if $x > $n;
    return _kraw( $q, $n, $j, $x, _binomials($n), _powers( $q, $n ) );
}

sub macwilliams {
    my ( $q, $n, $k, $a, $out ) = @_;
    _check_range( $q, $n );
    my $total = Math::BigInt->bzero;
    my $size  = Math::BigInt->new($q)->bpow($k);
    $total->badd($_) for @{$a};
    if ( @{$a} != $n + 1 || $size->bcmp($U_MAX) > 0 || $total->bcmp($size) != 0 ) {
        _invalid( 'a', 'must be a distribution of size q^k' );
    }
    _room( $out, $n + 1 );
    _fit($size);
    @{$out} = (0) x @{$out};
    my ( $c, $pw ) = ( _binomials($n), _powers( $q, $n ) );
    for my $j ( 0 .. $n ) {
        my $sum = Math::BigInt->bzero;
        for my $i ( 0 .. $n ) {
            my $term = _fit( _kraw( $q, $n, $j, $i, $c, $pw )->bmul( $a->[$i] ) );
            $sum = _fit( $sum->badd($term) );
        }
        _invalid( 'a', 'must be a distribution of size q^k' ) if $sum->is_neg || !$sum->copy->bmod($size)->is_zero;
        my $value = $sum->bdiv($size);
        ( $ERROR . 'Overflow' )->throw( reason => 'weight arithmetic' ) if $value->bcmp( Math::BigInt->new(2)->bpow(64) ) >= 0;
        $out->[$j] = $value->bstr;
    }
    return;
}

1;

__END__

=head1 NAME

Math::RiceMath::FiniteFieldsCodes::Weights - Weight distribution, Krawtchouk values, MacWilliams transform

=head1 SYNOPSIS

    weight_distribution( $field, 3, 2, [ 1, 1, 0, 0, 1, 1 ], \@out );
    my $value = krawtchouk( 2, 7, 3, 0 );
    macwilliams( 2, 3, 2, [ 1, 0, 3, 0 ], \@dual );

=head1 DESCRIPTION

Port of C<src/weights.rs>. C<weight_distribution(field, n, k, generator, out)> counts the
C<p^k> messages by codeword weight. C<krawtchouk(q, n, j, x)> returns a C<Math::BigInt>
checked to the C<i128> range. C<macwilliams(q, n, k, a, out)> fills C<out> with the dual
distribution; C<out> entries are exact decimal strings of the C<u64> value.
Errors: C<InvalidInput> (C<n>, C<k>, C<generator>, C<q>, C<j>, C<x>, C<a>),
C<BufferTooSmall> (C<out>), C<Overflow>.

=cut
