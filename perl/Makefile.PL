use strict;
use warnings;
use ExtUtils::MakeMaker qw(WriteMakefile);

WriteMakefile(
    NAME             => 'Math::RiceMath::FiniteFieldsCodes',
    VERSION_FROM     => 'lib/Math/RiceMath/FiniteFieldsCodes.pm',
    ABSTRACT_FROM    => 'lib/Math/RiceMath/FiniteFieldsCodes.pm',
    MIN_PERL_VERSION => '5.020',
    PREREQ_PM        => {},
    TEST_REQUIRES    => { 'Test2::V0' => 0 },
    LICENSE          => 'mit',
    META_ADD         => { license => [qw(mit apache_2_0)] },
);
