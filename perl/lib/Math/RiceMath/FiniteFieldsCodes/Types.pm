package Math::RiceMath::FiniteFieldsCodes::Types;

use strict;
use warnings;

our $VERSION = '0.1.0';

use constant MAX_DEGREE => 64;
use constant MAX_LEN    => MAX_DEGREE + 1;

package Math::RiceMath::FiniteFieldsCodes::Factor;

sub new {
    my ( $class, %arg ) = @_;
    my $self = {
        multiplicity => 0,
        len          => 0,
        coeffs       => [ (0) x Math::RiceMath::FiniteFieldsCodes::Types::MAX_LEN() ],
        %arg,
    };
    return bless $self, $class;
}

sub multiplicity { return $_[0]->{multiplicity} }
sub len          { return $_[0]->{len} }
sub coeffs       { return $_[0]->{coeffs} }

sub poly {
    my ($self) = @_;
    my $len = $self->{len};
    return [] if $len > Math::RiceMath::FiniteFieldsCodes::Types::MAX_LEN();
    return [ @{ $self->{coeffs} }[ 0 .. $len - 1 ] ];
}

package Math::RiceMath::FiniteFieldsCodes::BinaryDecoded;

sub new {
    my ( $class, %arg ) = @_;
    my $self = { codeword => 0, message => 0, errors => 0, %arg };
    return bless $self, $class;
}

sub codeword { return $_[0]->{codeword} }
sub message  { return $_[0]->{message} }
sub errors   { return $_[0]->{errors} }

1;

__END__

=head1 NAME

Math::RiceMath::FiniteFieldsCodes::Types - Shared result types

=head1 SYNOPSIS

    use Math::RiceMath::FiniteFieldsCodes::Types;
    my $f = Math::RiceMath::FiniteFieldsCodes::Factor->new( len => 2, coeffs => [ 1, 1 ] );

=head1 DESCRIPTION

Hash-based classes C<Factor> (C<multiplicity>, C<len>, C<coeffs>) and
C<BinaryDecoded> (C<codeword>, C<message>, C<errors>), with the field names of
the Rust types. The constants C<MAX_DEGREE> (64) and C<MAX_LEN> (65) are
defined here.

=head1 METHODS

=head2 new

Builds an object from named fields; unnamed fields are zero.

=head2 multiplicity

The exponent of the factor, or the degree of its irreducible factors.

=head2 len

The number of coefficients.

=head2 coeffs

The coefficients, lowest degree first, zero from C<len> on.

=head2 poly

The polynomial as an array ref of C<len> coefficients; empty when C<len> is
above C<MAX_LEN>.

=head2 codeword

The codeword the decoder chose.

=head2 message

The message of that codeword.

=head2 errors

The number of differing coordinates.

=cut
