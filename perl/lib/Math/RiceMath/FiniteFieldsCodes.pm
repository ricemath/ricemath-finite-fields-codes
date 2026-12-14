package Math::RiceMath::FiniteFieldsCodes;

use strict;
use warnings;
use Exporter                                 qw(import);
use Math::RiceMath::FiniteFieldsCodes::Error ();
use Math::RiceMath::FiniteFieldsCodes::Types ();
use Math::RiceMath::FiniteFieldsCodes::Field qw(is_prime);

our $VERSION = 'v0.1.1';
use Math::RiceMath::FiniteFieldsCodes::Poly
    qw(degree add sub scale mul div_rem rem monic gcd eval derivative mul_mod pow_mod);
use Math::RiceMath::FiniteFieldsCodes::Bch
    qw(bch_generator bch_dimension bch_encode bch_syndromes qr_generators cyclic_encode);
use Math::RiceMath::FiniteFieldsCodes::BchDecode qw(bch_decode);
use Math::RiceMath::FiniteFieldsCodes::Bounds
    qw(sphere_volume singleton_bound hamming_bound gilbert_varshamov_bound plotkin_bound griesmer_length);
use Math::RiceMath::FiniteFieldsCodes::Ext ();
use Math::RiceMath::FiniteFieldsCodes::Hamming
    qw(hamming_encode hamming_syndrome hamming_decode extended_hamming_encode extended_hamming_decode);
use Math::RiceMath::FiniteFieldsCodes::Irreducible
    qw(is_irreducible order_of_x is_primitive first_irreducible first_primitive count_irreducible count_primitive);
use Math::RiceMath::FiniteFieldsCodes::ReedMuller
    qw(rm_dimension rm_generator rm_encode rm_decode rm1_decode_ml rm1_decode_soft);
use Math::RiceMath::FiniteFieldsCodes::ReedSolomon qw(rs_generator rs_encode rs_syndromes);
use Math::RiceMath::FiniteFieldsCodes::RsDecode    qw(rs_decode rs_decode_erasures);
use Math::RiceMath::FiniteFieldsCodes::Sqfree
    qw(squarefree_factorization distinct_degree_factorization);
use Math::RiceMath::FiniteFieldsCodes::Factor  qw(equal_degree_factorization factor);
use Math::RiceMath::FiniteFieldsCodes::Weights qw(weight_distribution krawtchouk macwilliams);
our @EXPORT_OK = (
    @Math::RiceMath::FiniteFieldsCodes::Sqfree::EXPORT_OK,
    @Math::RiceMath::FiniteFieldsCodes::Factor::EXPORT_OK,
    @Math::RiceMath::FiniteFieldsCodes::Weights::EXPORT_OK,
    @Math::RiceMath::FiniteFieldsCodes::Field::EXPORT_OK,
    @Math::RiceMath::FiniteFieldsCodes::Poly::EXPORT_OK,
    @Math::RiceMath::FiniteFieldsCodes::Bch::EXPORT_OK,
    @Math::RiceMath::FiniteFieldsCodes::BchDecode::EXPORT_OK,
    @Math::RiceMath::FiniteFieldsCodes::Bounds::EXPORT_OK,
    @Math::RiceMath::FiniteFieldsCodes::Hamming::EXPORT_OK,
    @Math::RiceMath::FiniteFieldsCodes::ReedMuller::EXPORT_OK,
    @Math::RiceMath::FiniteFieldsCodes::ReedSolomon::EXPORT_OK,
    @Math::RiceMath::FiniteFieldsCodes::RsDecode::EXPORT_OK,
    @Math::RiceMath::FiniteFieldsCodes::Irreducible::EXPORT_OK
);

1;

__END__

=head1 NAME

Math::RiceMath::FiniteFieldsCodes - Pure-Perl finite fields and coding theory

=head1 SYNOPSIS

    use Math::RiceMath::FiniteFieldsCodes ();

=head1 DESCRIPTION

Pure-Perl finite fields and coding theory: primality, polynomials, binary BCH/QR codes.
See the ReedMuller, ReedSolomon and RsDecode POD for the eleven Reed code APIs.
See the Sqfree, Factor and Weights POD for the seven factoring and weight APIs.
See the Hamming and Irreducible POD for the twelve Hamming and polynomial APIs.
See the Poly, Bch, BchDecode, Bounds and Ext POD for signatures. Requires only the Perl core, Perl 5.20 or newer.

=head1 LICENSE

MIT OR Apache-2.0

Copyright Kevin J. Rice.

=cut
