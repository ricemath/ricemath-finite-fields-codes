# Bibliography

This page lists the works that the methods of the library come from, and the functions that use each one.
A work that nobody read is marked "not read". Its functions stay in the list of gaps until a source is read or a full derivation is written.

Public functions: 104. With an entry: 57. Complete: 26. In the gap list: 78.

## Bose and Ray-Chaudhuri 1960

Key `bose1960`. Bose, R. C., Ray-Chaudhuri, D. K.; (1960); On a class of error correcting binary group codes; Information and Control; volume 3; issue 1; pages 68-79. Checked: no.

- `bch_decode` (see-also; locator missing; not read)

## Cantor and Zassenhaus 1981

Key `cantor1981`. Cantor, D. G., Zassenhaus, H.; (1981); A new algorithm for factoring polynomials over finite fields; Mathematics of Computation; volume 36; issue 154; pages 587-592. Checked: no.

- `equal_degree_factorization` (algorithm; locator missing; not read)
- `factor` (algorithm; locator missing; not read)

## Cooley and Tukey 1965

Key `cooley1965`. Cooley, J. W., Tukey, J. W.; (1965); An algorithm for the machine calculation of complex Fourier series; Mathematics of Computation; volume 19; issue 90; pages 297-301. Checked: no.

- `intt` (see-also; locator missing; not read)
- `ntt` (algorithm; locator missing; not read)

## von zur Gathen and Gerhard 2013

Key `gathen2013`. von zur Gathen, J., Gerhard, J.; (2013); Modern Computer Algebra; Cambridge University Press; edition 3. Checked: no.

- `ExtField::inv` (algorithm; locator missing; not read)
- `convolve_cyclic_mod` (formula; locator missing; not read)
- `convolve_mod` (formula; locator missing; not read)
- `equal_degree_factorization` (see-also; locator missing; not read)
- `factor` (algorithm; locator missing; not read)
- `is_irreducible` (see-also; locator missing; not read)

## Gilbert 1952

Key `gilbert1952`. Gilbert, E. N.; (1952); A comparison of signalling alphabets; Bell System Technical Journal; volume 31; issue 3; pages 504-522. Checked: no.

- `gilbert_varshamov_bound` (formula; locator missing; not read)

## Griesmer 1960

Key `griesmer1960`. Griesmer, J. H.; (1960); A bound for error-correcting codes; IBM Journal of Research and Development; volume 4; issue 5; pages 532-542. Checked: no.

- `griesmer_length` (formula; locator missing; not read)

## Hamming 1950

Key `hamming1950`. Hamming, R. W.; (1950); Error detecting and error correcting codes; Bell System Technical Journal; volume 29; issue 2; pages 147-160. Checked: no.

- `extended_hamming_encode` (see-also; locator missing; not read)
- `hamming_bound` (formula; locator missing; not read)
- `hamming_decode` (algorithm; locator missing; not read)
- `hamming_encode` (algorithm; locator missing; not read)

## Lidl and Niederreiter 1997

Key `lidl1997`. Lidl, R., Niederreiter, H.; (1997); Finite Fields; Cambridge University Press; edition 2. Checked: no.

- `ExtField::min_poly` (algorithm; locator missing; not read)
- `ExtField::norm` (formula; locator missing; not read)
- `ExtField::order` (algorithm; locator missing; not read)
- `ExtField::trace` (formula; locator missing; not read)
- `Fp::inv` (formula; locator missing; not read)
- `Fp::order` (algorithm; locator missing; not read)
- `bch_generator` (see-also; locator missing; not read)
- `count_irreducible` (formula; locator missing; not read)
- `count_primitive` (formula; locator missing; not read)
- `intt` (formula; locator missing; not read)
- `is_prime` (see-also; locator missing; not read)
- `order_of_x` (algorithm; locator missing; not read)

## MacWilliams and Sloane 1977

Key `macwilliams1977`. MacWilliams, F. J., Sloane, N. J. A.; (1977); The Theory of Error-Correcting Codes; North-Holland. Checked: no.

- `bch_encode` (see-also; locator missing; not read)
- `bch_generator` (formula; locator missing; not read)
- `extended_hamming_decode` (algorithm; locator missing; not read)
- `extended_hamming_encode` (algorithm; locator missing; not read)
- `hamming_bound` (see-also; locator missing; not read)
- `qr_generators` (formula; locator missing; not read)

## Massey 1969

Key `massey1969`. Massey, J. L.; (1969); Shift-register synthesis and BCH decoding; IEEE Transactions on Information Theory; volume 15; issue 1; pages 122-127. Checked: no.

- `bch_decode` (algorithm; locator missing; not read)

## Montgomery 1985

Key `montgomery1985`. Montgomery, P. L.; (1985); Modular multiplication without trial division; Mathematics of Computation; volume 44; issue 170; pages 519-521. Checked: no.

- `Fp::pow` (algorithm; locator missing; not read)

## Plotkin 1960

Key `plotkin1960`. Plotkin, M.; (1960); Binary codes with specified minimum distance; IRE Transactions on Information Theory; volume 6; issue 4; pages 445-450. Checked: no.

- `plotkin_bound` (formula; locator missing; not read)

## Rabin 1980

Key `rabin1980`. Rabin, M. O.; (1980); Probabilistic algorithms in finite fields; SIAM Journal on Computing; volume 9; issue 2; pages 273-280. Checked: no.

- `is_irreducible` (algorithm; locator missing; not read)

## Singleton 1964

Key `singleton1964`. Singleton, R. C.; (1964); Maximum distance q-nary codes; IEEE Transactions on Information Theory; volume 10; issue 2; pages 116-118. Checked: no.

- `singleton_bound` (formula; locator missing; not read)

## Functions in the gap list

- `ExtField::inv`: no source was read: gathen2013 have read = none
- `ExtField::min_poly`: no source was read: lidl1997 have read = none
- `ExtField::norm`: no source was read: lidl1997 have read = none
- `ExtField::order`: no source was read: lidl1997 have read = none
- `ExtField::trace`: no source was read: lidl1997 have read = none
- `Factor::poly`: next part
- `Fp::inv`: no source was read: lidl1997 have read = none
- `Fp::order`: no source was read: lidl1997 have read = none
- `Fp::pow`: no source was read: montgomery1985 have read = none
- `Gf2m::add`: next part
- `Gf2m::fill_tables`: next part
- `Gf2m::inv`: next part
- `Gf2m::m`: next part
- `Gf2m::mul`: next part
- `Gf2m::mul_tables`: next part
- `Gf2m::new`: next part
- `Gf2m::order`: next part
- `Gf2m::polynomial`: next part
- `Gf2m::pow`: next part
- `add`: next part
- `bch_decode`: no source was read: massey1969, bose1960 have read = none
- `bch_generator`: no source was read: macwilliams1977, lidl1997 have read = none
- `convolve_cyclic_mod`: no source was read: gathen2013 have read = none
- `convolve_mod`: no source was read: gathen2013 have read = none
- `count_irreducible`: no source was read: lidl1997 have read = none
- `count_primitive`: no source was read: lidl1997 have read = none
- `degree`: next part
- `derivative`: next part
- `distinct_degree_factorization`: next part
- `div_rem`: next part
- `equal_degree_factorization`: no source was read: cantor1981, gathen2013 have read = none
- `eval`: next part
- `extended_hamming_decode`: no source was read: macwilliams1977 have read = none
- `extended_hamming_encode`: no source was read: hamming1950, macwilliams1977 have read = none
- `factor`: no source was read: gathen2013, cantor1981 have read = none
- `gcd`: next part
- `gilbert_varshamov_bound`: no source was read: gilbert1952 have read = none
- `griesmer_length`: no source was read: griesmer1960 have read = none
- `hamming_bound`: no source was read: hamming1950, macwilliams1977 have read = none
- `hamming_decode`: no source was read: hamming1950 have read = none
- `hamming_encode`: no source was read: hamming1950 have read = none
- `intt`: no source was read: cooley1965, lidl1997 have read = none
- `is_irreducible`: no source was read: rabin1980, gathen2013 have read = none
- `is_prime`: no source was read: lidl1997 have read = none
- `krawtchouk`: next part
- `macwilliams`: next part
- `monic`: next part
- `mul`: next part
- `mul_mod`: next part
- `ntt`: no source was read: cooley1965 have read = none
- `order_of_x`: no source was read: lidl1997 have read = none
- `plotkin_bound`: no source was read: plotkin1960 have read = none
- `pow_mod`: next part
- `qr_generators`: no source was read: macwilliams1977 have read = none
- `rem`: next part
- `rm1_decode_ml`: next part
- `rm1_decode_soft`: next part
- `rm_decode`: next part
- `rm_dimension`: next part
- `rm_encode`: next part
- `rm_generator`: next part
- `rs2m_decode`: next part
- `rs2m_decode_bytes`: next part
- `rs2m_encode`: next part
- `rs2m_encode_bytes`: next part
- `rs2m_generator`: next part
- `rs2m_syndromes`: next part
- `rs2m_syndromes_bytes`: next part
- `rs_decode`: next part
- `rs_decode_erasures`: next part
- `rs_encode`: next part
- `rs_generator`: next part
- `rs_syndromes`: next part
- `scale`: next part
- `singleton_bound`: no source was read: singleton1964 have read = none
- `squarefree_factorization`: next part
- `sub`: next part
- `weight_distribution`: next part
