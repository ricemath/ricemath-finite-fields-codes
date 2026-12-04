/* Function, Excel id, shape, help and argument help. Integers of 64 bits use raw double bits. */
#ifndef XLL_NEW_SHAPES
#define XLL_NEW_SHAPES
#define XLL_TYPE_u_u "QB$"
#define XLL_ARITY_u_u 1
#define XLL_TYPE_uuu_w "QBBB$"
#define XLL_ARITY_uuu_w 3
#define XLL_TYPE_uuu_u "QBBB$"
#define XLL_ARITY_uuu_u 3
#define XLL_TYPE_uuuw_w "QBBBB$"
#define XLL_ARITY_uuuw_w 4
#define XLL_TYPE_uuuw_Acxc2 "QBBBB$"
#define XLL_ARITY_uuuw_Acxc2 4
#define XLL_TYPE_u_q "QB$"
#define XLL_ARITY_u_q 1
#define XLL_TYPE_uww_w "QBBB$"
#define XLL_ARITY_uww_w 3
#define XLL_TYPE_uuuw_b "QBBBB$"
#define XLL_ARITY_uuuw_b 4
#define XLL_TYPE_uuu_h "QBBB$"
#define XLL_ARITY_uuu_h 3
#define XLL_TYPE_uu_h "QBB$"
#define XLL_ARITY_uu_h 2
#define XLL_TYPE_uuw_w "QBBB$"
#define XLL_ARITY_uuw_w 3
#define XLL_TYPE_uw_w "QBB$"
#define XLL_ARITY_uw_w 2
#define XLL_TYPE_uw_u "QBB$"
#define XLL_ARITY_uw_u 2
#define XLL_TYPE_uw_b "QBB$"
#define XLL_ARITY_uw_b 2
#define XLL_TYPE_up_i "QBQ$"
#define XLL_ARITY_up_i 2
#define XLL_TYPE_up_w "QBQ$"
#define XLL_ARITY_up_w 2
#define XLL_TYPE_uz_P "QBB$"
#define XLL_ARITY_uz_P 2
#define XLL_TYPE_uz_h "QBB$"
#define XLL_ARITY_uz_h 2
#define XLL_TYPE_uz_w "QBB$"
#define XLL_ARITY_uz_w 2
#define XLL_TYPE_uu_u "QBB$"
#define XLL_ARITY_uu_u 2
#define XLL_TYPE_uu_W "QBB$"
#define XLL_ARITY_uu_W 2
#define XLL_TYPE_uuw_b "QBBB$"
#define XLL_ARITY_uuw_b 3
#define XLL_TYPE_us_b "QBQ$"
#define XLL_ARITY_us_b 2
#define XLL_TYPE_uzzu_P "QBBBB$"
#define XLL_ARITY_uzzu_P 4
#define XLL_TYPE_uzzup_Ab "QBBBBQ$"
#define XLL_ARITY_uzzup_Ab 5
#define XLL_TYPE_uzzup_Abmc "QBBBBQ$"
#define XLL_ARITY_uzzup_Abmc 5
#define XLL_TYPE_uzzup_D "QBBBBQ$"
#define XLL_ARITY_uzzup_D 5
#define XLL_TYPE_uzzupe_D "QBBBBQQ$"
#define XLL_ARITY_uzzupe_D 6
#define XLL_TYPE_up_F "QBQ$"
#define XLL_ARITY_up_F 2
#define XLL_TYPE_upz_F "QBQB$"
#define XLL_ARITY_upz_F 3
#define XLL_TYPE_uzzp_Vbp1 "QBBBQ$"
#define XLL_ARITY_uzzp_Vbp1 4
#define XLL_TYPE_uuuu_j "QBBBB$"
#define XLL_ARITY_uuuu_j 4
#define XLL_TYPE_uzuv_Vbp1 "QBBBQ$"
#define XLL_ARITY_uzuv_Vbp1 4
#endif
UDF(is_prime, IS_PRIME, u_u, "Test primality of an unsigned 32-bit integer; out is 0 or 1 (dimensionless).", "n", "n: unsigned integer, dimensionless.", "", "", "", "", "")
UDF(bch_generator, BCH_GENERATOR, uuu_w, "BCH generator polynomial bit mask of the narrow-sense code over GF(2^m); out is a bit mask (dimensionless).", "m,prim,t", "m: unsigned integer, dimensionless.", "prim: unsigned integer, dimensionless.", "t: unsigned integer, dimensionless.", "", "", "")
UDF(bch_dimension, BCH_DIMENSION, uuu_u, "BCH message length k of the narrow-sense code; out is a count (dimensionless).", "m,prim,t", "m: unsigned integer, dimensionless.", "prim: unsigned integer, dimensionless.", "t: unsigned integer, dimensionless.", "", "", "")
UDF(bch_encode, BCH_ENCODE, uuuw_w, "Systematic BCH encoding of a message bit mask; out is a codeword bit mask (dimensionless).", "m,prim,t,message", "m: unsigned integer, dimensionless.", "prim: unsigned integer, dimensionless.", "t: unsigned integer, dimensionless.", "message: 64-bit integer as raw double bits, dimensionless.", "", "")
UDF(bch_syndromes, BCH_SYNDROMES, uuuw_Acxc2, "The 2t syndromes of a received word; the first 2t entries of out are written (dimensionless).", "m,prim,t,word", "m: unsigned integer, dimensionless.", "prim: unsigned integer, dimensionless.", "t: unsigned integer, dimensionless.", "word: 64-bit integer as raw double bits, dimensionless.", "", "")
UDF(qr_generators, QR_GENERATORS, u_q, "Both generators of the binary quadratic-residue code of length n (bit masks).", "n", "n: unsigned integer, dimensionless.", "", "", "", "", "")
UDF(cyclic_encode, CYCLIC_ENCODE, uww_w, "Systematic encoding with a cyclic generator bit mask; out is a codeword bit mask (dimensionless).", "n,g,message", "n: unsigned integer, dimensionless.", "g: 64-bit integer as raw double bits, dimensionless.", "message: 64-bit integer as raw double bits, dimensionless.", "", "", "")
UDF(bch_decode, BCH_DECODE, uuuw_b, "Bounded-distance BCH decoding of a received word (bit masks and a count).", "m,prim,t,word", "m: unsigned integer, dimensionless.", "prim: unsigned integer, dimensionless.", "t: unsigned integer, dimensionless.", "word: 64-bit integer as raw double bits, dimensionless.", "", "")
UDF(sphere_volume, SPHERE_VOLUME, uuu_h, "Volume of a Hamming ball of radius r in the space of length n over q symbols (dimensionless count).", "q,n,r", "q: unsigned integer, dimensionless.", "n: unsigned integer, dimensionless.", "r: unsigned integer, dimensionless.", "", "", "")
UDF(singleton_bound, SINGLETON_BOUND, uuu_h, "Singleton upper bound on the number of codewords (dimensionless count).", "q,n,d", "q: unsigned integer, dimensionless.", "n: unsigned integer, dimensionless.", "d: unsigned integer, dimensionless.", "", "", "")
UDF(hamming_bound, HAMMING_BOUND, uuu_h, "Hamming upper bound on the number of codewords (dimensionless count).", "q,n,d", "q: unsigned integer, dimensionless.", "n: unsigned integer, dimensionless.", "d: unsigned integer, dimensionless.", "", "", "")
UDF(gilbert_varshamov_bound, GILBERT_VARSHAMOV_BOUND, uuu_h, "Gilbert-Varshamov lower bound on the number of codewords (dimensionless count).", "q,n,d", "q: unsigned integer, dimensionless.", "n: unsigned integer, dimensionless.", "d: unsigned integer, dimensionless.", "", "", "")
UDF(plotkin_bound, PLOTKIN_BOUND, uu_h, "Binary Plotkin upper bound on the number of codewords (dimensionless count).", "n,d", "n: unsigned integer, dimensionless.", "d: unsigned integer, dimensionless.", "", "", "", "")
UDF(griesmer_length, GRIESMER_LENGTH, uuw_w, "Griesmer lower bound on the length of a linear code (dimensionless count).", "q,k,d", "q: unsigned integer, dimensionless.", "k: unsigned integer, dimensionless.", "d: 64-bit integer as raw double bits, dimensionless.", "", "", "")
UDF(hamming_encode, HAMMING_ENCODE, uw_w, "Hamming codeword bit mask with parity at power-of-two positions.", "r,message", "r: unsigned integer, dimensionless.", "message: 64-bit integer as raw double bits, dimensionless.", "", "", "", "")
UDF(extended_hamming_encode, EXTENDED_HAMMING_ENCODE, uw_w, "Extended Hamming codeword bit mask with overall parity.", "r,message", "r: unsigned integer, dimensionless.", "message: 64-bit integer as raw double bits, dimensionless.", "", "", "", "")
UDF(hamming_syndrome, HAMMING_SYNDROME, uw_u, "Hamming syndrome as an unsigned integer.", "r,word", "r: unsigned integer, dimensionless.", "word: 64-bit integer as raw double bits, dimensionless.", "", "", "", "")
UDF(hamming_decode, HAMMING_DECODE, uw_b, "Hamming decoding with codeword, message and corrected bit count.", "r,word", "r: unsigned integer, dimensionless.", "word: 64-bit integer as raw double bits, dimensionless.", "", "", "", "")
UDF(extended_hamming_decode, EXTENDED_HAMMING_DECODE, uw_b, "Extended Hamming decoding, detecting double errors.", "r,word", "r: unsigned integer, dimensionless.", "word: 64-bit integer as raw double bits, dimensionless.", "", "", "", "")
UDF(rm1_decode_ml, RM1_DECODE_ML, uw_b, "First-order Reed-Muller maximum-likelihood decoding of a word bit mask.", "m,word", "m: unsigned integer, dimensionless.", "word: 64-bit integer as raw double bits, dimensionless.", "", "", "", "")
UDF(is_irreducible, IS_IRREDUCIBLE, up_i, "Test irreducibility; f is lowest-degree-first coefficients, out is 0 or 1.", "field,f", "field: unsigned integer, dimensionless.", "f: row-major integer cells, dimensionless.", "", "", "", "")
UDF(is_primitive, IS_PRIMITIVE, up_i, "Test primitivity; f is lowest-degree-first coefficients, out is 0 or 1.", "field,f", "field: unsigned integer, dimensionless.", "f: row-major integer cells, dimensionless.", "", "", "", "")
UDF(order_of_x, ORDER_OF_X, up_w, "Order of x modulo f over GF(field); f is lowest-degree-first coefficients.", "field,f", "field: unsigned integer, dimensionless.", "f: row-major integer cells, dimensionless.", "", "", "", "")
UDF(first_irreducible, FIRST_IRREDUCIBLE, uz_P, "First monic irreducible of degree m; out holds coefficients, `out_len` the written count.", "field,m", "field: unsigned integer, dimensionless.", "m: unsigned integer, dimensionless.", "", "", "", "")
UDF(first_primitive, FIRST_PRIMITIVE, uz_P, "First monic primitive of degree m; out holds coefficients, `out_len` the written count.", "field,m", "field: unsigned integer, dimensionless.", "m: unsigned integer, dimensionless.", "", "", "", "")
UDF(count_irreducible, COUNT_IRREDUCIBLE, uz_h, "Number of monic irreducibles of degree m, as low and high 64-bit halves.", "field,m", "field: unsigned integer, dimensionless.", "m: unsigned integer, dimensionless.", "", "", "", "")
UDF(count_primitive, COUNT_PRIMITIVE, uz_w, "Number of monic primitive polynomials of degree m.", "field,m", "field: unsigned integer, dimensionless.", "m: unsigned integer, dimensionless.", "", "", "", "")
UDF(rm_dimension, RM_DIMENSION, uu_u, "Dimension of the binary Reed-Muller code RM(r,m), in bits.", "r,m", "r: unsigned integer, dimensionless.", "m: unsigned integer, dimensionless.", "", "", "", "")
UDF(rm_generator, RM_GENERATOR, uu_W, "Reed-Muller generator bit masks; `rows_len` is the written count, unused rows are zero.", "r,m", "r: unsigned integer, dimensionless.", "m: unsigned integer, dimensionless.", "", "", "", "")
UDF(rm_encode, RM_ENCODE, uuw_w, "Reed-Muller encoding of message bits into a codeword bit mask.", "r,m,message", "r: unsigned integer, dimensionless.", "m: unsigned integer, dimensionless.", "message: 64-bit integer as raw double bits, dimensionless.", "", "", "")
UDF(rm_decode, RM_DECODE, uuw_b, "Reed-Muller majority decoding with codeword, message and differing bit count.", "r,m,word", "r: unsigned integer, dimensionless.", "m: unsigned integer, dimensionless.", "word: 64-bit integer as raw double bits, dimensionless.", "", "", "")
UDF(rm1_decode_soft, RM1_DECODE_SOFT, us_b, "First-order soft decoding; soft contains 2^m signed integer samples, positive for bit zero.", "m,soft", "m: unsigned integer, dimensionless.", "soft: row-major integer cells, dimensionless.", "", "", "", "")
UDF(rs_generator, RS_GENERATOR, uzzu_P, "RS generator coefficients, lowest first; `out_len` is their count.", "field,n,k,alpha", "field: unsigned integer, dimensionless.", "n: unsigned integer, dimensionless.", "k: unsigned integer, dimensionless.", "alpha: unsigned integer, dimensionless.", "", "")
UDF(rs_encode, RS_ENCODE, uzzup_Ab, "`rs_encode`: writes symbols and zeros the remaining capacity.", "field,n,k,alpha,message", "field: unsigned integer, dimensionless.", "n: unsigned integer, dimensionless.", "k: unsigned integer, dimensionless.", "alpha: unsigned integer, dimensionless.", "message: row-major integer cells, dimensionless.", "")
UDF(rs_syndromes, RS_SYNDROMES, uzzup_Abmc, "`rs_syndromes`: writes symbols and zeros the remaining capacity.", "field,n,k,alpha,word", "field: unsigned integer, dimensionless.", "n: unsigned integer, dimensionless.", "k: unsigned integer, dimensionless.", "alpha: unsigned integer, dimensionless.", "word: row-major integer cells, dimensionless.", "")
UDF(rs_decode, RS_DECODE, uzzup_D, "`rs_decode`: writes symbols and zeros the remaining capacity; `out_errors` counts corrected symbols.", "field,n,k,alpha,word", "field: unsigned integer, dimensionless.", "n: unsigned integer, dimensionless.", "k: unsigned integer, dimensionless.", "alpha: unsigned integer, dimensionless.", "word: row-major integer cells, dimensionless.", "")
UDF(rs_decode_erasures, RS_DECODE_ERASURES, uzzupe_D, "`rs_decode_erasures`: writes symbols and zeros the remaining capacity; `out_errors` counts corrected symbols.", "field,n,k,alpha,word,erasures", "field: unsigned integer, dimensionless.", "n: unsigned integer, dimensionless.", "k: unsigned integer, dimensionless.", "alpha: unsigned integer, dimensionless.", "word: row-major integer cells, dimensionless.", "erasures: row-major integer cells, dimensionless.")
UDF(squarefree_factorization, SQUAREFREE_FACTORIZATION, up_F, "`squarefree_factorization`: writes padded factor entries; `out_len` counts entries.", "field,f", "field: unsigned integer, dimensionless.", "f: row-major integer cells, dimensionless.", "", "", "", "")
UDF(distinct_degree_factorization, DISTINCT_DEGREE_FACTORIZATION, up_F, "`distinct_degree_factorization`: writes padded factor entries; `out_len` counts entries.", "field,f", "field: unsigned integer, dimensionless.", "f: row-major integer cells, dimensionless.", "", "", "", "")
UDF(factor, FACTOR, up_F, "factor: writes padded factor entries; `out_len` counts entries.", "field,f", "field: unsigned integer, dimensionless.", "f: row-major integer cells, dimensionless.", "", "", "", "")
UDF(equal_degree_factorization, EQUAL_DEGREE_FACTORIZATION, upz_F, "`equal_degree_factorization`: writes padded factor entries; `out_len` counts entries.", "field,f,d", "field: unsigned integer, dimensionless.", "f: row-major integer cells, dimensionless.", "d: unsigned integer, dimensionless.", "", "", "")
UDF(weight_distribution, WEIGHT_DISTRIBUTION, uzzp_Vbp1, "Weight distribution; writes n+1 counts and zeros remaining capacity.", "field,n,k,generator", "field: unsigned integer, dimensionless.", "n: unsigned integer, dimensionless.", "k: unsigned integer, dimensionless.", "generator: row-major integer cells, dimensionless.", "", "")
UDF(krawtchouk, KRAWTCHOUK, uuuu_j, "Krawtchouk value in signed high and unsigned low halves.", "q,n,j,x", "q: unsigned integer, dimensionless.", "n: unsigned integer, dimensionless.", "j: unsigned integer, dimensionless.", "x: unsigned integer, dimensionless.", "", "")
UDF(macwilliams, MACWILLIAMS, uzuv_Vbp1, "Dual weight distribution; writes n+1 counts and zeros remaining capacity.", "q,n,k,a", "q: unsigned integer, dimensionless.", "n: unsigned integer, dimensionless.", "k: unsigned integer, dimensionless.", "a: row-major integer cells, dimensionless.", "", "")
