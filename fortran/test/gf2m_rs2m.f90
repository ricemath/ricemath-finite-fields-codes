! Replays tests/data/rs_gf2m.tsv through the GF(2^m) and Reed-Solomon functions, gives invalid
! inputs, and checks that every function of the C header has a binding in the Fortran source.
program gf2m_rs2m
    use, intrinsic :: iso_c_binding
    use ricemath_finite_fields_codes
    implicit none
    integer, parameter :: cap = 512
    type :: str_t
        character(len=:), allocatable :: text
    end type str_t
    character(len=8192) :: line, path
    character(len=:), allocatable :: source
    type(str_t) :: c(9)
    integer :: unit, io, rows, status
    character(len=64) :: name

    call get_environment_variable("RICEMATH_FFC_RS_DATA", path, status=status)
    if (status /= 0) path = "../tests/data/rs_gf2m.tsv"
    rows = 0
    open (newunit=unit, file=trim(path), status="old", action="read")
    do
        read (unit, "(a)", iostat=io) line
        if (io /= 0) exit
        if (line(1:1) == "#" .or. line(1:4) == "kind") cycle
        call split(trim(line), c)
        call replay_row(c)
        rows = rows + 1
    end do
    close (unit)
    if (rows < 1000) error stop "too few rows"
    print "(a, i0)", "gf2m_rs2m replay: rows ", rows
    call check_errors()

    call get_environment_variable("RICEMATH_FFC_SOURCE", path, status=status)
    if (status /= 0) path = "src/ricemath_finite_fields_codes.f90"
    source = slurp(trim(path))
    call missing_name(source, name)
    if (len_trim(name) > 0) then
        print *, "not in the Fortran source: ", trim(name)
        error stop "coverage failed"
    end if
    ! A copy of the source without one function must fail and name that function.
    source = replace_first(source, 'rm_finitefieldscodes_gf2m_add"', 'removed"')
    call missing_name(source, name)
    if (trim(name) /= "gf2m_add") error stop "coverage test does not name the missing function"
    print "(a)", "gf2m_rs2m coverage: ok"

contains

    subroutine split(text, parts)
        character(len=*), intent(in) :: text
        type(str_t), intent(inout) :: parts(9)
        integer :: first, i, stop_at

        first = 1
        do i = 1, 9
            stop_at = index(text(first:), achar(9))
            if (stop_at == 0) then
                parts(i)%text = text(first:)
            else
                parts(i)%text = text(first:first + stop_at - 2)
                first = first + stop_at
            end if
        end do
    end subroutine split

    function to_int(text) result(value)
        character(len=*), intent(in) :: text
        integer(c_int64_t) :: value
        read (text, *) value
    end function to_int

    ! A comma list of numbers; "-" is the empty list.
    subroutine to_list(text, values, n)
        character(len=*), intent(in) :: text
        integer(c_int32_t), intent(out) :: values(cap)
        integer(c_size_t), intent(out) :: n
        integer :: first, length

        values = 0
        n = 0
        if (text == "-") return
        first = 1
        do while (first <= len(text))
            length = index(text(first:), ",") - 1
            if (length < 0) length = len(text) - first + 1
            n = n + 1
            values(n) = int(to_int(text(first:first + length - 1)), c_int32_t)
            first = first + length + 1
        end do
    end subroutine to_list

    subroutine replay_row(p)
        type(str_t), intent(in) :: p(9)
        integer(c_size_t) :: m, n, k, fr, nw, ne, nwant
        integer(c_int32_t) :: poly, word(cap), want(cap), era(cap), code
        integer(c_int16_t) :: out(cap), scratch(8 * cap), sym
        integer(c_int8_t) :: bytes(cap), out8(cap)
        integer(c_size_t) :: erasures(cap), len_out, errors
        integer(c_int16_t) :: msg(cap)
        integer :: i

        m = int(to_int(p(2)%text), c_size_t)
        poly = int(to_int(p(3)%text), c_int32_t)
        fr = int(to_int(p(4)%text), c_size_t)
        n = int(to_int(p(5)%text), c_size_t)
        k = int(to_int(p(6)%text), c_size_t)
        sym = 0
        select case (p(1)%text)
        case ("mul")
            code = ffc_gf2m_mul(m, poly, int(to_int(p(7)%text), c_int16_t), &
                int(to_int(p(8)%text), c_int16_t), sym)
            call expect(code == 0 .and. ffc_to_unsigned16(sym) == to_int(p(9)%text), p)
        case ("inv")
            code = ffc_gf2m_inv(m, poly, int(to_int(p(7)%text), c_int16_t), sym)
            call expect(code == 0 .and. ffc_to_unsigned16(sym) == to_int(p(9)%text), p)
        case ("pow")
            code = ffc_gf2m_pow(m, poly, int(to_int(p(7)%text), c_int16_t), to_int(p(8)%text), sym)
            call expect(code == 0 .and. ffc_to_unsigned16(sym) == to_int(p(9)%text), p)
        case ("gen")
            code = ffc_rs2m_generator(m, poly, n - k, fr, out, int(cap, c_size_t), len_out)
            call to_list(p(9)%text, want, nwant)
            call expect(code == 0 .and. len_out == nwant, p)
            call expect(all(ffc_to_unsigned16(out(1:nwant)) == want(1:nwant)), p)
        case ("enc")
            call to_list(p(7)%text, word, nw)
            call to_list(p(9)%text, want, nwant)
            msg = ffc_from_unsigned16(word)
            code = ffc_rs2m_encode(m, poly, n, k, fr, msg, nw, out, int(cap, c_size_t), scratch, &
                int(8 * cap, c_size_t))
            call expect(code == 0 .and. all(ffc_to_unsigned16(out(1:nwant)) == want(1:nwant)), p)
            if (m == 8) then
                bytes = int(word, c_int8_t)
                code = ffc_rs2m_encode_bytes(m, poly, n, k, fr, bytes, nw, out8, &
                    int(cap, c_size_t), scratch, int(8 * cap, c_size_t))
                call expect(code == 0 .and. all(iand(int(out8(1:nwant), c_int32_t), 255) == want(1:nwant)), p)
            end if
        case ("syn")
            call to_list(p(7)%text, word, nw)
            call to_list(p(9)%text, want, nwant)
            code = ffc_rs2m_syndromes(m, poly, n, k, fr, ffc_from_unsigned16(word), nw, out, &
                int(cap, c_size_t))
            call expect(code == 0 .and. all(ffc_to_unsigned16(out(1:nwant)) == want(1:nwant)), p)
        case ("dec")
            call to_list(p(7)%text, word, nw)
            call to_list(p(8)%text, era, ne)
            erasures = int(era, c_size_t)
            errors = 0
            code = ffc_rs2m_decode(m, poly, n, k, fr, ffc_from_unsigned16(word), nw, erasures, &
                ne, out, int(cap, c_size_t), scratch, int(8 * cap, c_size_t), errors)
            if (p(9)%text == "FAIL") then
                call expect(ffc_error_kind(code) == FFC_DECODING_FAILURE, p)
            else
                call to_list(p(9)%text, want, nwant)
                call expect(code == 0 .and. all(ffc_to_unsigned16(out(1:nwant)) == want(1:nwant)), p)
                if (m == 8) then
                    bytes = int(word, c_int8_t)
                    code = ffc_rs2m_decode_bytes(m, poly, n, k, fr, bytes, nw, erasures, ne, out8, &
                        int(cap, c_size_t), scratch, int(8 * cap, c_size_t), errors)
                    call expect(code == 0 .and. &
                        all(iand(int(out8(1:nwant), c_int32_t), 255) == want(1:nwant)), p)
                end if
            end if
        end select
        i = 0
    end subroutine replay_row

    subroutine expect(ok, p)
        logical, intent(in) :: ok
        type(str_t), intent(in) :: p(9)
        if (.not. ok) then
            print *, "row failed: ", p(1)%text, " ", p(2)%text, " ", p(7)%text
            error stop "replay failed"
        end if
    end subroutine expect

    subroutine check_errors()
        type(ffc_error_detail) :: detail
        integer(c_int16_t) :: sym, tables(64), scratch(64), out(16)
        integer(c_size_t) :: len_out

        ! An invalid input gives the code of the C library and the name of the argument.
        if (ffc_error_kind(ffc_gf2m_mul(4_c_size_t, 19_c_int32_t, 99_c_int16_t, 1_c_int16_t, sym, detail)) &
            /= FFC_INVALID_INPUT) &
            error stop "gf2m_mul: invalid symbol was accepted"
        if (ffc_gf2m_inv(4_c_size_t, 19_c_int32_t, 0_c_int16_t, sym) == 0) &
            error stop "gf2m_inv: zero was accepted"
        if (ffc_gf2m_fill_tables(4_c_size_t, 19_c_int32_t, tables, 4_c_size_t, tables, 4_c_size_t) == 0) &
            error stop "gf2m_fill_tables: short table was accepted"
        if (ffc_rs2m_generator(4_c_size_t, 19_c_int32_t, 0_c_size_t, 0_c_size_t, out, 16_c_size_t, len_out) == 0) &
            error stop "rs2m_generator: zero parity was accepted"
        if (ffc_rs2m_encode(4_c_size_t, 19_c_int32_t, 15_c_size_t, 11_c_size_t, 0_c_size_t, out, 10_c_size_t, &
            out, 16_c_size_t, scratch, 64_c_size_t) == 0) error stop "rs2m_encode: short message was accepted"
        print "(a)", "gf2m_rs2m errors: ok"
    end subroutine check_errors

    function slurp(file) result(text)
        character(len=*), intent(in) :: file
        character(len=:), allocatable :: text
        integer :: unit, size_in_bytes

        open (newunit=unit, file=file, status="old", action="read", access="stream", form="unformatted")
        inquire (unit=unit, size=size_in_bytes)
        allocate (character(len=size_in_bytes) :: text)
        read (unit) text
        close (unit)
    end function slurp

    function replace_first(text, old, new) result(changed)
        character(len=*), intent(in) :: text, old, new
        character(len=:), allocatable :: changed
        integer :: at

        at = index(text, old)
        if (at == 0) error stop "text to replace not found"
        changed = text(1:at - 1) // new // text(at + len(old):)
    end function replace_first

    ! The first function of the C header that the Fortran source does not bind.
    subroutine missing_name(text, name)
        character(len=*), intent(in) :: text
        character(len=*), intent(out) :: name
        character(len=8192) :: header_path, row
        integer :: unit, io, first, last

        name = ""
        call get_environment_variable("RICEMATH_FFC_HEADER", header_path, status=io)
        if (io /= 0) header_path = "../capi/include/ricemath_finitefieldscodes.h"
        open (newunit=unit, file=trim(header_path), status="old", action="read")
        do
            read (unit, "(a)", iostat=io) row
            if (io /= 0) exit
            if (row(1:8) /= "int32_t " .and. row(1:11) /= "const char ") cycle
            first = index(row, "rm_finitefieldscodes_")
            last = index(row, "(")
            if (first == 0 .or. last < first) cycle
            if (index(text, 'name="' // row(first:last - 1) // '"') == 0) then
                name = row(first + 21:last - 1)
                exit
            end if
        end do
        close (unit)
    end subroutine missing_name
end program gf2m_rs2m
