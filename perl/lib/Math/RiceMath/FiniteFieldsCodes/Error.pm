package Math::RiceMath::FiniteFieldsCodes::Error;

use strict;
use warnings;
use Carp qw(croak);

our $VERSION = '0.1.0';

use overload
    q{""}    => sub { $_[0]->message },
    q{bool}  => sub {1},
    fallback => 1;

sub new {
    my ( $class, %arg ) = @_;
    my $self = { kind => $class->_kind, %arg };
    return bless $self, $class;
}

sub throw {
    my ( $class, %arg ) = @_;
    return croak( $class->new(%arg) );
}

sub kind { return $_[0]->{kind} }

sub _kind {
    my ($class) = @_;
    my ($kind) = $class =~ m{ ([^:]+) \z }xms;
    return $kind;
}

sub message { return 'error' }

package Math::RiceMath::FiniteFieldsCodes::Error::InvalidInput;
our @ISA = ('Math::RiceMath::FiniteFieldsCodes::Error');
sub name   { return $_[0]->{name} }
sub reason { return $_[0]->{reason} }
sub message { return "invalid input $_[0]->{name}: $_[0]->{reason}" }

package Math::RiceMath::FiniteFieldsCodes::Error::BufferTooSmall;
our @ISA = ('Math::RiceMath::FiniteFieldsCodes::Error');
sub name   { return $_[0]->{name} }
sub needed { return $_[0]->{needed} }
sub message { return "output $_[0]->{name} is too short: $_[0]->{needed} entries needed" }

package Math::RiceMath::FiniteFieldsCodes::Error::NoInverse;
our @ISA = ('Math::RiceMath::FiniteFieldsCodes::Error');
sub message { return 'no inverse' }

package Math::RiceMath::FiniteFieldsCodes::Error::NoValue;
our @ISA = ('Math::RiceMath::FiniteFieldsCodes::Error');
sub reason { return $_[0]->{reason} }
sub message { return "no value: $_[0]->{reason}" }

package Math::RiceMath::FiniteFieldsCodes::Error::Overflow;
our @ISA = ('Math::RiceMath::FiniteFieldsCodes::Error');
sub reason { return $_[0]->{reason} }
sub message { return "overflow: $_[0]->{reason}" }

package Math::RiceMath::FiniteFieldsCodes::Error::DecodingFailure;
our @ISA = ('Math::RiceMath::FiniteFieldsCodes::Error');
sub message { return 'no codeword within the correction radius' }

1;

__END__

=head1 NAME

Math::RiceMath::FiniteFieldsCodes::Error - Error classes of the port

=head1 SYNOPSIS

    use Math::RiceMath::FiniteFieldsCodes::Error;
    Math::RiceMath::FiniteFieldsCodes::Error::InvalidInput->throw(
        name => 'p', reason => 'must be a prime' );

=head1 DESCRIPTION

The base class has one subclass for each variant of the Rust C<Error>:
C<InvalidInput>, C<BufferTooSmall>, C<NoInverse>, C<NoValue>, C<Overflow>
and C<DecodingFailure>. An object stringifies to the text of the Rust
C<Display>.

=head1 METHODS

=head2 new

Builds an error object from named fields.

=head2 throw

Builds an error object and dies with it.

=head2 kind

The variant name.

=head2 message

The text of the error.

=head2 name

The argument name (C<InvalidInput>, C<BufferTooSmall>).

=head2 reason

The reason (C<InvalidInput>, C<NoValue>, C<Overflow>).

=head2 needed

The number of entries needed (C<BufferTooSmall>).

=cut
