package Math::RiceMath::FiniteFieldsCodes::ReedMuller;
use strict;
use warnings;
use Exporter qw(import);
use Math::RiceMath::FiniteFieldsCodes::Types;
my $ERROR   = 'Math::RiceMath::FiniteFieldsCodes::Error::';
my $INVALID = $ERROR . 'InvalidInput';
our $VERSION   = '0.1.0';
our @EXPORT_OK = qw(rm_dimension rm_generator rm_encode rm_decode rm1_decode_ml rm1_decode_soft);

sub _bad    { my ($n) = @_; return $INVALID->throw( name => $n, reason => 'out of range' ) }
sub _fail   { return ( $ERROR . 'DecodingFailure' )->throw }
sub _weight { my ($w) = @_; return unpack '%32b*', pack 'Q', $w }

sub _masks {
    my ( $r, $m ) = @_;
    _bad('m') if $m < 1 || $m > 6;
    _bad('r') if $r < 0 || $r > $m;
    my @v;
    for my $s ( 0 .. $r ) {
        push @v, map { oct '0b' . reverse sprintf "%0${m}b", $_ }
            grep { _weight($_) == $s } reverse 0 .. ( 1 << $m ) - 1;
    }
    return @v;
}

sub _row {
    my ( $mask, $m ) = @_;
    my $v = 0;
    for ( 0 .. ( 1 << $m ) - 1 ) { $v |= 1 << $_ if ( $_ & $mask ) == $mask }
    return $v;
}
sub rm_dimension { my @args = @_; return scalar _masks(@args) }

sub rm_generator {
    my ( $r, $m, $rows ) = @_;
    my @v = _masks( $r, $m );
    ( $ERROR . 'BufferTooSmall' )->throw( name => 'rows', needed => scalar @v ) if @{$rows} < @v;
    @{$rows} = ( map( { _row( $_, $m ) } @v ), (0) x ( @{$rows} - @v ) );
    return scalar @v;
}

sub rm_encode {
    my ( $r, $m, $message ) = @_;
    my @v = _masks( $r, $m );
    $message = 0 + $message;
    _bad('message') if $message < 0 || ( @v < 64 && $message >> @v );
    my $w = 0;
    for ( 0 .. $#v ) { $w ^= _row( $v[$_], $m ) if ( $message >> $_ ) & 1 }
    return $w;
}
sub _word { my ( $m, $w ) = @_; _bad('word') if $w < 0 || ( $m < 6 && $w >> ( 1 << $m ) ); return }

sub _decoded {
    my ( $c, $msg, $w ) = @_;
    return Math::RiceMath::FiniteFieldsCodes::BinaryDecoded->new(
        codeword => $c,
        message  => $msg,
        errors   => _weight( $c ^ $w )
    );
}

sub _vote {
    my ( $mask, $m, $w ) = @_;
    my $ones = 0;
    for my $base ( 0 .. ( 1 << $m ) - 1 ) {
        next if $base & $mask;
        my $vote = 0;
        for ( grep { ( $_ & $mask ) == $_ } 0 .. ( 1 << $m ) - 1 ) {
            $vote ^= ( $w >> ( $base | $_ ) ) & 1;
        }
        $ones += $vote;
    }
    my $total = 1 << ( $m - _weight($mask) );
    _fail() if $ones * 2 == $total;
    return $ones * 2 > $total;
}

sub rm_decode {
    my ( $r, $m, $word ) = @_;
    my @v = _masks( $r, $m );
    $word = 0 + $word;
    _word( $m, $word );
    my ( $w, $message ) = ( $word, 0 );
    for my $s ( reverse 0 .. $r ) {
        my $adjust = 0;
        for my $t ( 0 .. $#v ) {
            next if _weight( $v[$t] ) != $s;
            if ( _vote( $v[$t], $m, $w ) ) { $message |= 1 << $t; $adjust ^= _row( $v[$t], $m ) }
        }
        $w ^= $adjust;
    }
    return _decoded( rm_encode( $r, $m, $message ), $message, $word );
}

sub _transform {
    my ( $m, $word, $s ) = @_;
    for my $h ( map { 1 << $_ } 0 .. $m - 1 ) {
        for ( my $b = 0; $b < 1 << $m; $b += 2 * $h ) {
            for my $i ( $b .. $b + $h - 1 ) {
                my ( $x, $y ) = @{$s}[ $i, $i + $h ];
                @{$s}[ $i, $i + $h ] = ( $x + $y, $x - $y );
            }
        }
    }
    my ( $best, $message, $score ) = ( 0, 0, -( 1 << 30 ) );
    for my $msg ( 0 .. ( 2 << $m ) - 1 ) {
        my $c = rm_encode( 1, $m, $msg );
        my $v = $msg & 1 ? -$s->[ $msg >> 1 ] : $s->[ $msg >> 1 ];
        if ( $v > $score || ( $v == $score && $c < $best ) ) {
            ( $best, $message, $score ) = ( $c, $msg, $v );
        }
    }
    return _decoded( $best, $message, $word );
}

sub rm1_decode_ml {
    my ( $m, $word ) = @_;
    _masks( 1, $m );
    $word = 0 + $word;
    _word( $m, $word );
    my @s = map { ( ( $word >> $_ ) & 1 ) ? -1 : 1 } 0 .. ( 1 << $m ) - 1;
    return _transform( $m, $word, \@s );
}

sub rm1_decode_soft {
    my ( $m, $soft ) = @_;
    _masks( 1, $m );
    _bad('soft') if @{$soft} != ( 1 << $m ) || grep { abs($_) > 1 << 20 } @{$soft};
    my $w = 0;
    for ( 0 .. $#{$soft} ) { $w |= 1 << $_ if $soft->[$_] < 0 }
    return _transform( $m, $w, [ @{$soft} ] );
}
1;
__END__

=head1 NAME

Math::RiceMath::FiniteFieldsCodes::ReedMuller - Binary Reed-Muller codes

=head1 FUNCTIONS

C<rm_dimension(r,m)> counts rows; C<rm_generator(r,m,rows)> writes them, clears the tail and returns
the dimension. C<rm_encode(r,m,message)> XORs monomial rows in degree then lexicographic order.
C<rm_decode(r,m,word)> uses Reed majority votes. C<rm1_decode_ml(m,word)> and
C<rm1_decode_soft(m,soft)> use Hadamard correlation, choosing the least codeword on ties. Positive
soft values favor zero; magnitudes are at most 2^20. All decoders return BinaryDecoded (codeword,
message, errors). m=1..6, r=0..m; messages and words fit dimension and length respectively. Throws
C<InvalidInput>, C<BufferTooSmall>, C<DecodingFailure> (tied votes).

=cut
