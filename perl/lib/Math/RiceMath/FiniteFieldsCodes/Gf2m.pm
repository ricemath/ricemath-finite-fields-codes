package Math::RiceMath::FiniteFieldsCodes::Gf2m;
use strict;
use warnings;
use Exporter                                       qw(import);
use Math::RiceMath::FiniteFieldsCodes::ReedSolomon ();
our $VERSION   = 'v0.1.2';
our @EXPORT_OK = qw(
    gf2m_add gf2m_mul gf2m_pow gf2m_inv gf2m_fill_tables gf2m_mul_tables
    rs2m_generator rs2m_encode rs2m_syndromes rs2m_decode
    rs2m_encode_bytes rs2m_syndromes_bytes rs2m_decode_bytes
);
my ( $invalid, $room, $write )
    = map { Math::RiceMath::FiniteFieldsCodes::ReedSolomon->can($_) } qw(invalid room write_out);
my %CACHE;

sub _whole {
    my ( $name, $v, $max ) = @_;
    $invalid->($name) if !defined $v || $v !~ /\A\d+\z/xms || $v > $max;
    return 0 + $v;
}

# The field: exp doubled (so a sum of two logs needs no reduction) and log.
sub _field {
    my ( $m, $poly ) = @_;
    $m    = _whole( 'm',          $m,    16 );
    $poly = _whole( 'polynomial', $poly, 0xFFFFFFFF );
    $invalid->('m')          if $m < 2;
    $invalid->('polynomial') if ( $poly >> $m ) != 1 || !( $poly & 1 );
    return $CACHE{"$m,$poly"} //= _build( $m, $poly );
}

sub _build {
    my ( $m, $poly ) = @_;
    my ( $order, $v, @exp, @log ) = ( ( 1 << $m ) - 1, 1 );
    for my $i ( 0 .. $order - 1 ) {
        $invalid->('polynomial') if $i && $v == 1;    # x is not primitive
        ( $exp[$i], $log[$v] ) = ( $v, $i );
        $v <<= 1;
        $v ^= $poly if $v >> $m;
    }
    $invalid->('polynomial') if $v != 1;
    $log[0] = 0;
    push @exp, @exp;
    return { m => $m, order => $order, size => $order + 1, exp => \@exp, log => \@log };
}

sub _symbol {
    my ( $f, $name, $v ) = @_;
    return _whole( $name, $v, $f->{order} );
}

sub _times {
    my ( $f, $sa, $sb ) = @_;
    return 0 if !$sa || !$sb;
    return $f->{exp}[ $f->{log}[$sa] + $f->{log}[$sb] ];
}

sub _alpha { my ( $f, $e ) = @_; return $f->{exp}[ $e % $f->{order} ] }

sub gf2m_add {
    my ( $m, $poly, $sa, $sb ) = @_;
    my $f = _field( $m, $poly );
    return _symbol( $f, 'a', $sa ) ^ _symbol( $f, 'b', $sb );
}

sub gf2m_mul {
    my ( $m, $poly, $sa, $sb ) = @_;
    my $f = _field( $m, $poly );
    return _times( $f, _symbol( $f, 'a', $sa ), _symbol( $f, 'b', $sb ) );
}

sub gf2m_pow {
    my ( $m, $poly, $sa, $e ) = @_;
    my $f = _field( $m, $poly );
    $sa = _symbol( $f, 'a', $sa );
    $e  = _whole( 'e', $e, 18_446_744_073_709_551_615 );
    return 1 if !$e;
    return 0 if !$sa;
    return $f->{exp}[ ( $f->{log}[$sa] * ( $e % $f->{order} ) ) % $f->{order} ];
}

sub _inverse {
    my ( $f, $sa ) = @_;
    return Math::RiceMath::FiniteFieldsCodes::Error::NoInverse->throw if !$sa;
    return $f->{exp}[ $f->{order} - $f->{log}[$sa] ];
}

sub gf2m_inv {
    my ( $m, $poly, $sa ) = @_;
    my $f = _field( $m, $poly );
    return _inverse( $f, _symbol( $f, 'a', $sa ) );
}

sub gf2m_fill_tables {
    my ( $m, $poly, $exp, $log ) = @_;
    my $f = _field( $m, $poly );
    $room->( $exp, $f->{order} );
    $room->( $log, $f->{size} );
    $write->( [ @{ $f->{exp} }[ 0 .. $f->{order} - 1 ] ], $exp );
    $write->( $f->{log},                                  $log );
    return;
}

sub gf2m_mul_tables {    ## no critic (Subroutines::ProhibitManyArgs) -- shared public Rust signatures
    my ( $m, $poly, $exp, $log, $x, $y ) = @_;
    my $f = _field( $m, $poly );
    ( $x, $y ) = ( _symbol( $f, 'a', $x ), _symbol( $f, 'b', $y ) );
    $invalid->('exp') if @{$exp} < $f->{order} || @{$log} <= $f->{order};
    return 0          if !$x                   || !$y;
    return $exp->[ ( $log->[$x] + $log->[$y] ) % $f->{order} ];
}

sub _code {
    my ( $f, $n, $k, $first ) = @_;
    $n = _whole( 'n', $n, $f->{order} );
    $invalid->('n') if $n < 2;
    $k = _whole( 'k', $k, $n );
    $invalid->('k') if $k < 1 || $k >= $n;
    $first = _whole( 'first_root', $first, $f->{order} );
    $invalid->('first_root') if $first >= $f->{order};
    return ( $n, $k, $first, $n - $k );
}

sub _symbols {
    my ( $f, $name, $v, $len ) = @_;
    $invalid->($name) if ref $v ne 'ARRAY' || @{$v} != $len;
    _symbol( $f, $name, $_ ) for @{$v};
    return;
}

sub _generator {
    my ( $f, $parity, $first ) = @_;
    my @g = (1);
    for my $i ( 0 .. $parity - 1 ) {
        my $root = _alpha( $f, $first + $i );
        my @next = (0) x ( @g + 1 );
        for my $j ( 0 .. $#g ) {
            $next[ $j + 1 ] ^= $g[$j];
            $next[$j] ^= _times( $f, $g[$j], $root );
        }
        @g = @next;
    }
    return \@g;
}

sub rs2m_generator {
    my ( $m, $poly, $parity, $first, $out ) = @_;
    my $f = _field( $m, $poly );
    $parity = _whole( 'parity', $parity, $f->{order} );
    $invalid->('parity') if $parity < 1 || $parity >= $f->{order};
    $first = _whole( 'first_root', $first, $f->{order} );
    $invalid->('first_root') if $first >= $f->{order};
    $room->( $out, $parity + 1 );
    $write->( _generator( $f, $parity, $first ), $out );
    return $parity + 1;
}

sub rs2m_encode {    ## no critic (Subroutines::ProhibitManyArgs) -- shared public Rust signatures
    my ( $m, $poly, $n, $k, $first, $message, $out ) = @_;
    my $f = _field( $m, $poly );
    ( $n, $k, $first, my $parity ) = _code( $f, $n, $k, $first );
    _symbols( $f, 'message', $message, $k );
    $room->( $out, $n );
    my $g = _generator( $f, $parity, $first );
    my @r = (0) x $parity;
    for my $i ( reverse 0 .. $k - 1 ) {
        my $feedback = $message->[$i] ^ $r[ $parity - 1 ];
        for my $j ( reverse 0 .. $parity - 1 ) {
            $r[$j] = ( $j ? $r[ $j - 1 ] : 0 ) ^ _times( $f, $feedback, $g->[$j] );
        }
    }
    $write->( [ @r, @{$message} ], $out );
    return;
}

sub _horner {
    my ( $f, $poly, $x ) = @_;
    my $v = 0;
    $v = _times( $f, $v, $x ) ^ $_ for reverse @{$poly};
    return $v;
}

sub _syndromes {
    my ( $f, $parity, $first, $word ) = @_;
    return [ map { _horner( $f, $word, _alpha( $f, $first + $_ ) ) } 0 .. $parity - 1 ];
}

sub rs2m_syndromes {    ## no critic (Subroutines::ProhibitManyArgs) -- shared public Rust signatures
    my ( $m, $poly, $n, $k, $first, $word, $out ) = @_;
    my $f = _field( $m, $poly );
    ( $n, $k, $first, my $parity ) = _code( $f, $n, $k, $first );
    _symbols( $f, 'word', $word, $n );
    $room->( $out, $parity );
    $write->( _syndromes( $f, $parity, $first, $word ), $out );
    return;
}

sub _locator {
    my ( $f, $s, $gamma ) = @_;
    my @loc      = @{$gamma};
    my @previous = @loc;
    my $erased   = $#loc;
    my ( $length, $shift, $prior ) = ( $erased, 1, 1 );
    for my $i ( $erased .. $#{$s} ) {
        my $d = $s->[$i];
        for my $j ( 1 .. $length ) { $d ^= _times( $f, $loc[$j] // 0, $s->[ $i - $j ] // 0 ) }
        if ( !$d ) { $shift++; next }
        my @old   = map { $_ // 0 } @loc;
        my $scale = _times( $f, $d, _inverse( $f, $prior ) );
        for my $j ( 0 .. $#previous ) {
            $loc[ $j + $shift ]
                = ( $loc[ $j + $shift ] // 0 ) ^ _times( $f, $scale, $previous[$j] );
        }
        if ( 2 * $length <= $i + $erased ) {
            ( $length, $prior, $shift ) = ( $i + 1 + $erased - $length, $d, 1 );
            @previous = @old;
        }
        else { $shift++ }
    }
    pop @loc while @loc && !$loc[-1];
    _fail() if 2 * $length > @{$s} + $erased || $#loc != $length;
    return [ map { $_ // 0 } @loc ];
}

sub _fail { return Math::RiceMath::FiniteFieldsCodes::Error::DecodingFailure->throw }

sub _eval {
    my ( $f, $p, $x ) = @_;
    my $v = 0;
    $v = _times( $f, $v, $x ) ^ $_ for reverse @{$p};
    return $v;
}

# Corrected word and the number of changed symbols; dies with DecodingFailure when none is in reach.
sub _coefficient {
    my ( $f, $lambda, $s, $i ) = @_;
    my $v = 0;
    $v ^= _times( $f, $lambda->[$_], $s->[ $i - $_ ] )
        for 0 .. ( $i < $#{$lambda} ? $i : $#{$lambda} );
    return $v;
}

sub _decode {    ## no critic (Subroutines::ProhibitManyArgs) -- internal, shared signature
    my ( $f, $n, $first, $word, $erasures, $parity ) = @_;
    my $s = _syndromes( $f, $parity, $first, $word );
    return ( [ @{$word} ], 0 ) if !grep {$_} @{$s};
    my @gamma = (1);
    for my $e ( @{$erasures} ) {
        my $x    = _alpha( $f, $e );
        my @next = @gamma;
        push @next, 0;
        $next[ $_ + 1 ] ^= _times( $f, $x, $gamma[$_] ) for 0 .. $#gamma;
        @gamma = @next;
    }
    my $lambda = _locator( $f, $s, \@gamma );
    my @omega  = map { _coefficient( $f, $lambda, $s, $_ ) } 0 .. $parity - 1;
    my @out    = @{$word};
    my ( $roots, $changed ) = ( 0, 0 );
    for my $j ( 0 .. $n - 1 ) {
        my $xinv = _alpha( $f, $f->{order} - ( $j % $f->{order} ) );
        next if _eval( $f, $lambda, $xinv );
        $roots++;
        my $deriv = 0;
        for ( my $d = 1; $d <= $#{$lambda}; $d += 2 ) {
            $deriv ^= _times( $f, $lambda->[$d],
                _alpha( $f, $f->{order} - ( $j % $f->{order} ) * ( $d - 1 ) ) );
        }
        _fail() if !$deriv;
        my $value = _times( $f, _eval( $f, \@omega, $xinv ), _inverse( $f, $deriv ) );
        $value = _times( $f, $value, _alpha( $f, $j * ( 1 - $first ) + $f->{order} * $first ) )
            if $value;
        $out[$j] ^= $value;
        $changed++ if $value;
    }
    _fail() if $roots != $#{$lambda} || grep {$_} @{ _syndromes( $f, $parity, $first, \@out ) };
    return ( \@out, $changed );
}

sub rs2m_decode {    ## no critic (Subroutines::ProhibitManyArgs) -- shared public Rust signatures
    my ( $m, $poly, $n, $k, $first, $word, $erasures, $out ) = @_;
    my $f = _field( $m, $poly );
    ( $n, $k, $first, my $parity ) = _code( $f, $n, $k, $first );
    _symbols( $f, 'word', $word, $n );
    $invalid->('erasures') if ref $erasures ne 'ARRAY' || @{$erasures} > $parity;
    my %seen;
    for my $e ( @{$erasures} ) {
        $invalid->('erasures') if _whole( 'erasures', $e, $n ) >= $n || $seen{$e}++;
    }
    $room->( $out, $n );
    my ( $fixed, $changed ) = _decode( $f, $n, $first, $word, $erasures, $parity );
    $write->( $fixed, $out );
    return $changed;
}

sub _byte_field {
    my ( $m, $poly ) = @_;
    my $f = _field( $m, $poly );
    $invalid->('field') if $f->{m} != 8;
    return $f;
}

sub rs2m_encode_bytes {    ## no critic (Subroutines::ProhibitManyArgs) -- shared public Rust signatures
    my @v = @_;
    _byte_field( @v[ 0, 1 ] );
    return rs2m_encode(@v);
}

sub rs2m_syndromes_bytes {    ## no critic (Subroutines::ProhibitManyArgs) -- shared public Rust signatures
    my @v = @_;
    _byte_field( @v[ 0, 1 ] );
    return rs2m_syndromes(@v);
}

sub rs2m_decode_bytes {    ## no critic (Subroutines::ProhibitManyArgs) -- shared public Rust signatures
    my @v = @_;
    _byte_field( @v[ 0, 1 ] );
    return rs2m_decode(@v);
}
1;

=head1 NAME

Math::RiceMath::FiniteFieldsCodes::Gf2m - GF(2^m) arithmetic and Reed-Solomon codes over GF(2^m)

=head1 SYNOPSIS

    use strict;
    use warnings;
    use Math::RiceMath::FiniteFieldsCodes::Gf2m qw(gf2m_mul rs2m_encode);

See L<Math::RiceMath::FiniteFieldsCodes> for the call forms, limits and examples.

=head1 DESCRIPTION

Fields of 2^m symbols (m = 2 to 16) given by a primitive polynomial (a bit mask with bit m set).
This module is part of L<Math::RiceMath::FiniteFieldsCodes>.
It is pure Perl and needs no module outside the Perl core.

C<gf2m_add(m,poly,a,b)>, C<gf2m_mul>, C<gf2m_pow(m,poly,a,e)> and C<gf2m_inv(m,poly,a)> return one symbol.
C<gf2m_fill_tables(m,poly,\@exp,\@log)> writes 2^m-1 and 2^m entries;
C<gf2m_mul_tables(m,poly,\@exp,\@log,a,b)> multiplies with them.
C<rs2m_generator(m,poly,parity,first_root,\@out)> writes parity+1 coefficients, lowest power first.
C<rs2m_encode(m,poly,n,k,first_root,\@message,\@out)> writes n symbols, parity first;
C<rs2m_syndromes(m,poly,n,k,first_root,\@word,\@out)> writes n-k syndromes;
C<rs2m_decode(m,poly,n,k,first_root,\@word,\@erasures,\@out)> writes the corrected word and returns the number of changed symbols.
The C<_bytes> functions take the same arguments with m = 8 and byte values.
Exact; throws C<InvalidInput>, C<NoInverse>, C<BufferTooSmall> and C<DecodingFailure>.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>

=head1 LICENSE

MIT OR Apache-2.0

Copyright (c) Kevin J. Rice.

=cut
