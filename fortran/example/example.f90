program example
    use, intrinsic :: iso_c_binding
    use ricemath_finite_fields_codes
    implicit none
    integer(c_int64_t) :: word
    integer(c_int32_t) :: code
    type(ffc_binary_decoded) :: decoded
    type(ffc_error_detail) :: detail

    code = ffc_hamming_encode(3, 5_c_int64_t, word)
    if (code /= FFC_OK) error stop "encode failed"
    print "(a, i0)", "codeword: ", word

    ! Damage one bit, then repair it.
    word = ieor(word, 4_c_int64_t)
    code = ffc_hamming_decode(3, word, decoded)
    if (code /= FFC_OK) error stop "decode failed"
    print "(a, i0, a, i0)", "message: ", decoded%message, ", bits repaired: ", decoded%errors

    ! A wrong input gives an error code.
    code = ffc_hamming_encode(1, 0_c_int64_t, word, detail)
    print "(4a)", "error: ", ffc_error_kind_name(code), ", argument: ", ffc_field(detail)
end program example
