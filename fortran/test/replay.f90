! Replays the rows of the repository fixtures through the Fortran module and compares the
! result text. ext:: and most field:: rows are skipped: the C library has no such function.
program replay
    use, intrinsic :: iso_c_binding
    use ricemath_finite_fields_codes
    implicit none
    integer, parameter :: i16 = selected_int_kind(38)
    integer, parameter :: cap = 512
    character(len=8192) :: line, path
    character(len=:), allocatable :: fname, args, want_error, want, got, got_error
    integer :: unit, io, rows, failures, status, pass

    rows = 0
    failures = 0
    call get_environment_variable("RICEMATH_FFC_FIXTURES", path, status=status)
    if (status /= 0) path = "../tests/fixtures/values.tsv"
    do pass = 1, 2
    open (newunit=unit, file=trim(path), status="old", action="read")
    do
        read (unit, "(a)", iostat=io) line
        if (io /= 0) exit
        if (line(1:1) == "#" .or. line(1:8) == "function") cycle
        if (len_trim(line) == len(line)) error stop "fixture line too long"
        fname = column(1)
        args = column(3)
        want_error = column(4)
        want = column(5)
        if (index(fname, "ext::") == 1) cycle
        if (index(fname, "field::") == 1 .and. fname /= "field::is_prime") cycle
        call run(fname(index(fname, "::") + 2:))
        rows = rows + 1
        if (got /= want .or. got_error /= want_error) then
            failures = failures + 1
            if (failures <= 10) print *, fname, " ", args, ": want ", want_error, " ", want, &
                ", got ", got_error, " ", got
        end if
    end do
    close (unit)
    ! The second pass replays the transform fixtures, which sit beside the fixtures folder.
    path = path(1:index(path, "fixtures/", back=.true.) - 1) // "data/ntt.tsv"
    end do
    print "(a, i0, a, i0)", "replay: rows ", rows, ", failures ", failures
    if (failures > 0 .or. rows < 2000) error stop "replay failed"
    call check_c_results()
    call check_errors()
    call check_cyclic_and_root()

contains

    function column(n) result(text)
        integer, intent(in) :: n
        character(len=:), allocatable :: text
        integer :: i, first, length

        first = 1
        do i = 1, n - 1
            first = first + index(line(first:), achar(9))
        end do
        length = index(line(first:), achar(9)) - 1
        if (length < 0) length = len_trim(line(first:))
        text = line(first:first + length - 1)
    end function column

    function arg(name) result(text)
        character(len=*), intent(in) :: name
        character(len=:), allocatable :: text, all
        integer :: first, length

        all = ";" // args // ";"
        first = index(all, ";" // name // "=")
        if (first == 0) error stop "missing argument"
        first = first + len(name) + 2
        length = index(all(first:), ";") - 1
        text = all(first:first + length - 1)
    end function arg

    ! An unsigned decimal number, as the 64 bits that C sees.
    function parse(text) result(value)
        character(len=*), intent(in) :: text
        integer(c_int64_t) :: value
        integer(i16) :: wide
        integer :: i

        wide = 0
        do i = 1, len(text)
            wide = wide * 10 + (iachar(text(i:i)) - iachar("0"))
        end do
        if (wide >= 2_i16**63) wide = wide - 2_i16**64
        value = int(wide, c_int64_t)
    end function parse

    function u64(name) result(value)
        character(len=*), intent(in) :: name
        integer(c_int64_t) :: value
        value = parse(arg(name))
    end function u64

    function u32(name) result(value)
        character(len=*), intent(in) :: name
        integer(c_int32_t) :: value
        value = ffc_from_unsigned(u64(name))
    end function u32

    function sz(name) result(value)
        character(len=*), intent(in) :: name
        integer(c_size_t) :: value
        value = int(u64(name), c_size_t)
    end function sz

    subroutine list64(name, values, n)
        character(len=*), intent(in) :: name
        integer(c_int64_t), intent(out) :: values(cap)
        integer(c_size_t), intent(out) :: n
        character(len=:), allocatable :: text
        integer :: first, length

        text = arg(name)
        text = text(2:len(text) - 1) // ","
        values = 0
        n = 0
        first = 1
        do while (first < len(text))
            length = index(text(first:), ",") - 1
            n = n + 1
            values(n) = parse(text(first:first + length - 1))
            first = first + length + 1
        end do
    end subroutine list64

    subroutine list(name, values, n)
        character(len=*), intent(in) :: name
        integer(c_int32_t), intent(out) :: values(cap)
        integer(c_size_t), intent(out) :: n
        integer(c_int64_t) :: wide(cap)

        call list64(name, wide, n)
        values = ffc_from_unsigned(wide)
    end subroutine list

    ! Decimal text of the unsigned value of 64 bits.
    function num(value) result(text)
        integer(c_int64_t), intent(in) :: value
        character(len=:), allocatable :: text
        text = ffc_u128_string(ffc_u128(value, 0_c_int64_t))
    end function num

    function num32(value) result(text)
        integer(c_int32_t), intent(in) :: value
        character(len=:), allocatable :: text
        text = num(ffc_to_unsigned(value))
    end function num32

    function numz(value) result(text)
        integer(c_size_t), intent(in) :: value
        character(len=:), allocatable :: text
        text = num(int(value, c_int64_t))
    end function numz

    function join(values) result(text)
        integer(c_int32_t), intent(in) :: values(:)
        character(len=:), allocatable :: text
        integer :: i

        text = "["
        do i = 1, size(values)
            if (i > 1) text = text // ","
            text = text // num32(values(i))
        end do
        text = text // "]"
    end function join

    function join64(values) result(text)
        integer(c_int64_t), intent(in) :: values(:)
        character(len=:), allocatable :: text
        integer :: i

        text = "["
        do i = 1, size(values)
            if (i > 1) text = text // ","
            text = text // num(values(i))
        end do
        text = text // "]"
    end function join64

    function truth(value) result(text)
        integer(c_int32_t), intent(in) :: value
        character(len=:), allocatable :: text
        text = "value=false"
        if (value /= 0) text = "value=true"
    end function truth

    function signed_text(value) result(text)
        type(ffc_i128), intent(in) :: value
        character(len=:), allocatable :: text
        integer(i16) :: wide
        character(len=48) :: buffer

        wide = modulo(int(value%lo, i16), 2_i16**64) + int(value%hi, i16) * 2_i16**64
        write (buffer, "(i0)") wide
        text = trim(buffer)
    end function signed_text

    function decoded(d) result(text)
        type(ffc_binary_decoded), intent(in) :: d
        character(len=:), allocatable :: text
        text = "codeword=" // num(d%codeword) // ";message=" // num(d%message) // &
            ";errors=" // num32(d%errors)
    end function decoded

    function factors(f, n) result(text)
        type(ffc_factor_t), intent(in) :: f(:)
        integer(c_size_t), intent(in) :: n
        character(len=:), allocatable :: text
        integer :: i

        text = "factors=-"
        do i = 1, int(n)
            if (i == 1) text = "factors="
            if (i > 1) text = text // "|"
            text = text // join(f(i)%coeffs(1:f(i)%len)) // "^" // num32(f(i)%multiplicity)
        end do
    end function factors

    ! Calls the function of one row and sets got and got_error.
    subroutine run(name)
        character(len=*), intent(in) :: name
        integer(c_int32_t) :: a(cap), b(cap), m(cap), o(cap), o2(cap), v, found, code
        integer(c_int64_t) :: wa(cap), wo(cap), w
        integer(c_size_t) :: an, bn, mn, on, o2n, z, total
        type(ffc_error_detail) :: d
        type(ffc_binary_decoded) :: dec
        type(ffc_factor_t) :: f(70)
        type(ffc_u128) :: big
        type(ffc_i128) :: signed

        got = ""
        o = 0
        wo = 0
        on = 0
        total = cap
        select case (name)
        case ("is_prime")
            code = ffc_is_prime(u32("n"), v, d)
            got = truth(v)
        case ("degree")
            call list("a", a, an)
            code = ffc_poly_degree(a, an, z, found, d)
            got = "value=none"
            if (found /= 0) got = "value=" // numz(z)
        case ("add", "sub", "mul", "rem", "gcd")
            call list("a", a, an)
            call list("b", b, bn)
            select case (name)
            case ("add")
                code = ffc_poly_add(u32("p"), a, an, b, bn, o, total, on, d)
            case ("sub")
                code = ffc_poly_sub(u32("p"), a, an, b, bn, o, total, on, d)
            case ("mul")
                code = ffc_poly_mul(u32("p"), a, an, b, bn, o, total, on, d)
            case ("rem")
                code = ffc_poly_rem(u32("p"), a, an, b, bn, o, total, on, d)
            case default
                code = ffc_poly_gcd(u32("p"), a, an, b, bn, o, total, on, d)
            end select
            got = "out=" // join(o(1:on))
        case ("div_rem")
            call list("a", a, an)
            call list("b", b, bn)
            code = ffc_poly_div_rem(u32("p"), a, an, b, bn, o, total, on, o2, total, o2n, d)
            if (code == 0) got = "q=" // join(o(1:on)) // ";r=" // join(o2(1:o2n))
        case ("scale")
            call list("a", a, an)
            code = ffc_poly_scale(u32("p"), a, an, u32("c"), o, total, on, d)
            got = "out=" // join(o(1:on))
        case ("monic", "derivative")
            call list("a", a, an)
            if (name == "monic") then
                code = ffc_poly_monic(u32("p"), a, an, o, total, on, d)
            else
                code = ffc_poly_derivative(u32("p"), a, an, o, total, on, d)
            end if
            got = "out=" // join(o(1:on))
        case ("eval")
            call list("a", a, an)
            code = ffc_poly_eval(u32("p"), a, an, u32("x"), v, d)
            got = "value=" // num32(v)
        case ("mul_mod")
            call list("a", a, an)
            call list("b", b, bn)
            call list("m", m, mn)
            code = ffc_poly_mul_mod(u32("p"), a, an, b, bn, m, mn, o, total, on, d)
            got = "out=" // join(o(1:on))
        case ("pow_mod")
            call list("a", a, an)
            call list("m", m, mn)
            code = ffc_poly_pow_mod(u32("p"), a, an, u64("e"), m, mn, o, total, on, d)
            got = "out=" // join(o(1:on))
        case ("ntt", "intt")
            call list("data", a, an)
            total = an
            if (name == "ntt") then
                code = ffc_ntt(u32("p"), a, an, u32("root"), o, total, on, d)
            else
                code = ffc_intt(u32("p"), a, an, u32("root"), o, total, on, d)
            end if
            got = "out=" // join(o(1:on))
        case ("convolve_mod")
            call list("a", a, an)
            call list("b", b, bn)
            total = 1
            do while (total < an + bn - 1)
                total = total * 2
            end do
            code = ffc_convolve_mod(u32("p"), a, an, b, bn, o, total, o2, total, on, d)
            got = "out=" // join(o(1:on))
        case ("is_irreducible", "is_primitive")
            call list("f", a, an)
            if (name == "is_irreducible") then
                code = ffc_is_irreducible(u32("p"), a, an, v, d)
            else
                code = ffc_is_primitive(u32("p"), a, an, v, d)
            end if
            got = truth(v)
        case ("order_of_x")
            call list("f", a, an)
            code = ffc_order_of_x(u32("p"), a, an, w, d)
            got = "value=" // num(w)
        case ("first_irreducible", "first_primitive")
            if (name == "first_irreducible") then
                code = ffc_first_irreducible(u32("p"), sz("m"), o, total, on, d)
            else
                code = ffc_first_primitive(u32("p"), sz("m"), o, total, on, d)
            end if
            got = "out=" // join(o(1:on))
        case ("squarefree_factorization", "distinct_degree_factorization", "factor", &
              "equal_degree_factorization")
            call list("f", a, an)
            total = size(f)
            select case (name)
            case ("squarefree_factorization")
                code = ffc_squarefree_factorization(u32("p"), a, an, f, total, on, d)
            case ("distinct_degree_factorization")
                code = ffc_distinct_degree_factorization(u32("p"), a, an, f, total, on, d)
            case ("factor")
                code = ffc_factor(u32("p"), a, an, f, total, on, d)
            case default
                code = ffc_equal_degree_factorization(u32("p"), a, an, sz("d"), f, total, on, d)
            end select
            if (code == 0) got = factors(f, on)
        case ("hamming_encode")
            code = ffc_hamming_encode(u32("r"), u64("message"), w, d)
            got = "value=" // num(w)
        case ("extended_hamming_encode")
            code = ffc_extended_hamming_encode(u32("r"), u64("message"), w, d)
            got = "value=" // num(w)
        case ("hamming_syndrome")
            code = ffc_hamming_syndrome(u32("r"), u64("word"), v, d)
            got = "value=" // num32(v)
        case ("hamming_decode")
            code = ffc_hamming_decode(u32("r"), u64("word"), dec, d)
            got = decoded(dec)
        case ("extended_hamming_decode")
            code = ffc_extended_hamming_decode(u32("r"), u64("word"), dec, d)
            got = decoded(dec)
        case ("rm_dimension")
            code = ffc_rm_dimension(u32("r"), u32("m"), v, d)
            got = "value=" // num32(v)
        case ("rm_generator")
            code = ffc_rm_generator(u32("r"), u32("m"), wo, total, on, d)
            got = "rows=" // join64(wo(1:on))
        case ("rm_encode")
            code = ffc_rm_encode(u32("r"), u32("m"), u64("message"), w, d)
            got = "value=" // num(w)
        case ("rm_decode")
            code = ffc_rm_decode(u32("r"), u32("m"), u64("word"), dec, d)
            got = decoded(dec)
        case ("weight_distribution")
            call list("generator", a, an)
            code = ffc_weight_distribution(u32("p"), sz("n"), sz("k"), a, an, wo, total, d)
            if (code == 0) got = "out=" // join64(wo(1:sz("n") + 1))
        case ("macwilliams")
            call list64("a", wa, an)
            code = ffc_macwilliams(u32("q"), sz("n"), u32("k"), wa, an, wo, total, d)
            if (code == 0) got = "out=" // join64(wo(1:sz("n") + 1))
        case ("krawtchouk")
            code = ffc_krawtchouk(u32("q"), u32("n"), u32("j"), u32("x"), signed, d)
            got = "value=" // signed_text(signed)
        case ("sphere_volume")
            code = ffc_sphere_volume(u32("q"), u32("n"), u32("r"), big, d)
            got = "value=" // ffc_u128_string(big)
        case ("singleton_bound")
            code = ffc_singleton_bound(u32("q"), u32("n"), u32("d"), big, d)
            got = "value=" // ffc_u128_string(big)
        case ("hamming_bound")
            code = ffc_hamming_bound(u32("q"), u32("n"), u32("d"), big, d)
            got = "value=" // ffc_u128_string(big)
        case ("gilbert_varshamov_bound")
            code = ffc_gilbert_varshamov_bound(u32("q"), u32("n"), u32("d"), big, d)
            got = "value=" // ffc_u128_string(big)
        case ("plotkin_bound")
            code = ffc_plotkin_bound(u32("n"), u32("d"), big, d)
            got = "value=" // ffc_u128_string(big)
        case ("griesmer_length")
            code = ffc_griesmer_length(u32("q"), u32("k"), u64("d"), w, d)
            got = "value=" // num(w)
        case ("rs_generator")
            code = ffc_rs_generator(u32("p"), sz("n"), sz("k"), u32("alpha"), o, total, on, d)
            got = "out=" // join(o(1:on))
        case ("rs_encode")
            call list("message", a, an)
            code = ffc_rs_encode(u32("p"), sz("n"), sz("k"), u32("alpha"), a, an, o, total, d)
            if (code == 0) got = "out=" // join(o(1:sz("n")))
        case ("rs_syndromes")
            call list("word", a, an)
            code = ffc_rs_syndromes(u32("p"), sz("n"), sz("k"), u32("alpha"), a, an, o, total, d)
            if (code == 0) got = "out=" // join(o(1:sz("n") - sz("k")))
        case ("rs_decode")
            call list("word", a, an)
            code = ffc_rs_decode(u32("p"), sz("n"), sz("k"), u32("alpha"), a, an, o, total, z, d)
            if (code == 0) got = "out=" // join(o(1:sz("n"))) // ";errors=" // numz(z)
        case ("bch_generator")
            code = ffc_bch_generator(u32("m"), u32("prim"), u32("t"), w, d)
            got = "value=" // num(w)
        case ("bch_dimension")
            code = ffc_bch_dimension(u32("m"), u32("prim"), u32("t"), v, d)
            got = "value=" // num32(v)
        case ("bch_encode")
            code = ffc_bch_encode(u32("m"), u32("prim"), u32("t"), u64("message"), w, d)
            got = "value=" // num(w)
        case ("bch_syndromes")
            code = ffc_bch_syndromes(u32("m"), u32("prim"), u32("t"), u64("word"), o, total, d)
            if (code == 0) got = "out=" // join(o(1:2 * sz("t")))
        case ("bch_decode")
            code = ffc_bch_decode(u32("m"), u32("prim"), u32("t"), u64("word"), dec, d)
            got = decoded(dec)
        case default
            error stop "no replay for " // name
        end select
        got_error = "-"
        if (code /= 0) then
            got = "-"
            select case (ffc_error_kind(code))
            case (FFC_INVALID_INPUT)
                got_error = "InvalidInput:" // ffc_field(d)
            case (FFC_BUFFER_TOO_SMALL)
                got_error = "BufferTooSmall:" // ffc_field(d)
            case (FFC_NO_INVERSE)
                got_error = "NoInverse"
            case (FFC_NO_VALUE)
                got_error = "NoValue"
            case (FFC_OVERFLOW)
                got_error = "Overflow"
            case (FFC_DECODING_FAILURE)
                got_error = "DecodingFailure"
            case default
                got_error = ffc_error_kind_name(code)
            end select
        end if
    end subroutine run

    ! The functions without a fixture row give what a C caller gets.
    subroutine check_c_results()
        interface
            subroutine reference(v) bind(c, name="ffc_test_reference")
                import :: c_int64_t
                integer(c_int64_t), intent(inout) :: v(*)
            end subroutine reference
        end interface
        integer(c_int64_t) :: v(20), mine(20), w
        integer(c_int32_t) :: out(6), status_sum
        integer(c_size_t) :: errors
        type(ffc_qr_generators_t) :: qr
        type(ffc_u128) :: count
        type(ffc_binary_decoded) :: d

        call reference(v)
        mine = 0
        status_sum = ffc_rs_decode_erasures(7, 6_c_size_t, 2_c_size_t, 3, [0, 3, 0, 0, 0, 0], &
            6_c_size_t, [1_c_size_t], 1_c_size_t, out, 6_c_size_t, errors)
        mine(2:7) = out
        mine(8) = errors
        status_sum = status_sum + ffc_qr_generators(7, qr)
        mine(9:10) = [qr%g1, qr%g2]
        status_sum = status_sum + ffc_cyclic_encode(7, 11_c_int64_t, 5_c_int64_t, w)
        mine(11) = w
        status_sum = status_sum + ffc_count_irreducible(2, 8_c_size_t, count)
        mine(12) = count%lo
        status_sum = status_sum + ffc_count_primitive(2, 8_c_size_t, w)
        mine(13) = w
        status_sum = status_sum + ffc_rm1_decode_ml(3, int(z"5b", c_int64_t), d)
        mine(14:16) = [d%codeword, d%message, int(d%errors, c_int64_t)]
        status_sum = status_sum + ffc_rm1_decode_soft(3, [5, -3, 7, 2, -6, 4, 1, -8], &
            8_c_size_t, d)
        mine(17:19) = [d%codeword, d%message, int(d%errors, c_int64_t)]
        mine(1) = status_sum
        if (any(mine /= v)) error stop "results differ from the C results"
        if (len(ffc_version()) == 0) error stop "no version"
    end subroutine check_c_results

    ! Rejected input gives a status, with and without a detail; the program goes on.
    subroutine check_errors()
        integer(c_int64_t) :: w
        integer(c_int32_t) :: out(2), code
        type(ffc_error_detail) :: d

        code = ffc_hamming_encode(1, 0_c_int64_t, w)
        if (ffc_error_kind(code) /= FFC_INVALID_INPUT) error stop "bad r accepted"
        code = ffc_rs_generator(7, 6_c_size_t, 2_c_size_t, 3, out, 2_c_size_t, w, d)
        if (ffc_error_kind(code) /= FFC_BUFFER_TOO_SMALL) error stop "small buffer accepted"
        if (len(ffc_reason(d)) == 0) error stop "no reason"
        if (ffc_error_kind_name(code) /= "buffer_too_small") error stop "wrong kind name"
        print "(a)", "replay: C results and rejected input agree"
    end subroutine check_errors
    ! Given p = 17, when ntt_root and convolve_cyclic_mod run, then the root has order n and the
    ! cyclic product equals the wrapped sum computed here.
    subroutine check_cyclic_and_root()
        integer(c_int32_t) :: root, code, a(4), b(4), o(4), s(4), want(4), k, i
        integer(c_size_t) :: n
        type(ffc_error_detail) :: d

        code = ffc_ntt_root(17_c_int32_t, 4_c_size_t, root, d)
        if (code /= 0) error stop "ntt_root failed"
        if (modulo(root**4, 17) /= 1 .or. modulo(root**2, 17) == 1) error stop "wrong root order"
        code = ffc_ntt_root(17_c_int32_t, 3_c_size_t, root, d)
        if (code == 0) error stop "ntt_root accepted n = 3"
        a = [1, 2, 3, 4]
        b = [5, 6, 7, 8]
        code = ffc_convolve_cyclic_mod(17_c_int32_t, a, 4_c_size_t, b, 4_c_size_t, o, 4_c_size_t, &
            s, 4_c_size_t, n, d)
        if (code /= 0 .or. n /= 4) error stop "cyclic convolution failed"
        do k = 0, 3
            want(k + 1) = 0
            do i = 0, 3
                want(k + 1) = modulo(want(k + 1) + a(i + 1) * b(modulo(k - i, 4) + 1), 17)
            end do
        end do
        if (any(o /= want)) error stop "cyclic convolution differs"
    end subroutine check_cyclic_and_root
end program replay
