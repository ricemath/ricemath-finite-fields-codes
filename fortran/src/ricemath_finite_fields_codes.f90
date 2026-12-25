!> Exact finite-field arithmetic and error-correcting codes, through the C library of capi/.
!>
!> Every ffc_ function that returns integer(c_int32_t) gives 0 on success and an error code
!> otherwise. It never stops the program. The last argument, detail, is optional.
!> Fortran has no unsigned integers: a value that is unsigned in C is passed with the same bits.
!> Positions in words (erasures) start at 0. Lists of coefficients start with the lowest power.
module ricemath_finite_fields_codes
    use, intrinsic :: iso_c_binding, only: c_char, c_double, c_f_pointer, c_int16_t, &
        c_int32_t, c_int64_t, c_int8_t, c_null_char, c_ptr, c_size_t
    implicit none
    private :: c_char, c_double, c_f_pointer, c_null_char, c_ptr, c_string, rm_error_kind_name, &
        rm_version, two32

    integer(c_int32_t), parameter :: FFC_OK = 0, FFC_INVALID_INPUT = 1, &
        FFC_BUFFER_TOO_SMALL = 2, FFC_NO_INVERSE = 3, FFC_NO_VALUE = 4, FFC_OVERFLOW = 5, &
        FFC_DECODING_FAILURE = 6, FFC_NULL_POINTER = 7, FFC_PANIC = 8, FFC_UNKNOWN_ERROR = 9
    !> Which numeric fields of ffc_error_detail are present (bits of its field "set").
    integer(c_int32_t), parameter :: FFC_DETAIL_EXPECTED = 1, FFC_DETAIL_FOUND = 2, &
        FFC_DETAIL_INDEX = 4, FFC_DETAIL_EXPECTED_VALUE = 8, FFC_DETAIL_FOUND_VALUE = 16
    integer(c_int64_t), parameter :: two32 = 4294967296_c_int64_t

    type, bind(c) :: ffc_error_detail
        integer(c_int32_t) :: code = 0
        integer(c_int32_t) :: set = 0
        integer(c_int64_t) :: expected = 0
        integer(c_int64_t) :: found = 0
        integer(c_int64_t) :: index = 0
        real(c_double) :: expected_value = 0
        real(c_double) :: found_value = 0
        character(kind=c_char) :: field(32) = c_null_char
        character(kind=c_char) :: reason(128) = c_null_char
    end type ffc_error_detail

    !> A 128-bit unsigned value: hi * 2**64 + lo.
    type, bind(c) :: ffc_u128
        integer(c_int64_t) :: lo = 0, hi = 0
    end type ffc_u128

    !> A 128-bit signed value: hi * 2**64 + lo, where lo is unsigned.
    type, bind(c) :: ffc_i128
        integer(c_int64_t) :: lo = 0, hi = 0
    end type ffc_i128

    type, bind(c) :: ffc_qr_generators_t
        integer(c_int64_t) :: g1 = 0, g2 = 0
    end type ffc_qr_generators_t

    type, bind(c) :: ffc_binary_decoded
        integer(c_int64_t) :: codeword = 0, message = 0
        integer(c_int32_t) :: errors = 0
    end type ffc_binary_decoded

    type, bind(c) :: ffc_factor_t
        integer(c_int32_t) :: multiplicity = 0
        integer(c_size_t) :: len = 0
        integer(c_int32_t) :: coeffs(65) = 0
    end type ffc_factor_t

    interface
        !> Test primality of an unsigned 32-bit integer; out is 0 or 1 (dimensionless).
        function ffc_is_prime(n, out, detail) result(code) bind(c,&
            name="rm_finitefieldscodes_is_prime")
            import :: c_int32_t, ffc_error_detail
            integer(c_int32_t), value :: n
            integer(c_int32_t), intent(inout) :: out
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_is_prime

        !> RS generator coefficients, lowest first; out_len is their count.
        function ffc_rs_generator(field, n, k, alpha, out, out_cap, out_len, detail)&
            result(code) bind(c, name="rm_finitefieldscodes_rs_generator")
            import :: c_int32_t, c_size_t, ffc_error_detail
            integer(c_int32_t), value :: field
            integer(c_size_t), value :: n
            integer(c_size_t), value :: k
            integer(c_int32_t), value :: alpha
            integer(c_int32_t), intent(inout) :: out(*)
            integer(c_size_t), value :: out_cap
            integer(c_size_t), intent(inout) :: out_len
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_rs_generator

        !> rs_encode: writes symbols and zeros the remaining capacity.
        function ffc_rs_encode(field, n, k, alpha, message, message_len, out, out_cap,&
            detail) result(code) bind(c, name="rm_finitefieldscodes_rs_encode")
            import :: c_int32_t, c_size_t, ffc_error_detail
            integer(c_int32_t), value :: field
            integer(c_size_t), value :: n
            integer(c_size_t), value :: k
            integer(c_int32_t), value :: alpha
            integer(c_int32_t), intent(in) :: message(*)
            integer(c_size_t), value :: message_len
            integer(c_int32_t), intent(inout) :: out(*)
            integer(c_size_t), value :: out_cap
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_rs_encode

        !> rs_syndromes: writes symbols and zeros the remaining capacity.
        function ffc_rs_syndromes(field, n, k, alpha, word, word_len, out, out_cap, detail)&
            result(code) bind(c, name="rm_finitefieldscodes_rs_syndromes")
            import :: c_int32_t, c_size_t, ffc_error_detail
            integer(c_int32_t), value :: field
            integer(c_size_t), value :: n
            integer(c_size_t), value :: k
            integer(c_int32_t), value :: alpha
            integer(c_int32_t), intent(in) :: word(*)
            integer(c_size_t), value :: word_len
            integer(c_int32_t), intent(inout) :: out(*)
            integer(c_size_t), value :: out_cap
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_rs_syndromes

        !> rs_decode: writes symbols and zeros the remaining capacity; out_errors counts corrected symbols.
        function ffc_rs_decode(field, n, k, alpha, word, word_len, out, out_cap,&
            out_errors, detail) result(code) bind(c, name="rm_finitefieldscodes_rs_decode")
            import :: c_int32_t, c_size_t, ffc_error_detail
            integer(c_int32_t), value :: field
            integer(c_size_t), value :: n
            integer(c_size_t), value :: k
            integer(c_int32_t), value :: alpha
            integer(c_int32_t), intent(in) :: word(*)
            integer(c_size_t), value :: word_len
            integer(c_int32_t), intent(inout) :: out(*)
            integer(c_size_t), value :: out_cap
            integer(c_size_t), intent(inout) :: out_errors
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_rs_decode

        !> rs_decode_erasures: writes symbols and zeros the remaining capacity; out_errors counts corrected symbols.
        function ffc_rs_decode_erasures(field, n, k, alpha, word, word_len, erasures,&
            erasures_len, out, out_cap, out_errors, detail) result(code) bind(c,&
            name="rm_finitefieldscodes_rs_decode_erasures")
            import :: c_int32_t, c_size_t, ffc_error_detail
            integer(c_int32_t), value :: field
            integer(c_size_t), value :: n
            integer(c_size_t), value :: k
            integer(c_int32_t), value :: alpha
            integer(c_int32_t), intent(in) :: word(*)
            integer(c_size_t), value :: word_len
            integer(c_size_t), intent(in) :: erasures(*)
            integer(c_size_t), value :: erasures_len
            integer(c_int32_t), intent(inout) :: out(*)
            integer(c_size_t), value :: out_cap
            integer(c_size_t), intent(inout) :: out_errors
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_rs_decode_erasures

        !> squarefree_factorization: writes padded factor entries; out_len counts entries.
        function ffc_squarefree_factorization(field, f, f_len, out, out_cap, out_len,&
            detail) result(code) bind(c,&
            name="rm_finitefieldscodes_squarefree_factorization")
            import :: c_int32_t, c_size_t, ffc_error_detail, ffc_factor_t
            integer(c_int32_t), value :: field
            integer(c_int32_t), intent(in) :: f(*)
            integer(c_size_t), value :: f_len
            type(ffc_factor_t), intent(inout) :: out(*)
            integer(c_size_t), value :: out_cap
            integer(c_size_t), intent(inout) :: out_len
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_squarefree_factorization

        !> distinct_degree_factorization: writes padded factor entries; out_len counts entries.
        function ffc_distinct_degree_factorization(field, f, f_len, out, out_cap, out_len,&
            detail) result(code) bind(c,&
            name="rm_finitefieldscodes_distinct_degree_factorization")
            import :: c_int32_t, c_size_t, ffc_error_detail, ffc_factor_t
            integer(c_int32_t), value :: field
            integer(c_int32_t), intent(in) :: f(*)
            integer(c_size_t), value :: f_len
            type(ffc_factor_t), intent(inout) :: out(*)
            integer(c_size_t), value :: out_cap
            integer(c_size_t), intent(inout) :: out_len
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_distinct_degree_factorization

        !> equal_degree_factorization: writes padded factor entries; out_len counts entries.
        function ffc_equal_degree_factorization(field, f, f_len, d, out, out_cap, out_len,&
            detail) result(code) bind(c,&
            name="rm_finitefieldscodes_equal_degree_factorization")
            import :: c_int32_t, c_size_t, ffc_error_detail, ffc_factor_t
            integer(c_int32_t), value :: field
            integer(c_int32_t), intent(in) :: f(*)
            integer(c_size_t), value :: f_len
            integer(c_size_t), value :: d
            type(ffc_factor_t), intent(inout) :: out(*)
            integer(c_size_t), value :: out_cap
            integer(c_size_t), intent(inout) :: out_len
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_equal_degree_factorization

        !> factor: writes padded factor entries; out_len counts entries.
        function ffc_factor(field, f, f_len, out, out_cap, out_len, detail) result(code)&
            bind(c, name="rm_finitefieldscodes_factor")
            import :: c_int32_t, c_size_t, ffc_error_detail, ffc_factor_t
            integer(c_int32_t), value :: field
            integer(c_int32_t), intent(in) :: f(*)
            integer(c_size_t), value :: f_len
            type(ffc_factor_t), intent(inout) :: out(*)
            integer(c_size_t), value :: out_cap
            integer(c_size_t), intent(inout) :: out_len
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_factor

        !> Weight distribution; writes n+1 counts and zeros remaining capacity.
        function ffc_weight_distribution(field, n, k, generator, generator_len, out,&
            out_cap, detail) result(code) bind(c,&
            name="rm_finitefieldscodes_weight_distribution")
            import :: c_int32_t, c_int64_t, c_size_t, ffc_error_detail
            integer(c_int32_t), value :: field
            integer(c_size_t), value :: n
            integer(c_size_t), value :: k
            integer(c_int32_t), intent(in) :: generator(*)
            integer(c_size_t), value :: generator_len
            integer(c_int64_t), intent(inout) :: out(*)
            integer(c_size_t), value :: out_cap
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_weight_distribution

        !> Krawtchouk value in signed high and unsigned low halves.
        function ffc_krawtchouk(q, n, j, x, out, detail) result(code) bind(c,&
            name="rm_finitefieldscodes_krawtchouk")
            import :: c_int32_t, ffc_error_detail, ffc_i128
            integer(c_int32_t), value :: q
            integer(c_int32_t), value :: n
            integer(c_int32_t), value :: j
            integer(c_int32_t), value :: x
            type(ffc_i128), intent(inout) :: out
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_krawtchouk

        !> Dual weight distribution; writes n+1 counts and zeros remaining capacity.
        function ffc_macwilliams(q, n, k, a, a_len, out, out_cap, detail) result(code)&
            bind(c, name="rm_finitefieldscodes_macwilliams")
            import :: c_int32_t, c_int64_t, c_size_t, ffc_error_detail
            integer(c_int32_t), value :: q
            integer(c_size_t), value :: n
            integer(c_int32_t), value :: k
            integer(c_int64_t), intent(in) :: a(*)
            integer(c_size_t), value :: a_len
            integer(c_int64_t), intent(inout) :: out(*)
            integer(c_size_t), value :: out_cap
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_macwilliams

        !> Degree of a polynomial; found is 0 for the zero polynomial (dimensionless).
        function ffc_poly_degree(a, a_len, out, found, detail) result(code) bind(c,&
            name="rm_finitefieldscodes_poly_degree")
            import :: c_int32_t, c_size_t, ffc_error_detail
            integer(c_int32_t), intent(in) :: a(*)
            integer(c_size_t), value :: a_len
            integer(c_size_t), intent(inout) :: out
            integer(c_int32_t), intent(inout) :: found
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_poly_degree

        !> Scale a polynomial by a constant over GF(p); out_len is the trimmed length.
        function ffc_poly_scale(field, a, a_len, c, out, out_cap, out_len, detail)&
            result(code) bind(c, name="rm_finitefieldscodes_poly_scale")
            import :: c_int32_t, c_size_t, ffc_error_detail
            integer(c_int32_t), value :: field
            integer(c_int32_t), intent(in) :: a(*)
            integer(c_size_t), value :: a_len
            integer(c_int32_t), value :: c
            integer(c_int32_t), intent(inout) :: out(*)
            integer(c_size_t), value :: out_cap
            integer(c_size_t), intent(inout) :: out_len
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_poly_scale

        !> Quotient and remainder of a / b over GF(p); lengths are trimmed.
        function ffc_poly_div_rem(field, a, a_len, b, b_len, q, q_cap, q_len, r, r_cap,&
            r_len, detail) result(code) bind(c, name="rm_finitefieldscodes_poly_div_rem")
            import :: c_int32_t, c_size_t, ffc_error_detail
            integer(c_int32_t), value :: field
            integer(c_int32_t), intent(in) :: a(*)
            integer(c_size_t), value :: a_len
            integer(c_int32_t), intent(in) :: b(*)
            integer(c_size_t), value :: b_len
            integer(c_int32_t), intent(inout) :: q(*)
            integer(c_size_t), value :: q_cap
            integer(c_size_t), intent(inout) :: q_len
            integer(c_int32_t), intent(inout) :: r(*)
            integer(c_size_t), value :: r_cap
            integer(c_size_t), intent(inout) :: r_len
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_poly_div_rem

        !> Evaluate a polynomial at x over GF(p).
        function ffc_poly_eval(field, a, a_len, x, out, detail) result(code) bind(c,&
            name="rm_finitefieldscodes_poly_eval")
            import :: c_int32_t, c_size_t, ffc_error_detail
            integer(c_int32_t), value :: field
            integer(c_int32_t), intent(in) :: a(*)
            integer(c_size_t), value :: a_len
            integer(c_int32_t), value :: x
            integer(c_int32_t), intent(inout) :: out
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_poly_eval

        !> Product a * b modulo m over GF(p); out_len is the trimmed length.
        function ffc_poly_mul_mod(field, a, a_len, b, b_len, m, m_len, out, out_cap,&
            out_len, detail) result(code) bind(c, name="rm_finitefieldscodes_poly_mul_mod")
            import :: c_int32_t, c_size_t, ffc_error_detail
            integer(c_int32_t), value :: field
            integer(c_int32_t), intent(in) :: a(*)
            integer(c_size_t), value :: a_len
            integer(c_int32_t), intent(in) :: b(*)
            integer(c_size_t), value :: b_len
            integer(c_int32_t), intent(in) :: m(*)
            integer(c_size_t), value :: m_len
            integer(c_int32_t), intent(inout) :: out(*)
            integer(c_size_t), value :: out_cap
            integer(c_size_t), intent(inout) :: out_len
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_poly_mul_mod

        !> Number-theoretic transform of data over GF(p) with a primitive root of unity; out_len is the length n.
        function ffc_ntt(field, data, data_len, root, out, out_cap, out_len, detail)&
            result(code) bind(c, name="rm_finitefieldscodes_ntt")
            import :: c_int32_t, c_size_t, ffc_error_detail
            integer(c_int32_t), value :: field
            integer(c_int32_t), intent(in) :: data(*)
            integer(c_size_t), value :: data_len
            integer(c_int32_t), value :: root
            integer(c_int32_t), intent(inout) :: out(*)
            integer(c_size_t), value :: out_cap
            integer(c_size_t), intent(inout) :: out_len
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_ntt

        !> Inverse number-theoretic transform of data over GF(p); out_len is the length n.
        function ffc_intt(field, data, data_len, root, out, out_cap, out_len, detail)&
            result(code) bind(c, name="rm_finitefieldscodes_intt")
            import :: c_int32_t, c_size_t, ffc_error_detail
            integer(c_int32_t), value :: field
            integer(c_int32_t), intent(in) :: data(*)
            integer(c_size_t), value :: data_len
            integer(c_int32_t), value :: root
            integer(c_int32_t), intent(inout) :: out(*)
            integer(c_size_t), value :: out_cap
            integer(c_size_t), intent(inout) :: out_len
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_intt

        !> Exact product of a and b over GF(p) by the transform; out and scratch each need the
        !> next power of two at or above the product length; out_len is the product length.
        function ffc_convolve_mod(field, a, a_len, b, b_len, out, out_cap, scratch,&
            scratch_cap, out_len, detail) result(code)&
            bind(c, name="rm_finitefieldscodes_convolve_mod")
            import :: c_int32_t, c_size_t, ffc_error_detail
            integer(c_int32_t), value :: field
            integer(c_int32_t), intent(in) :: a(*)
            integer(c_size_t), value :: a_len
            integer(c_int32_t), intent(in) :: b(*)
            integer(c_size_t), value :: b_len
            integer(c_int32_t), intent(inout) :: out(*)
            integer(c_size_t), value :: out_cap
            integer(c_int32_t), intent(inout) :: scratch(*)
            integer(c_size_t), value :: scratch_cap
            integer(c_size_t), intent(inout) :: out_len
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_convolve_mod

        !> Root of unity of order n for the transform over GF(p); out is a field element.
        function ffc_ntt_root(field, n, out, detail) result(code) bind(c,&
            name="rm_finitefieldscodes_ntt_root")
            import :: c_int32_t, c_size_t, ffc_error_detail
            integer(c_int32_t), value :: field
            integer(c_size_t), value :: n
            integer(c_int32_t), intent(inout) :: out
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_ntt_root

        !> Cyclic convolution of a and b over GF(p); out and scratch each need a_len values;
        !> out_len is a_len.
        function ffc_convolve_cyclic_mod(field, a, a_len, b, b_len, out, out_cap, scratch,&
            scratch_cap, out_len, detail) result(code)&
            bind(c, name="rm_finitefieldscodes_convolve_cyclic_mod")
            import :: c_int32_t, c_size_t, ffc_error_detail
            integer(c_int32_t), value :: field
            integer(c_int32_t), intent(in) :: a(*)
            integer(c_size_t), value :: a_len
            integer(c_int32_t), intent(in) :: b(*)
            integer(c_size_t), value :: b_len
            integer(c_int32_t), intent(inout) :: out(*)
            integer(c_size_t), value :: out_cap
            integer(c_int32_t), intent(inout) :: scratch(*)
            integer(c_size_t), value :: scratch_cap
            integer(c_size_t), intent(inout) :: out_len
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_convolve_cyclic_mod

        !> Power a^e modulo m over GF(p); out_len is the trimmed length.
        function ffc_poly_pow_mod(field, a, a_len, e, m, m_len, out, out_cap, out_len,&
            detail) result(code) bind(c, name="rm_finitefieldscodes_poly_pow_mod")
            import :: c_int32_t, c_int64_t, c_size_t, ffc_error_detail
            integer(c_int32_t), value :: field
            integer(c_int32_t), intent(in) :: a(*)
            integer(c_size_t), value :: a_len
            integer(c_int64_t), value :: e
            integer(c_int32_t), intent(in) :: m(*)
            integer(c_size_t), value :: m_len
            integer(c_int32_t), intent(inout) :: out(*)
            integer(c_size_t), value :: out_cap
            integer(c_size_t), intent(inout) :: out_len
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_poly_pow_mod

        !> BCH generator polynomial bit mask of the narrow-sense code over GF(2^m); out is a bit mask (dimensionless).
        function ffc_bch_generator(m, prim, t, out, detail) result(code) bind(c,&
            name="rm_finitefieldscodes_bch_generator")
            import :: c_int32_t, c_int64_t, ffc_error_detail
            integer(c_int32_t), value :: m
            integer(c_int32_t), value :: prim
            integer(c_int32_t), value :: t
            integer(c_int64_t), intent(inout) :: out
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_bch_generator

        !> BCH message length k of the narrow-sense code; out is a count (dimensionless).
        function ffc_bch_dimension(m, prim, t, out, detail) result(code) bind(c,&
            name="rm_finitefieldscodes_bch_dimension")
            import :: c_int32_t, ffc_error_detail
            integer(c_int32_t), value :: m
            integer(c_int32_t), value :: prim
            integer(c_int32_t), value :: t
            integer(c_int32_t), intent(inout) :: out
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_bch_dimension

        !> Systematic BCH encoding of a message bit mask; out is a codeword bit mask (dimensionless).
        function ffc_bch_encode(m, prim, t, message, out, detail) result(code) bind(c,&
            name="rm_finitefieldscodes_bch_encode")
            import :: c_int32_t, c_int64_t, ffc_error_detail
            integer(c_int32_t), value :: m
            integer(c_int32_t), value :: prim
            integer(c_int32_t), value :: t
            integer(c_int64_t), value :: message
            integer(c_int64_t), intent(inout) :: out
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_bch_encode

        !> The 2t syndromes of a received word; the first 2t entries of out are written (dimensionless).
        function ffc_bch_syndromes(m, prim, t, word, out, out_cap, detail) result(code)&
            bind(c, name="rm_finitefieldscodes_bch_syndromes")
            import :: c_int32_t, c_int64_t, c_size_t, ffc_error_detail
            integer(c_int32_t), value :: m
            integer(c_int32_t), value :: prim
            integer(c_int32_t), value :: t
            integer(c_int64_t), value :: word
            integer(c_int32_t), intent(inout) :: out(*)
            integer(c_size_t), value :: out_cap
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_bch_syndromes

        !> Both generators of the binary quadratic-residue code of length n (bit masks).
        function ffc_qr_generators(n, out, detail) result(code) bind(c,&
            name="rm_finitefieldscodes_qr_generators")
            import :: c_int32_t, ffc_error_detail, ffc_qr_generators_t
            integer(c_int32_t), value :: n
            type(ffc_qr_generators_t), intent(inout) :: out
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_qr_generators

        !> Systematic encoding with a cyclic generator bit mask; out is a codeword bit mask (dimensionless).
        function ffc_cyclic_encode(n, g, message, out, detail) result(code) bind(c,&
            name="rm_finitefieldscodes_cyclic_encode")
            import :: c_int32_t, c_int64_t, ffc_error_detail
            integer(c_int32_t), value :: n
            integer(c_int64_t), value :: g
            integer(c_int64_t), value :: message
            integer(c_int64_t), intent(inout) :: out
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_cyclic_encode

        !> Bounded-distance BCH decoding of a received word (bit masks and a count).
        function ffc_bch_decode(m, prim, t, word, out, detail) result(code) bind(c,&
            name="rm_finitefieldscodes_bch_decode")
            import :: c_int32_t, c_int64_t, ffc_binary_decoded, ffc_error_detail
            integer(c_int32_t), value :: m
            integer(c_int32_t), value :: prim
            integer(c_int32_t), value :: t
            integer(c_int64_t), value :: word
            type(ffc_binary_decoded), intent(inout) :: out
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_bch_decode

        !> Volume of a Hamming ball of radius r in the space of length n over q symbols (dimensionless count).
        function ffc_sphere_volume(q, n, r, out, detail) result(code) bind(c,&
            name="rm_finitefieldscodes_sphere_volume")
            import :: c_int32_t, ffc_error_detail, ffc_u128
            integer(c_int32_t), value :: q
            integer(c_int32_t), value :: n
            integer(c_int32_t), value :: r
            type(ffc_u128), intent(inout) :: out
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_sphere_volume

        !> Binary Plotkin upper bound on the number of codewords (dimensionless count).
        function ffc_plotkin_bound(n, d, out, detail) result(code) bind(c,&
            name="rm_finitefieldscodes_plotkin_bound")
            import :: c_int32_t, ffc_error_detail, ffc_u128
            integer(c_int32_t), value :: n
            integer(c_int32_t), value :: d
            type(ffc_u128), intent(inout) :: out
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_plotkin_bound

        !> Griesmer lower bound on the length of a linear code (dimensionless count).
        function ffc_griesmer_length(q, k, d, out, detail) result(code) bind(c,&
            name="rm_finitefieldscodes_griesmer_length")
            import :: c_int32_t, c_int64_t, ffc_error_detail
            integer(c_int32_t), value :: q
            integer(c_int32_t), value :: k
            integer(c_int64_t), value :: d
            integer(c_int64_t), intent(inout) :: out
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_griesmer_length

        !> Hamming codeword bit mask with parity at power-of-two positions.
        function ffc_hamming_encode(r, message, out, detail) result(code) bind(c,&
            name="rm_finitefieldscodes_hamming_encode")
            import :: c_int32_t, c_int64_t, ffc_error_detail
            integer(c_int32_t), value :: r
            integer(c_int64_t), value :: message
            integer(c_int64_t), intent(inout) :: out
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_hamming_encode

        !> Hamming syndrome as an unsigned integer.
        function ffc_hamming_syndrome(r, word, out, detail) result(code) bind(c,&
            name="rm_finitefieldscodes_hamming_syndrome")
            import :: c_int32_t, c_int64_t, ffc_error_detail
            integer(c_int32_t), value :: r
            integer(c_int64_t), value :: word
            integer(c_int32_t), intent(inout) :: out
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_hamming_syndrome

        !> Hamming decoding with codeword, message and corrected bit count.
        function ffc_hamming_decode(r, word, out, detail) result(code) bind(c,&
            name="rm_finitefieldscodes_hamming_decode")
            import :: c_int32_t, c_int64_t, ffc_binary_decoded, ffc_error_detail
            integer(c_int32_t), value :: r
            integer(c_int64_t), value :: word
            type(ffc_binary_decoded), intent(inout) :: out
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_hamming_decode

        !> Extended Hamming codeword bit mask with overall parity.
        function ffc_extended_hamming_encode(r, message, out, detail) result(code) bind(c,&
            name="rm_finitefieldscodes_extended_hamming_encode")
            import :: c_int32_t, c_int64_t, ffc_error_detail
            integer(c_int32_t), value :: r
            integer(c_int64_t), value :: message
            integer(c_int64_t), intent(inout) :: out
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_extended_hamming_encode

        !> Extended Hamming decoding, detecting double errors.
        function ffc_extended_hamming_decode(r, word, out, detail) result(code) bind(c,&
            name="rm_finitefieldscodes_extended_hamming_decode")
            import :: c_int32_t, c_int64_t, ffc_binary_decoded, ffc_error_detail
            integer(c_int32_t), value :: r
            integer(c_int64_t), value :: word
            type(ffc_binary_decoded), intent(inout) :: out
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_extended_hamming_decode

        !> Test irreducibility; f is lowest-degree-first coefficients, out is 0 or 1.
        function ffc_is_irreducible(field, f, f_len, out, detail) result(code) bind(c,&
            name="rm_finitefieldscodes_is_irreducible")
            import :: c_int32_t, c_size_t, ffc_error_detail
            integer(c_int32_t), value :: field
            integer(c_int32_t), intent(in) :: f(*)
            integer(c_size_t), value :: f_len
            integer(c_int32_t), intent(inout) :: out
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_is_irreducible

        !> Order of x modulo f over GF(field); f is lowest-degree-first coefficients.
        function ffc_order_of_x(field, f, f_len, out, detail) result(code) bind(c,&
            name="rm_finitefieldscodes_order_of_x")
            import :: c_int32_t, c_int64_t, c_size_t, ffc_error_detail
            integer(c_int32_t), value :: field
            integer(c_int32_t), intent(in) :: f(*)
            integer(c_size_t), value :: f_len
            integer(c_int64_t), intent(inout) :: out
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_order_of_x

        !> Test primitivity; f is lowest-degree-first coefficients, out is 0 or 1.
        function ffc_is_primitive(field, f, f_len, out, detail) result(code) bind(c,&
            name="rm_finitefieldscodes_is_primitive")
            import :: c_int32_t, c_size_t, ffc_error_detail
            integer(c_int32_t), value :: field
            integer(c_int32_t), intent(in) :: f(*)
            integer(c_size_t), value :: f_len
            integer(c_int32_t), intent(inout) :: out
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_is_primitive

        !> First monic irreducible of degree m; out holds coefficients, out_len the written count.
        function ffc_first_irreducible(field, m, out, out_cap, out_len, detail)&
            result(code) bind(c, name="rm_finitefieldscodes_first_irreducible")
            import :: c_int32_t, c_size_t, ffc_error_detail
            integer(c_int32_t), value :: field
            integer(c_size_t), value :: m
            integer(c_int32_t), intent(inout) :: out(*)
            integer(c_size_t), value :: out_cap
            integer(c_size_t), intent(inout) :: out_len
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_first_irreducible

        !> First monic primitive of degree m; out holds coefficients, out_len the written count.
        function ffc_first_primitive(field, m, out, out_cap, out_len, detail) result(code)&
            bind(c, name="rm_finitefieldscodes_first_primitive")
            import :: c_int32_t, c_size_t, ffc_error_detail
            integer(c_int32_t), value :: field
            integer(c_size_t), value :: m
            integer(c_int32_t), intent(inout) :: out(*)
            integer(c_size_t), value :: out_cap
            integer(c_size_t), intent(inout) :: out_len
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_first_primitive

        !> Number of monic irreducibles of degree m, as low and high 64-bit halves.
        function ffc_count_irreducible(field, m, out, detail) result(code) bind(c,&
            name="rm_finitefieldscodes_count_irreducible")
            import :: c_int32_t, c_size_t, ffc_error_detail, ffc_u128
            integer(c_int32_t), value :: field
            integer(c_size_t), value :: m
            type(ffc_u128), intent(inout) :: out
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_count_irreducible

        !> Number of monic primitive polynomials of degree m.
        function ffc_count_primitive(field, m, out, detail) result(code) bind(c,&
            name="rm_finitefieldscodes_count_primitive")
            import :: c_int32_t, c_int64_t, c_size_t, ffc_error_detail
            integer(c_int32_t), value :: field
            integer(c_size_t), value :: m
            integer(c_int64_t), intent(inout) :: out
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_count_primitive

        !> Dimension of the binary Reed-Muller code RM(r,m), in bits.
        function ffc_rm_dimension(r, m, out, detail) result(code) bind(c,&
            name="rm_finitefieldscodes_rm_dimension")
            import :: c_int32_t, ffc_error_detail
            integer(c_int32_t), value :: r
            integer(c_int32_t), value :: m
            integer(c_int32_t), intent(inout) :: out
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_rm_dimension

        !> Reed-Muller generator bit masks; rows_len is the written count, unused rows are zero.
        function ffc_rm_generator(r, m, rows, rows_cap, rows_len, detail) result(code)&
            bind(c, name="rm_finitefieldscodes_rm_generator")
            import :: c_int32_t, c_int64_t, c_size_t, ffc_error_detail
            integer(c_int32_t), value :: r
            integer(c_int32_t), value :: m
            integer(c_int64_t), intent(inout) :: rows(*)
            integer(c_size_t), value :: rows_cap
            integer(c_size_t), intent(inout) :: rows_len
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_rm_generator

        !> Reed-Muller encoding of message bits into a codeword bit mask.
        function ffc_rm_encode(r, m, message, out, detail) result(code) bind(c,&
            name="rm_finitefieldscodes_rm_encode")
            import :: c_int32_t, c_int64_t, ffc_error_detail
            integer(c_int32_t), value :: r
            integer(c_int32_t), value :: m
            integer(c_int64_t), value :: message
            integer(c_int64_t), intent(inout) :: out
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_rm_encode

        !> Reed-Muller majority decoding with codeword, message and differing bit count.
        function ffc_rm_decode(r, m, word, out, detail) result(code) bind(c,&
            name="rm_finitefieldscodes_rm_decode")
            import :: c_int32_t, c_int64_t, ffc_binary_decoded, ffc_error_detail
            integer(c_int32_t), value :: r
            integer(c_int32_t), value :: m
            integer(c_int64_t), value :: word
            type(ffc_binary_decoded), intent(inout) :: out
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_rm_decode

        !> First-order Reed-Muller maximum-likelihood decoding of a word bit mask.
        function ffc_rm1_decode_ml(m, word, out, detail) result(code) bind(c,&
            name="rm_finitefieldscodes_rm1_decode_ml")
            import :: c_int32_t, c_int64_t, ffc_binary_decoded, ffc_error_detail
            integer(c_int32_t), value :: m
            integer(c_int64_t), value :: word
            type(ffc_binary_decoded), intent(inout) :: out
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_rm1_decode_ml

        !> First-order soft decoding; soft contains 2^m signed integer samples, positive for bit zero.
        function ffc_rm1_decode_soft(m, soft, soft_len, out, detail) result(code) bind(c,&
            name="rm_finitefieldscodes_rm1_decode_soft")
            import :: c_int32_t, c_size_t, ffc_binary_decoded, ffc_error_detail
            integer(c_int32_t), value :: m
            integer(c_int32_t), intent(in) :: soft(*)
            integer(c_size_t), value :: soft_len
            type(ffc_binary_decoded), intent(inout) :: out
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_rm1_decode_soft

        !> Sum of polynomials over GF(p); out_len is the trimmed length.
        function ffc_poly_add(field, a, a_len, b, b_len, out, out_cap, out_len, detail)&
            result(code) bind(c, name="rm_finitefieldscodes_poly_add")
            import :: c_int32_t, c_size_t, ffc_error_detail
            integer(c_int32_t), value :: field
            integer(c_int32_t), intent(in) :: a(*)
            integer(c_size_t), value :: a_len
            integer(c_int32_t), intent(in) :: b(*)
            integer(c_size_t), value :: b_len
            integer(c_int32_t), intent(inout) :: out(*)
            integer(c_size_t), value :: out_cap
            integer(c_size_t), intent(inout) :: out_len
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_poly_add

        !> Difference of polynomials over GF(p); out_len is the trimmed length.
        function ffc_poly_sub(field, a, a_len, b, b_len, out, out_cap, out_len, detail)&
            result(code) bind(c, name="rm_finitefieldscodes_poly_sub")
            import :: c_int32_t, c_size_t, ffc_error_detail
            integer(c_int32_t), value :: field
            integer(c_int32_t), intent(in) :: a(*)
            integer(c_size_t), value :: a_len
            integer(c_int32_t), intent(in) :: b(*)
            integer(c_size_t), value :: b_len
            integer(c_int32_t), intent(inout) :: out(*)
            integer(c_size_t), value :: out_cap
            integer(c_size_t), intent(inout) :: out_len
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_poly_sub

        !> Product of polynomials over GF(p); out_len is the trimmed length.
        function ffc_poly_mul(field, a, a_len, b, b_len, out, out_cap, out_len, detail)&
            result(code) bind(c, name="rm_finitefieldscodes_poly_mul")
            import :: c_int32_t, c_size_t, ffc_error_detail
            integer(c_int32_t), value :: field
            integer(c_int32_t), intent(in) :: a(*)
            integer(c_size_t), value :: a_len
            integer(c_int32_t), intent(in) :: b(*)
            integer(c_size_t), value :: b_len
            integer(c_int32_t), intent(inout) :: out(*)
            integer(c_size_t), value :: out_cap
            integer(c_size_t), intent(inout) :: out_len
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_poly_mul

        !> Remainder of a / b over GF(p); out_len is the trimmed length.
        function ffc_poly_rem(field, a, a_len, b, b_len, out, out_cap, out_len, detail)&
            result(code) bind(c, name="rm_finitefieldscodes_poly_rem")
            import :: c_int32_t, c_size_t, ffc_error_detail
            integer(c_int32_t), value :: field
            integer(c_int32_t), intent(in) :: a(*)
            integer(c_size_t), value :: a_len
            integer(c_int32_t), intent(in) :: b(*)
            integer(c_size_t), value :: b_len
            integer(c_int32_t), intent(inout) :: out(*)
            integer(c_size_t), value :: out_cap
            integer(c_size_t), intent(inout) :: out_len
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_poly_rem

        !> Monic greatest common divisor over GF(p); out_len is the trimmed length.
        function ffc_poly_gcd(field, a, a_len, b, b_len, out, out_cap, out_len, detail)&
            result(code) bind(c, name="rm_finitefieldscodes_poly_gcd")
            import :: c_int32_t, c_size_t, ffc_error_detail
            integer(c_int32_t), value :: field
            integer(c_int32_t), intent(in) :: a(*)
            integer(c_size_t), value :: a_len
            integer(c_int32_t), intent(in) :: b(*)
            integer(c_size_t), value :: b_len
            integer(c_int32_t), intent(inout) :: out(*)
            integer(c_size_t), value :: out_cap
            integer(c_size_t), intent(inout) :: out_len
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_poly_gcd

        !> Monic scaling of a polynomial over GF(p); out_len is the trimmed length.
        function ffc_poly_monic(field, a, a_len, out, out_cap, out_len, detail)&
            result(code) bind(c, name="rm_finitefieldscodes_poly_monic")
            import :: c_int32_t, c_size_t, ffc_error_detail
            integer(c_int32_t), value :: field
            integer(c_int32_t), intent(in) :: a(*)
            integer(c_size_t), value :: a_len
            integer(c_int32_t), intent(inout) :: out(*)
            integer(c_size_t), value :: out_cap
            integer(c_size_t), intent(inout) :: out_len
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_poly_monic

        !> Derivative of a polynomial over GF(p); out_len is the trimmed length.
        function ffc_poly_derivative(field, a, a_len, out, out_cap, out_len, detail)&
            result(code) bind(c, name="rm_finitefieldscodes_poly_derivative")
            import :: c_int32_t, c_size_t, ffc_error_detail
            integer(c_int32_t), value :: field
            integer(c_int32_t), intent(in) :: a(*)
            integer(c_size_t), value :: a_len
            integer(c_int32_t), intent(inout) :: out(*)
            integer(c_size_t), value :: out_cap
            integer(c_size_t), intent(inout) :: out_len
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_poly_derivative

        !> Singleton upper bound on the number of codewords (dimensionless count).
        function ffc_singleton_bound(q, n, d, out, detail) result(code) bind(c,&
            name="rm_finitefieldscodes_singleton_bound")
            import :: c_int32_t, ffc_error_detail, ffc_u128
            integer(c_int32_t), value :: q
            integer(c_int32_t), value :: n
            integer(c_int32_t), value :: d
            type(ffc_u128), intent(inout) :: out
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_singleton_bound

        !> Hamming upper bound on the number of codewords (dimensionless count).
        function ffc_hamming_bound(q, n, d, out, detail) result(code) bind(c,&
            name="rm_finitefieldscodes_hamming_bound")
            import :: c_int32_t, ffc_error_detail, ffc_u128
            integer(c_int32_t), value :: q
            integer(c_int32_t), value :: n
            integer(c_int32_t), value :: d
            type(ffc_u128), intent(inout) :: out
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_hamming_bound

        !> Gilbert-Varshamov lower bound on the number of codewords (dimensionless count).
        function ffc_gilbert_varshamov_bound(q, n, d, out, detail) result(code) bind(c,&
            name="rm_finitefieldscodes_gilbert_varshamov_bound")
            import :: c_int32_t, ffc_error_detail, ffc_u128
            integer(c_int32_t), value :: q
            integer(c_int32_t), value :: n
            integer(c_int32_t), value :: d
            type(ffc_u128), intent(inout) :: out
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_gilbert_varshamov_bound

        !> The kind (FFC_...) of an error code.
        function ffc_error_kind(code) result(kind) bind(c, name="rm_finitefieldscodes_error_kind")
            import :: c_int32_t
            integer(c_int32_t), value :: code
            integer(c_int32_t) :: kind
        end function ffc_error_kind

        function rm_error_kind_name(code) result(text) &
                bind(c, name="rm_finitefieldscodes_error_kind_name")
            import :: c_int32_t, c_ptr
            integer(c_int32_t), value :: code
            type(c_ptr) :: text
        end function rm_error_kind_name

        function rm_version() result(text) bind(c, name="rm_finitefieldscodes_version")
            import :: c_ptr
            type(c_ptr) :: text
        end function rm_version

        !> Sum of two symbols of GF(2^m); symbols are 16-bit patterns (see ffc_from_unsigned16).
        function ffc_gf2m_add(m, polynomial, a, b, out, detail) result(code) bind(c,&
            name="rm_finitefieldscodes_gf2m_add")
            import :: c_int16_t, c_int32_t, c_size_t, ffc_error_detail
            integer(c_size_t), value :: m
            integer(c_int32_t), value :: polynomial
            integer(c_int16_t), value :: a
            integer(c_int16_t), value :: b
            integer(c_int16_t), intent(inout) :: out
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_gf2m_add

        !> Product of two symbols of GF(2^m) modulo the field polynomial.
        function ffc_gf2m_mul(m, polynomial, a, b, out, detail) result(code) bind(c,&
            name="rm_finitefieldscodes_gf2m_mul")
            import :: c_int16_t, c_int32_t, c_size_t, ffc_error_detail
            integer(c_size_t), value :: m
            integer(c_int32_t), value :: polynomial
            integer(c_int16_t), value :: a
            integer(c_int16_t), value :: b
            integer(c_int16_t), intent(inout) :: out
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_gf2m_mul

        !> Power a**e in GF(2^m); e is an unsigned 64-bit exponent (same bits).
        function ffc_gf2m_pow(m, polynomial, a, e, out, detail) result(code) bind(c,&
            name="rm_finitefieldscodes_gf2m_pow")
            import :: c_int16_t, c_int32_t, c_int64_t, c_size_t, ffc_error_detail
            integer(c_size_t), value :: m
            integer(c_int32_t), value :: polynomial
            integer(c_int16_t), value :: a
            integer(c_int64_t), value :: e
            integer(c_int16_t), intent(inout) :: out
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_gf2m_pow

        !> Inverse of a non-zero symbol of GF(2^m).
        function ffc_gf2m_inv(m, polynomial, a, out, detail) result(code) bind(c,&
            name="rm_finitefieldscodes_gf2m_inv")
            import :: c_int16_t, c_int32_t, c_size_t, ffc_error_detail
            integer(c_size_t), value :: m
            integer(c_int32_t), value :: polynomial
            integer(c_int16_t), value :: a
            integer(c_int16_t), intent(inout) :: out
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_gf2m_inv

        !> Fill the exponent and logarithm tables of GF(2^m); each needs 2**m entries.
        function ffc_gf2m_fill_tables(m, polynomial, exp, exp_cap, log, log_cap, detail)&
            result(code) bind(c, name="rm_finitefieldscodes_gf2m_fill_tables")
            import :: c_int16_t, c_int32_t, c_size_t, ffc_error_detail
            integer(c_size_t), value :: m
            integer(c_int32_t), value :: polynomial
            integer(c_int16_t), intent(inout) :: exp(*)
            integer(c_size_t), value :: exp_cap
            integer(c_int16_t), intent(inout) :: log(*)
            integer(c_size_t), value :: log_cap
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_gf2m_fill_tables

        !> Product of two symbols by the tables of ffc_gf2m_fill_tables.
        function ffc_gf2m_mul_tables(m, polynomial, exp, exp_len, log, log_len, a, b, out,&
            detail) result(code) bind(c, name="rm_finitefieldscodes_gf2m_mul_tables")
            import :: c_int16_t, c_int32_t, c_size_t, ffc_error_detail
            integer(c_size_t), value :: m
            integer(c_int32_t), value :: polynomial
            integer(c_int16_t), intent(in) :: exp(*)
            integer(c_size_t), value :: exp_len
            integer(c_int16_t), intent(in) :: log(*)
            integer(c_size_t), value :: log_len
            integer(c_int16_t), value :: a
            integer(c_int16_t), value :: b
            integer(c_int16_t), intent(inout) :: out
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_gf2m_mul_tables

        !> Generator polynomial of an RS code over GF(2^m), lowest power first.
        function ffc_rs2m_generator(m, polynomial, parity, first_root, out, out_cap, out_len,&
            detail) result(code) bind(c, name="rm_finitefieldscodes_rs2m_generator")
            import :: c_int16_t, c_int32_t, c_size_t, ffc_error_detail
            integer(c_size_t), value :: m
            integer(c_int32_t), value :: polynomial
            integer(c_size_t), value :: parity
            integer(c_size_t), value :: first_root
            integer(c_int16_t), intent(inout) :: out(*)
            integer(c_size_t), value :: out_cap
            integer(c_size_t), intent(inout) :: out_len
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_rs2m_generator

        !> Systematic RS encoding over GF(2^m); parity first; scratch needs 2(n-k)+1 entries.
        function ffc_rs2m_encode(m, polynomial, n, k, first_root, message, message_len, out,&
            out_cap, scratch, scratch_cap, detail) result(code) bind(c,&
            name="rm_finitefieldscodes_rs2m_encode")
            import :: c_int16_t, c_int32_t, c_size_t, ffc_error_detail
            integer(c_size_t), value :: m
            integer(c_int32_t), value :: polynomial
            integer(c_size_t), value :: n
            integer(c_size_t), value :: k
            integer(c_size_t), value :: first_root
            integer(c_int16_t), intent(in) :: message(*)
            integer(c_size_t), value :: message_len
            integer(c_int16_t), intent(inout) :: out(*)
            integer(c_size_t), value :: out_cap
            integer(c_int16_t), intent(inout) :: scratch(*)
            integer(c_size_t), value :: scratch_cap
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_rs2m_encode

        !> The n-k syndromes of a word over GF(2^m).
        function ffc_rs2m_syndromes(m, polynomial, n, k, first_root, word, word_len, out,&
            out_cap, detail) result(code) bind(c, name="rm_finitefieldscodes_rs2m_syndromes")
            import :: c_int16_t, c_int32_t, c_size_t, ffc_error_detail
            integer(c_size_t), value :: m
            integer(c_int32_t), value :: polynomial
            integer(c_size_t), value :: n
            integer(c_size_t), value :: k
            integer(c_size_t), value :: first_root
            integer(c_int16_t), intent(in) :: word(*)
            integer(c_size_t), value :: word_len
            integer(c_int16_t), intent(inout) :: out(*)
            integer(c_size_t), value :: out_cap
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_rs2m_syndromes

        !> RS decoding over GF(2^m) with errors and erasures (positions from 0);
        !> scratch needs 8(n-k+1) entries; out_errors counts corrected symbols.
        function ffc_rs2m_decode(m, polynomial, n, k, first_root, word, word_len, erasures,&
            erasures_len, out, out_cap, scratch, scratch_cap, out_errors, detail) result(code)&
            bind(c, name="rm_finitefieldscodes_rs2m_decode")
            import :: c_int16_t, c_int32_t, c_size_t, ffc_error_detail
            integer(c_size_t), value :: m
            integer(c_int32_t), value :: polynomial
            integer(c_size_t), value :: n
            integer(c_size_t), value :: k
            integer(c_size_t), value :: first_root
            integer(c_int16_t), intent(in) :: word(*)
            integer(c_size_t), value :: word_len
            integer(c_size_t), intent(in) :: erasures(*)
            integer(c_size_t), value :: erasures_len
            integer(c_int16_t), intent(inout) :: out(*)
            integer(c_size_t), value :: out_cap
            integer(c_int16_t), intent(inout) :: scratch(*)
            integer(c_size_t), value :: scratch_cap
            integer(c_size_t), intent(inout) :: out_errors
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_rs2m_decode

        !> Systematic RS encoding over GF(2^8) on bytes (8-bit patterns).
        function ffc_rs2m_encode_bytes(m, polynomial, n, k, first_root, message, message_len,&
            out, out_cap, scratch, scratch_cap, detail) result(code) bind(c,&
            name="rm_finitefieldscodes_rs2m_encode_bytes")
            import :: c_int16_t, c_int32_t, c_int8_t, c_size_t, ffc_error_detail
            integer(c_size_t), value :: m
            integer(c_int32_t), value :: polynomial
            integer(c_size_t), value :: n
            integer(c_size_t), value :: k
            integer(c_size_t), value :: first_root
            integer(c_int8_t), intent(in) :: message(*)
            integer(c_size_t), value :: message_len
            integer(c_int8_t), intent(inout) :: out(*)
            integer(c_size_t), value :: out_cap
            integer(c_int16_t), intent(inout) :: scratch(*)
            integer(c_size_t), value :: scratch_cap
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_rs2m_encode_bytes

        !> The n-k syndromes of a byte word over GF(2^8).
        function ffc_rs2m_syndromes_bytes(m, polynomial, n, k, first_root, word, word_len, out,&
            out_cap, detail) result(code) bind(c,&
            name="rm_finitefieldscodes_rs2m_syndromes_bytes")
            import :: c_int16_t, c_int32_t, c_int8_t, c_size_t, ffc_error_detail
            integer(c_size_t), value :: m
            integer(c_int32_t), value :: polynomial
            integer(c_size_t), value :: n
            integer(c_size_t), value :: k
            integer(c_size_t), value :: first_root
            integer(c_int8_t), intent(in) :: word(*)
            integer(c_size_t), value :: word_len
            integer(c_int16_t), intent(inout) :: out(*)
            integer(c_size_t), value :: out_cap
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_rs2m_syndromes_bytes

        !> RS decoding on bytes over GF(2^8) with erasures; scratch needs 8(n-k+1) entries.
        function ffc_rs2m_decode_bytes(m, polynomial, n, k, first_root, word, word_len,&
            erasures, erasures_len, out, out_cap, scratch, scratch_cap, out_errors, detail)&
            result(code) bind(c, name="rm_finitefieldscodes_rs2m_decode_bytes")
            import :: c_int16_t, c_int32_t, c_int8_t, c_size_t, ffc_error_detail
            integer(c_size_t), value :: m
            integer(c_int32_t), value :: polynomial
            integer(c_size_t), value :: n
            integer(c_size_t), value :: k
            integer(c_size_t), value :: first_root
            integer(c_int8_t), intent(in) :: word(*)
            integer(c_size_t), value :: word_len
            integer(c_size_t), intent(in) :: erasures(*)
            integer(c_size_t), value :: erasures_len
            integer(c_int8_t), intent(inout) :: out(*)
            integer(c_size_t), value :: out_cap
            integer(c_int16_t), intent(inout) :: scratch(*)
            integer(c_size_t), value :: scratch_cap
            integer(c_size_t), intent(inout) :: out_errors
            type(ffc_error_detail), intent(inout), optional :: detail
            integer(c_int32_t) :: code
        end function ffc_rs2m_decode_bytes
    end interface

contains

    !> The name of the kind of an error code.
    function ffc_error_kind_name(code) result(text)
        integer(c_int32_t), intent(in) :: code
        character(len=:), allocatable :: text
        text = c_string(rm_error_kind_name(code))
    end function ffc_error_kind_name

    !> The version of the C library.
    function ffc_version() result(text)
        character(len=:), allocatable :: text
        text = c_string(rm_version())
    end function ffc_version

    !> The name of the argument at fault, from a detail.
    function ffc_field(detail) result(text)
        type(ffc_error_detail), intent(in) :: detail
        character(len=:), allocatable :: text
        text = chars_to_string(detail%field)
    end function ffc_field

    !> The explanation of the error, from a detail.
    function ffc_reason(detail) result(text)
        type(ffc_error_detail), intent(in) :: detail
        character(len=:), allocatable :: text
        text = chars_to_string(detail%reason)
    end function ffc_reason

    !> The 32-bit pattern of a number from 0 to 2**32 - 1.
    elemental function ffc_from_unsigned(value) result(bits)
        integer(c_int64_t), intent(in) :: value
        integer(c_int32_t) :: bits
        if (value >= two32 / 2) then
            bits = int(value - two32, c_int32_t)
        else
            bits = int(value, c_int32_t)
        end if
    end function ffc_from_unsigned

    !> The number from 0 to 2**32 - 1 that a 32-bit pattern stands for.
    elemental function ffc_to_unsigned(bits) result(value)
        integer(c_int32_t), intent(in) :: bits
        integer(c_int64_t) :: value
        value = modulo(int(bits, c_int64_t), two32)
    end function ffc_to_unsigned

    !> The 16-bit pattern of a symbol from 0 to 2**16 - 1.
    elemental function ffc_from_unsigned16(value) result(bits)
        integer(c_int32_t), intent(in) :: value
        integer(c_int16_t) :: bits
        if (value >= 32768) then
            bits = int(value - 65536, c_int16_t)
        else
            bits = int(value, c_int16_t)
        end if
    end function ffc_from_unsigned16

    !> The symbol from 0 to 2**16 - 1 that a 16-bit pattern stands for.
    elemental function ffc_to_unsigned16(bits) result(value)
        integer(c_int16_t), intent(in) :: bits
        integer(c_int32_t) :: value
        value = modulo(int(bits, c_int32_t), 65536_c_int32_t)
    end function ffc_to_unsigned16

    !> The decimal text of a 128-bit unsigned value.
    function ffc_u128_string(value) result(text)
        type(ffc_u128), intent(in) :: value
        character(len=:), allocatable :: text
        integer(c_int64_t) :: limb(4), rest, part
        integer :: i
        limb = [ibits(value%hi, 32, 32), ibits(value%hi, 0, 32), &
                ibits(value%lo, 32, 32), ibits(value%lo, 0, 32)]
        text = ""
        do
            rest = 0
            do i = 1, 4
                part = rest * two32 + limb(i)
                limb(i) = part / 10
                rest = mod(part, 10_c_int64_t)
            end do
            text = achar(iachar("0") + int(rest)) // text
            if (all(limb == 0)) exit
        end do
    end function ffc_u128_string

    function chars_to_string(chars) result(text)
        character(kind=c_char), intent(in) :: chars(:)
        character(len=:), allocatable :: text
        integer :: i
        text = ""
        do i = 1, size(chars)
            if (chars(i) == c_null_char) exit
            text = text // chars(i)
        end do
    end function chars_to_string

    function c_string(address) result(text)
        type(c_ptr), intent(in) :: address
        character(len=:), allocatable :: text
        character(kind=c_char), pointer :: chars(:)
        call c_f_pointer(address, chars, [64])
        text = chars_to_string(chars)
    end function c_string
end module ricemath_finite_fields_codes
