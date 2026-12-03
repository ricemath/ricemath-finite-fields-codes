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

C<new> builds an object from named fields (unnamed fields are zero); each
field has a reader of the same name. C<poly> gives the first C<len>
coefficients as an array ref, empty when C<len> is above C<MAX_LEN>.

=cut
