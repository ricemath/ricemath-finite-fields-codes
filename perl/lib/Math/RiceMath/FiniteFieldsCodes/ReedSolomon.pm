package Math::RiceMath::FiniteFieldsCodes::ReedSolomon;
use strict;
use warnings;
use Exporter qw(import);
use Math::BigInt;
use Math::RiceMath::FiniteFieldsCodes::Poly ();
my $write = Math::RiceMath::FiniteFieldsCodes::Poly->can('_write');
use Math::RiceMath::FiniteFieldsCodes::Error;
my $ERROR   = 'Math::RiceMath::FiniteFieldsCodes::Error::';
my $INVALID = $ERROR . 'InvalidInput';
our $VERSION   = '0.1.0';
our @EXPORT_OK = qw(rs_generator rs_encode rs_syndromes);

sub invalid { my ($n) = @_; return $INVALID->throw( name => $n, reason => 'out of range' ) }

sub product {
    my ( $p, $a, $b ) = @_;
    return $p > 2_147_483_647
        ? 0 + Math::BigInt->new($a)->bmul($b)->bmod($p)->bstr
        : ( $a * $b ) % $p;
}
sub power { my ( $p, $a, $e ) = @_; return 0 + Math::BigInt->new($a)->bmodpow( $e, $p )->bstr }

sub check_code {
    my ( $f, $n, $k, $a ) = @_;
    invalid('n') if $n < 2 || $n > 64;
    invalid('k') if $k < 1 || $k >= $n;
    my ( $p, $v ) = ( $f->modulus, 1 );
    for my $i ( 1 .. $n ) {
        $v = product( $p, $v, $a % $p );
        if ( $v == 1 ) { invalid('alpha') if $i != $n; return $p }
    }
    return invalid('alpha');
}

sub symbols {
    my ( $p, $v, $len, $name ) = @_;
    invalid($name) if @{$v} != $len || grep { $_ < 0 || $_ >= $p } @{$v};
    return;
}

sub room {
    my ( $v, $n ) = @_;
    ( $ERROR . 'BufferTooSmall' )->throw( name => 'out', needed => $n ) if @{$v} < $n;
    return;
}

sub write_out { my ( $v, $out ) = @_; return $write->( $v, $out, 'out' ) }

sub multiply {
    my ( $p, $a, $b ) = @_;
    my @c = (0) x ( @{$a} + @{$b} - 1 );
    for my $i ( 0 .. $#{$a} ) {
        for my $j ( 0 .. $#{$b} ) {
            $c[ $i + $j ] = ( $c[ $i + $j ] + product( $p, $a->[$i], $b->[$j] ) ) % $p;
        }
    }
    return \@c;
}

sub evaluate {
    my ( $p, $a, $x ) = @_;
    my $v = 0;
    for ( reverse @{$a} ) { $v = ( product( $p, $v, $x ) + $_ ) % $p }
    return $v;
}

sub rs_generator {
    my ( $f, $n, $k, $a, $out ) = @_;
    my $p = check_code( $f, $n, $k, $a );
    room( $out, $n - $k + 1 );
    my $g = [1];
    for ( 1 .. $n - $k ) { $g = multiply( $p, $g, [ ( $p - power( $p, $a, $_ ) ) % $p, 1 ] ) }
    return write_out( $g, $out );
}

sub rs_encode {    ## no critic (Subroutines::ProhibitManyArgs) -- preserve the public Rust signature
    my ( $f, $n, $k, $a, $message, $out ) = @_;
    my $p = check_code( $f, $n, $k, $a );
    symbols( $p, $message, $k, 'message' );
    room( $out, $n );
    my @g = (0) x ( $n - $k + 1 );
    rs_generator( $f, $n, $k, $a, \@g );
    my @r = ( (0) x ( $n - $k ), @{$message} );
    for my $i ( reverse $n - $k .. $n - 1 ) {
        my $t = $r[$i];
        for my $j ( 0 .. $#g ) {
            my $at = $i - $#g + $j;
            $r[$at] = ( $r[$at] - product( $p, $t, $g[$j] ) + $p ) % $p;
        }
    }
    write_out( [ ( map { ( $p - $r[$_] ) % $p } 0 .. $n - $k - 1 ), @{$message} ], $out );
    return;
}

sub rs_syndromes {    ## no critic (Subroutines::ProhibitManyArgs) -- preserve the public Rust signature
    my ( $f, $n, $k, $a, $word, $out ) = @_;
    my $p = check_code( $f, $n, $k, $a );
    symbols( $p, $word, $n, 'word' );
    room( $out, $n - $k );
    write_out( [ map { evaluate( $p, $word, power( $p, $a, $_ ) ) } 1 .. $n - $k ], $out );
    return;
}
1;
__END__

=head1 NAME

Math::RiceMath::FiniteFieldsCodes::ReedSolomon - Prime-field Reed-Solomon codes

=head1 FUNCTIONS

C<rs_generator(field,n,k,alpha,out)> returns n-k+1 coefficients of the
narrow-sense generator. C<rs_encode(field,n,k,alpha,message,out)> writes n
symbols, parity first. C<rs_syndromes(field,n,k,alpha,word,out)> writes n-k
syndromes. Buffers are array references and tails are cleared.
The field is Fp, n=2..64, k=1..n-1, alpha has order n; symbols are below p.
Throws C<InvalidInput> or C<BufferTooSmall>. Arithmetic is exact.

=cut
