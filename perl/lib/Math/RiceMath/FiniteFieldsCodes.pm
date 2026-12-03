package Math::RiceMath::FiniteFieldsCodes;

use strict;
use warnings;
use Exporter                                 qw(import);
use Math::RiceMath::FiniteFieldsCodes::Error ();
use Math::RiceMath::FiniteFieldsCodes::Types ();
use Math::RiceMath::FiniteFieldsCodes::Field qw(is_prime);

our $VERSION = '0.1.0';
use Math::RiceMath::FiniteFieldsCodes::Poly
    qw(degree add sub scale mul div_rem rem monic gcd eval derivative mul_mod pow_mod);
use Math::RiceMath::FiniteFieldsCodes::Bch
    qw(bch_generator bch_dimension bch_encode bch_syndromes qr_generators cyclic_encode);
our @EXPORT_OK = (
    @Math::RiceMath::FiniteFieldsCodes::Field::EXPORT_OK,
    @Math::RiceMath::FiniteFieldsCodes::Poly::EXPORT_OK,
    @Math::RiceMath::FiniteFieldsCodes::Bch::EXPORT_OK
);

1;

__END__

=head1 NAME

Math::RiceMath::FiniteFieldsCodes - Pure-Perl finite fields and coding theory

=head1 SYNOPSIS

    use Math::RiceMath::FiniteFieldsCodes ();

=head1 DESCRIPTION

This distribution provides the pure-Perl port of RiceMath finite fields and
codes. Optional exports include primality, dense polynomial arithmetic, and
binary BCH and quadratic residue codes. See the Poly and Bch module POD for
individual signatures. Polynomial output arrays are caller-owned. Runtime
requirements are limited to the Perl core, with Perl 5.20 or newer.

=head1 LICENSE

MIT OR Apache-2.0

Copyright Kevin J. Rice.

=cut
