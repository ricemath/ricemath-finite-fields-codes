package Math::RiceMath::FiniteFieldsCodes;

use strict;
use warnings;
use Exporter                                 qw(import);
use Math::RiceMath::FiniteFieldsCodes::Error ();
use Math::RiceMath::FiniteFieldsCodes::Types ();
use Math::RiceMath::FiniteFieldsCodes::Field qw(is_prime);

our $VERSION   = '0.1.0';
our @EXPORT_OK = qw(is_prime);

1;

__END__

=head1 NAME

Math::RiceMath::FiniteFieldsCodes - Pure-Perl finite fields and coding theory

=head1 SYNOPSIS

    use Math::RiceMath::FiniteFieldsCodes ();

=head1 DESCRIPTION

This distribution provides the pure-Perl port of RiceMath finite fields and
codes. This initial distribution skeleton exports no functions. Runtime
requirements are limited to the Perl core, with Perl 5.20 or newer.

=head1 LICENSE

MIT OR Apache-2.0

Copyright Kevin J. Rice.

=cut
