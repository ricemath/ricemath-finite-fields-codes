package Math::RiceMath::FiniteFieldsCodes::Ntt;

use strict;
use warnings;
use Exporter qw(import);
use Math::RiceMath::FiniteFieldsCodes::Error;

our $VERSION   = 'v0.1.2';
our @EXPORT_OK = qw(ntt intt convolve_mod ntt_root convolve_cyclic_mod);

my $ERROR = 'Math::RiceMath::FiniteFieldsCodes::Error::';

# A product of two values below 2**32 needs 64-bit integers. Without them
# every call reports Overflow, so no result is ever a rounded float.
my $EXACT = ~0 >= 18_446_744_073_709_551_615;

sub _invalid {
    my ( $name, $reason ) = @_;
    return ( $ERROR . 'InvalidInput' )->throw( name => $name, reason => $reason );
}

sub _exact {
    return if $EXACT;
    return ( $ERROR . 'Overflow' )->throw( reason => 'needs 64-bit integers' );
}

# A value is a plain decimal integer below p; a float or a text such as 1e20 is rejected, never rounded.
sub _values {
    my ( $name, $p, $list ) = @_;
    for my $x ( @{$list} ) {
        _invalid( $name, 'every value must be below the modulus' )
            if !defined $x || $x !~ m{\A (?:0|[1-9]\d{0,9}) \z}xms || $x >= $p;
    }
    return;
}

sub _length {
    my ( $p, $n, $name ) = @_;
    _invalid( $name, 'length must be a power of two' ) if $n == 0 || ( $n & ( $n - 1 ) ) != 0;
    _invalid( $name, 'length does not divide p - 1' )  if ( $p - 1 ) % $n != 0;
    return;
}

sub _pow {
    my ( $p, $sqase, $exp ) = @_;
    my ( $acc, $sq ) = ( 1 % $p, $sqase % $p );
    while ( $exp > 0 ) {
        $acc = $acc * $sq % $p if $exp & 1;
        $sq  = $sq * $sq % $p;
        $exp >>= 1;
    }
    return $acc;
}

sub _check_root {
    my ( $p, $n, $root ) = @_;
    _invalid( 'root', 'must be below the modulus' )
        if !defined $root || $root !~ m{\A (?:0|[1-9]\d{0,9}) \z}xms || $root >= $p;
    my $ok = $n == 1 ? $root == 1 : _pow( $p, $root, $n / 2 ) == $p - 1;
    _invalid( 'root', 'is not a primitive root of unity of the length' ) if !$ok;
    return;
}

sub _transform {
    my ( $p, $data, $root ) = @_;
    my $n = @{$data};
    my $j = 0;
    for my $i ( 1 .. $n - 1 ) {
        my $bit = $n >> 1;
        while ( $j & $bit ) { $j ^= $bit; $bit >>= 1 }
        $j ^= $bit;
        @{$data}[ $i, $j ] = @{$data}[ $j, $i ] if $i < $j;
    }
    for ( my $len = 2; $len <= $n; $len <<= 1 ) {
        my $w_len = _pow( $p, $root, $n / $len );
        my $half  = $len >> 1;
        for ( my $start = 0; $start < $n; $start += $len ) {
            my $w = 1;
            for my $k ( 0 .. $half - 1 ) {
                my $u = $data->[ $start + $k ];
                my $v = $data->[ $start + $k + $half ] * $w % $p;
                $data->[ $start + $k ]         = ( $u + $v ) % $p;
                $data->[ $start + $k + $half ] = ( $u + $p - $v ) % $p;
                $w                             = $w * $w_len % $p;
            }
        }
    }
    return;
}

sub _inverse_scaled {
    my ( $p, $data, $root ) = @_;
    my $n = @{$data};
    _transform( $p, $data, _pow( $p, $root, $p - 2 ) );
    my $scale = _pow( $p, $n, $p - 2 );
    $_ = $_ * $scale % $p for @{$data};
    return;
}

sub _checked {
    my ( $field, $data, $root ) = @_;
    _exact();
    my $p = $field->modulus;
    _length( $p, scalar @{$data}, 'data' );
    _values( 'data', $p, $data );
    _check_root( $p, scalar @{$data}, $root );
    return $p;
}

sub ntt {
    my ( $field, $data, $root ) = @_;
    my $p = _checked( $field, $data, $root );
    _transform( $p, $data, $root );
    return;
}

sub intt {
    my ( $field, $data, $root ) = @_;
    my $p = _checked( $field, $data, $root );
    _inverse_scaled( $p, $data, $root );
    return;
}

sub _primitive_root {
    my ($p) = @_;
    return 1 if $p == 2;
    my @factors;
    my $m = $p - 1;
    for ( my $q = 2; $q * $q <= $m; $q++ ) {
        next if $m % $q;
        push @factors, $q;
        $m /= $q while $m % $q == 0;
    }
    push @factors, $m if $m > 1;
    for my $g ( 2 .. $p - 1 ) {
        return $g if !grep { _pow( $p, $g, ( $p - 1 ) / $_ ) == 1 } @factors;
    }
    return 1;
}

sub convolve_mod {
    my ( $field, $a, $b, $out, $scratch ) = @_;
    _exact();
    my $p = $field->modulus;
    _invalid( 'a', 'must not be empty' ) if !@{$a};
    _invalid( 'b', 'must not be empty' ) if !@{$b};
    _values( 'a', $p, $a );
    _values( 'b', $p, $b );
    my $m = @{$a} + @{$b} - 1;
    my $n = 1;
    $n <<= 1 while $n < $m;
    eval { _length( $p, $n, 'n' ); 1 }
        or _invalid( 'n', 'transform length must divide p - 1' );

    for my $pair ( [ 'out', $out ], [ 'scratch', $scratch ] ) {
        ( $ERROR . 'BufferTooSmall' )->throw( name => $pair->[0], needed => $n )
            if @{ $pair->[1] } < $n;
    }
    my $root = _pow( $p, _primitive_root($p), ( $p - 1 ) / $n );
    my @x    = ( @{$a}, (0) x ( $n - @{$a} ) );
    my @y    = ( @{$b}, (0) x ( $n - @{$b} ) );
    _transform( $p, \@x, $root );
    _transform( $p, \@y, $root );
    $x[$_] = $x[$_] * $y[$_] % $p for 0 .. $n - 1;
    _inverse_scaled( $p, \@x, $root );
    @{$out}[ 0 .. $n - 1 ]     = @x;
    @{$scratch}[ 0 .. $n - 1 ] = @y;
    return $m;
}

sub ntt_root {
    my ( $field, $n ) = @_;
    _exact();
    my $p = $field->modulus;
    eval { _length( $p, $n, 'n' ); 1 }
        or _invalid( 'n', 'must be a power of two that divides p - 1' );
    return _pow( $p, _primitive_root($p), ( $p - 1 ) / $n );
}

sub convolve_cyclic_mod {
    my ( $field, $a, $b, $out, $scratch ) = @_;
    _exact();
    my $p = $field->modulus;
    my $n = @{$a};
    eval { _length( $p, $n, 'a' ); 1 }
        or _invalid( 'a', 'length must be a power of two that divides p - 1' );
    _invalid( 'b', 'length must equal the length of a' ) if @{$b} != $n;
    _values( 'a', $p, $a );
    _values( 'b', $p, $b );

    for my $pair ( [ 'out', $out ], [ 'scratch', $scratch ] ) {
        ( $ERROR . 'BufferTooSmall' )->throw( name => $pair->[0], needed => $n )
            if @{ $pair->[1] } < $n;
    }
    my $root = ntt_root( $field, $n );
    my @x    = @{$a};
    my @y    = @{$b};
    _transform( $p, \@x, $root );
    _transform( $p, \@y, $root );
    $x[$_] = $x[$_] * $y[$_] % $p for 0 .. $n - 1;
    _inverse_scaled( $p, \@x, $root );
    @{$out}[ 0 .. $n - 1 ]     = @x;
    @{$scratch}[ 0 .. $n - 1 ] = @y;
    return $n;
}

1;

__END__

=head1 NAME

Math::RiceMath::FiniteFieldsCodes::Ntt - Number-theoretic transform in GF(p)

=head1 SYNOPSIS

    use Math::RiceMath::FiniteFieldsCodes::Ntt qw(ntt intt convolve_mod);
    my $f    = Math::RiceMath::FiniteFieldsCodes::Fp->new(17);
    my @data = ( 1, 2, 3, 4 );
    ntt( $f, \@data, 4 );    # @data is now (10, 7, 15, 6)

=head1 DESCRIPTION

Native Perl code, written from the mathematics. Every value is an integer below
C<p> (unitless). A product of two such values needs 64-bit integers; when Perl
has none, each function throws C<Overflow>. A value that is not a plain decimal
integer below C<p> (a float, or a number above C<p>) is C<InvalidInput>, never
rounded.

=head1 FUNCTIONS

=head2 ntt

C<ntt($field, \@data, $root)> replaces C<@data> by its transform. The length is a
power of two that divides C<p - 1>, and C<$root> has order exactly that length.
Throws C<InvalidInput> named C<data> or C<root>.

=head2 intt

C<intt($field, \@data, $root)> undoes C<ntt> in place, with the same root and the
same errors.

=head2 convolve_mod

C<convolve_mod($field, \@a, \@b, \@out, \@scratch)> writes the product of the two
polynomials to C<@out> and returns its length C<len(a) + len(b) - 1>. C<@out> and
C<@scratch> need room for C<n> values, C<n> the power of two at or above that
length. Throws C<InvalidInput> named C<a>, C<b> or C<n>, or C<BufferTooSmall>
named C<out> or C<scratch>.

=head2 ntt_root

C<ntt_root($field, $n)> returns a primitive C<n>-th root of unity mod C<p>, a field
element. C<$n> is a power of two that divides C<p - 1>. Throws C<InvalidInput> named C<n>.

=head2 convolve_cyclic_mod

C<convolve_cyclic_mod($field, \@a, \@b, \@out, \@scratch)> writes the cyclic
convolution of two sequences of equal length C<n> to C<@out> and returns C<n>.
C<n> is a power of two that divides C<p - 1>. C<@out> and C<@scratch> need room for
C<n> values. Throws C<InvalidInput> named C<a> or C<b>, or C<BufferTooSmall> named
C<out> or C<scratch>.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>

=head1 LICENSE

MIT OR Apache-2.0

Copyright (c) Kevin J. Rice.

=cut
