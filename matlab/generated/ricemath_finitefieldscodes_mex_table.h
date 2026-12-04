static mxArray *call_is_prime(const mxArray **args) {
    const mwSize count = mxGetNumberOfElements(args[0]);
    mxArray *result = mxCreateNumericArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), mxUINT32_CLASS, mxREAL);
    for (mwIndex index = 0; index < count; ++index) {
        uint32_t out;
        RmFinitefieldscodesErrorDetail detail = {0};
        const uint32_t n = (uint32_t)integer(args[0], index, 4294967296.0);
        check(rm_finitefieldscodes_is_prime(n, &out, &detail), &detail);
        memcpy((char *)mxGetData(result) + index * sizeof(out), &out, sizeof(out));
    }
    return result;
}
static mxArray *call_krawtchouk(const mxArray **args) {
    const mwSize count = mxGetNumberOfElements(args[0]);
    const char *fields[] = {"lo", "hi"};
    mxArray *result = mxCreateStructArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), 2, fields);
    for (mwIndex index = 0; index < count; ++index) {
        RmFinitefieldscodesI128 out;
        RmFinitefieldscodesErrorDetail detail = {0};
        const uint32_t q = (uint32_t)integer(args[0], index, 4294967296.0);
        const uint32_t n = (uint32_t)integer(args[1], index, 4294967296.0);
        const uint32_t j = (uint32_t)integer(args[2], index, 4294967296.0);
        const uint32_t x = (uint32_t)integer(args[3], index, 4294967296.0);
        check(rm_finitefieldscodes_krawtchouk(q, n, j, x, &out, &detail), &detail);
        mxSetFieldByNumber(result, index, 0, scalar(&out.lo, mxUINT64_CLASS));
        mxSetFieldByNumber(result, index, 1, scalar(&out.hi, mxINT64_CLASS));
    }
    return result;
}
static mxArray *call_bch_generator(const mxArray **args) {
    const mwSize count = mxGetNumberOfElements(args[0]);
    mxArray *result = mxCreateNumericArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), mxUINT64_CLASS, mxREAL);
    for (mwIndex index = 0; index < count; ++index) {
        uint64_t out;
        RmFinitefieldscodesErrorDetail detail = {0};
        const uint32_t m = (uint32_t)integer(args[0], index, 4294967296.0);
        const uint32_t prim = (uint32_t)integer(args[1], index, 4294967296.0);
        const uint32_t t = (uint32_t)integer(args[2], index, 4294967296.0);
        check(rm_finitefieldscodes_bch_generator(m, prim, t, &out, &detail), &detail);
        memcpy((char *)mxGetData(result) + index * sizeof(out), &out, sizeof(out));
    }
    return result;
}
static mxArray *call_bch_dimension(const mxArray **args) {
    const mwSize count = mxGetNumberOfElements(args[0]);
    mxArray *result = mxCreateNumericArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), mxUINT32_CLASS, mxREAL);
    for (mwIndex index = 0; index < count; ++index) {
        uint32_t out;
        RmFinitefieldscodesErrorDetail detail = {0};
        const uint32_t m = (uint32_t)integer(args[0], index, 4294967296.0);
        const uint32_t prim = (uint32_t)integer(args[1], index, 4294967296.0);
        const uint32_t t = (uint32_t)integer(args[2], index, 4294967296.0);
        check(rm_finitefieldscodes_bch_dimension(m, prim, t, &out, &detail), &detail);
        memcpy((char *)mxGetData(result) + index * sizeof(out), &out, sizeof(out));
    }
    return result;
}
static mxArray *call_bch_encode(const mxArray **args) {
    const mwSize count = mxGetNumberOfElements(args[0]);
    mxArray *result = mxCreateNumericArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), mxUINT64_CLASS, mxREAL);
    for (mwIndex index = 0; index < count; ++index) {
        uint64_t out;
        RmFinitefieldscodesErrorDetail detail = {0};
        const uint32_t m = (uint32_t)integer(args[0], index, 4294967296.0);
        const uint32_t prim = (uint32_t)integer(args[1], index, 4294967296.0);
        const uint32_t t = (uint32_t)integer(args[2], index, 4294967296.0);
        const uint64_t message = (uint64_t)integer(args[3], index, 18446744073709551616.0);
        check(rm_finitefieldscodes_bch_encode(m, prim, t, message, &out, &detail), &detail);
        memcpy((char *)mxGetData(result) + index * sizeof(out), &out, sizeof(out));
    }
    return result;
}
static mxArray *call_bch_syndromes(const mxArray **args) {
    const mwSize count = mxGetNumberOfElements(args[0]);
    mxArray *result = mxCreateNumericArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), mxUINT64_CLASS, mxREAL);
    for (mwIndex index = 0; index < count; ++index) {
        size_t out;
        RmFinitefieldscodesErrorDetail detail = {0};
        const uint32_t m = (uint32_t)integer(args[0], index, 4294967296.0);
        const uint32_t prim = (uint32_t)integer(args[1], index, 4294967296.0);
        const uint32_t t = (uint32_t)integer(args[2], index, 4294967296.0);
        const uint64_t word = (uint64_t)integer(args[3], index, 18446744073709551616.0);
        const uint32_t *out = (uint32_t)integer(args[4], index, 4294967296.0);
        check(rm_finitefieldscodes_bch_syndromes(m, prim, t, word, *out, &out, &detail), &detail);
        memcpy((char *)mxGetData(result) + index * sizeof(out), &out, sizeof(out));
    }
    return result;
}
static mxArray *call_qr_generators(const mxArray **args) {
    const mwSize count = mxGetNumberOfElements(args[0]);
    const char *fields[] = {"g1", "g2"};
    mxArray *result = mxCreateStructArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), 2, fields);
    for (mwIndex index = 0; index < count; ++index) {
        RmFinitefieldscodesQrGenerators out;
        RmFinitefieldscodesErrorDetail detail = {0};
        const uint32_t n = (uint32_t)integer(args[0], index, 4294967296.0);
        check(rm_finitefieldscodes_qr_generators(n, &out, &detail), &detail);
        mxSetFieldByNumber(result, index, 0, scalar(&out.g1, mxUINT64_CLASS));
        mxSetFieldByNumber(result, index, 1, scalar(&out.g2, mxUINT64_CLASS));
    }
    return result;
}
static mxArray *call_cyclic_encode(const mxArray **args) {
    const mwSize count = mxGetNumberOfElements(args[0]);
    mxArray *result = mxCreateNumericArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), mxUINT64_CLASS, mxREAL);
    for (mwIndex index = 0; index < count; ++index) {
        uint64_t out;
        RmFinitefieldscodesErrorDetail detail = {0};
        const uint32_t n = (uint32_t)integer(args[0], index, 4294967296.0);
        const uint64_t g = (uint64_t)integer(args[1], index, 18446744073709551616.0);
        const uint64_t message = (uint64_t)integer(args[2], index, 18446744073709551616.0);
        check(rm_finitefieldscodes_cyclic_encode(n, g, message, &out, &detail), &detail);
        memcpy((char *)mxGetData(result) + index * sizeof(out), &out, sizeof(out));
    }
    return result;
}
static mxArray *call_bch_decode(const mxArray **args) {
    const mwSize count = mxGetNumberOfElements(args[0]);
    const char *fields[] = {"codeword", "message", "errors"};
    mxArray *result = mxCreateStructArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), 3, fields);
    for (mwIndex index = 0; index < count; ++index) {
        RmFinitefieldscodesBinaryDecoded out;
        RmFinitefieldscodesErrorDetail detail = {0};
        const uint32_t m = (uint32_t)integer(args[0], index, 4294967296.0);
        const uint32_t prim = (uint32_t)integer(args[1], index, 4294967296.0);
        const uint32_t t = (uint32_t)integer(args[2], index, 4294967296.0);
        const uint64_t word = (uint64_t)integer(args[3], index, 18446744073709551616.0);
        check(rm_finitefieldscodes_bch_decode(m, prim, t, word, &out, &detail), &detail);
        mxSetFieldByNumber(result, index, 0, scalar(&out.codeword, mxUINT64_CLASS));
        mxSetFieldByNumber(result, index, 1, scalar(&out.message, mxUINT64_CLASS));
        mxSetFieldByNumber(result, index, 2, scalar(&out.errors, mxUINT32_CLASS));
    }
    return result;
}
static mxArray *call_sphere_volume(const mxArray **args) {
    const mwSize count = mxGetNumberOfElements(args[0]);
    const char *fields[] = {"lo", "hi"};
    mxArray *result = mxCreateStructArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), 2, fields);
    for (mwIndex index = 0; index < count; ++index) {
        RmFinitefieldscodesU128 out;
        RmFinitefieldscodesErrorDetail detail = {0};
        const uint32_t q = (uint32_t)integer(args[0], index, 4294967296.0);
        const uint32_t n = (uint32_t)integer(args[1], index, 4294967296.0);
        const uint32_t r = (uint32_t)integer(args[2], index, 4294967296.0);
        check(rm_finitefieldscodes_sphere_volume(q, n, r, &out, &detail), &detail);
        mxSetFieldByNumber(result, index, 0, scalar(&out.lo, mxUINT64_CLASS));
        mxSetFieldByNumber(result, index, 1, scalar(&out.hi, mxUINT64_CLASS));
    }
    return result;
}
static mxArray *call_plotkin_bound(const mxArray **args) {
    const mwSize count = mxGetNumberOfElements(args[0]);
    const char *fields[] = {"lo", "hi"};
    mxArray *result = mxCreateStructArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), 2, fields);
    for (mwIndex index = 0; index < count; ++index) {
        RmFinitefieldscodesU128 out;
        RmFinitefieldscodesErrorDetail detail = {0};
        const uint32_t n = (uint32_t)integer(args[0], index, 4294967296.0);
        const uint32_t d = (uint32_t)integer(args[1], index, 4294967296.0);
        check(rm_finitefieldscodes_plotkin_bound(n, d, &out, &detail), &detail);
        mxSetFieldByNumber(result, index, 0, scalar(&out.lo, mxUINT64_CLASS));
        mxSetFieldByNumber(result, index, 1, scalar(&out.hi, mxUINT64_CLASS));
    }
    return result;
}
static mxArray *call_griesmer_length(const mxArray **args) {
    const mwSize count = mxGetNumberOfElements(args[0]);
    mxArray *result = mxCreateNumericArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), mxUINT64_CLASS, mxREAL);
    for (mwIndex index = 0; index < count; ++index) {
        uint64_t out;
        RmFinitefieldscodesErrorDetail detail = {0};
        const uint32_t q = (uint32_t)integer(args[0], index, 4294967296.0);
        const uint32_t k = (uint32_t)integer(args[1], index, 4294967296.0);
        const uint64_t d = (uint64_t)integer(args[2], index, 18446744073709551616.0);
        check(rm_finitefieldscodes_griesmer_length(q, k, d, &out, &detail), &detail);
        memcpy((char *)mxGetData(result) + index * sizeof(out), &out, sizeof(out));
    }
    return result;
}
static mxArray *call_hamming_encode(const mxArray **args) {
    const mwSize count = mxGetNumberOfElements(args[0]);
    mxArray *result = mxCreateNumericArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), mxUINT64_CLASS, mxREAL);
    for (mwIndex index = 0; index < count; ++index) {
        uint64_t out;
        RmFinitefieldscodesErrorDetail detail = {0};
        const uint32_t r = (uint32_t)integer(args[0], index, 4294967296.0);
        const uint64_t message = (uint64_t)integer(args[1], index, 18446744073709551616.0);
        check(rm_finitefieldscodes_hamming_encode(r, message, &out, &detail), &detail);
        memcpy((char *)mxGetData(result) + index * sizeof(out), &out, sizeof(out));
    }
    return result;
}
static mxArray *call_hamming_syndrome(const mxArray **args) {
    const mwSize count = mxGetNumberOfElements(args[0]);
    mxArray *result = mxCreateNumericArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), mxUINT32_CLASS, mxREAL);
    for (mwIndex index = 0; index < count; ++index) {
        uint32_t out;
        RmFinitefieldscodesErrorDetail detail = {0};
        const uint32_t r = (uint32_t)integer(args[0], index, 4294967296.0);
        const uint64_t word = (uint64_t)integer(args[1], index, 18446744073709551616.0);
        check(rm_finitefieldscodes_hamming_syndrome(r, word, &out, &detail), &detail);
        memcpy((char *)mxGetData(result) + index * sizeof(out), &out, sizeof(out));
    }
    return result;
}
static mxArray *call_hamming_decode(const mxArray **args) {
    const mwSize count = mxGetNumberOfElements(args[0]);
    const char *fields[] = {"codeword", "message", "errors"};
    mxArray *result = mxCreateStructArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), 3, fields);
    for (mwIndex index = 0; index < count; ++index) {
        RmFinitefieldscodesBinaryDecoded out;
        RmFinitefieldscodesErrorDetail detail = {0};
        const uint32_t r = (uint32_t)integer(args[0], index, 4294967296.0);
        const uint64_t word = (uint64_t)integer(args[1], index, 18446744073709551616.0);
        check(rm_finitefieldscodes_hamming_decode(r, word, &out, &detail), &detail);
        mxSetFieldByNumber(result, index, 0, scalar(&out.codeword, mxUINT64_CLASS));
        mxSetFieldByNumber(result, index, 1, scalar(&out.message, mxUINT64_CLASS));
        mxSetFieldByNumber(result, index, 2, scalar(&out.errors, mxUINT32_CLASS));
    }
    return result;
}
static mxArray *call_extended_hamming_encode(const mxArray **args) {
    const mwSize count = mxGetNumberOfElements(args[0]);
    mxArray *result = mxCreateNumericArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), mxUINT64_CLASS, mxREAL);
    for (mwIndex index = 0; index < count; ++index) {
        uint64_t out;
        RmFinitefieldscodesErrorDetail detail = {0};
        const uint32_t r = (uint32_t)integer(args[0], index, 4294967296.0);
        const uint64_t message = (uint64_t)integer(args[1], index, 18446744073709551616.0);
        check(rm_finitefieldscodes_extended_hamming_encode(r, message, &out, &detail), &detail);
        memcpy((char *)mxGetData(result) + index * sizeof(out), &out, sizeof(out));
    }
    return result;
}
static mxArray *call_extended_hamming_decode(const mxArray **args) {
    const mwSize count = mxGetNumberOfElements(args[0]);
    const char *fields[] = {"codeword", "message", "errors"};
    mxArray *result = mxCreateStructArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), 3, fields);
    for (mwIndex index = 0; index < count; ++index) {
        RmFinitefieldscodesBinaryDecoded out;
        RmFinitefieldscodesErrorDetail detail = {0};
        const uint32_t r = (uint32_t)integer(args[0], index, 4294967296.0);
        const uint64_t word = (uint64_t)integer(args[1], index, 18446744073709551616.0);
        check(rm_finitefieldscodes_extended_hamming_decode(r, word, &out, &detail), &detail);
        mxSetFieldByNumber(result, index, 0, scalar(&out.codeword, mxUINT64_CLASS));
        mxSetFieldByNumber(result, index, 1, scalar(&out.message, mxUINT64_CLASS));
        mxSetFieldByNumber(result, index, 2, scalar(&out.errors, mxUINT32_CLASS));
    }
    return result;
}
static mxArray *call_count_irreducible(const mxArray **args) {
    const mwSize count = mxGetNumberOfElements(args[0]);
    const char *fields[] = {"lo", "hi"};
    mxArray *result = mxCreateStructArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), 2, fields);
    for (mwIndex index = 0; index < count; ++index) {
        RmFinitefieldscodesU128 out;
        RmFinitefieldscodesErrorDetail detail = {0};
        const uint32_t field = (uint32_t)integer(args[0], index, 4294967296.0);
        const size_t m = (size_t)integer(args[1], index, 18446744073709551616.0);
        check(rm_finitefieldscodes_count_irreducible(field, m, &out, &detail), &detail);
        mxSetFieldByNumber(result, index, 0, scalar(&out.lo, mxUINT64_CLASS));
        mxSetFieldByNumber(result, index, 1, scalar(&out.hi, mxUINT64_CLASS));
    }
    return result;
}
static mxArray *call_count_primitive(const mxArray **args) {
    const mwSize count = mxGetNumberOfElements(args[0]);
    mxArray *result = mxCreateNumericArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), mxUINT64_CLASS, mxREAL);
    for (mwIndex index = 0; index < count; ++index) {
        uint64_t out;
        RmFinitefieldscodesErrorDetail detail = {0};
        const uint32_t field = (uint32_t)integer(args[0], index, 4294967296.0);
        const size_t m = (size_t)integer(args[1], index, 18446744073709551616.0);
        check(rm_finitefieldscodes_count_primitive(field, m, &out, &detail), &detail);
        memcpy((char *)mxGetData(result) + index * sizeof(out), &out, sizeof(out));
    }
    return result;
}
static mxArray *call_rm_dimension(const mxArray **args) {
    const mwSize count = mxGetNumberOfElements(args[0]);
    mxArray *result = mxCreateNumericArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), mxUINT32_CLASS, mxREAL);
    for (mwIndex index = 0; index < count; ++index) {
        uint32_t out;
        RmFinitefieldscodesErrorDetail detail = {0};
        const uint32_t r = (uint32_t)integer(args[0], index, 4294967296.0);
        const uint32_t m = (uint32_t)integer(args[1], index, 4294967296.0);
        check(rm_finitefieldscodes_rm_dimension(r, m, &out, &detail), &detail);
        memcpy((char *)mxGetData(result) + index * sizeof(out), &out, sizeof(out));
    }
    return result;
}
static mxArray *call_rm_encode(const mxArray **args) {
    const mwSize count = mxGetNumberOfElements(args[0]);
    mxArray *result = mxCreateNumericArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), mxUINT64_CLASS, mxREAL);
    for (mwIndex index = 0; index < count; ++index) {
        uint64_t out;
        RmFinitefieldscodesErrorDetail detail = {0};
        const uint32_t r = (uint32_t)integer(args[0], index, 4294967296.0);
        const uint32_t m = (uint32_t)integer(args[1], index, 4294967296.0);
        const uint64_t message = (uint64_t)integer(args[2], index, 18446744073709551616.0);
        check(rm_finitefieldscodes_rm_encode(r, m, message, &out, &detail), &detail);
        memcpy((char *)mxGetData(result) + index * sizeof(out), &out, sizeof(out));
    }
    return result;
}
static mxArray *call_rm_decode(const mxArray **args) {
    const mwSize count = mxGetNumberOfElements(args[0]);
    const char *fields[] = {"codeword", "message", "errors"};
    mxArray *result = mxCreateStructArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), 3, fields);
    for (mwIndex index = 0; index < count; ++index) {
        RmFinitefieldscodesBinaryDecoded out;
        RmFinitefieldscodesErrorDetail detail = {0};
        const uint32_t r = (uint32_t)integer(args[0], index, 4294967296.0);
        const uint32_t m = (uint32_t)integer(args[1], index, 4294967296.0);
        const uint64_t word = (uint64_t)integer(args[2], index, 18446744073709551616.0);
        check(rm_finitefieldscodes_rm_decode(r, m, word, &out, &detail), &detail);
        mxSetFieldByNumber(result, index, 0, scalar(&out.codeword, mxUINT64_CLASS));
        mxSetFieldByNumber(result, index, 1, scalar(&out.message, mxUINT64_CLASS));
        mxSetFieldByNumber(result, index, 2, scalar(&out.errors, mxUINT32_CLASS));
    }
    return result;
}
static mxArray *call_rm1_decode_ml(const mxArray **args) {
    const mwSize count = mxGetNumberOfElements(args[0]);
    const char *fields[] = {"codeword", "message", "errors"};
    mxArray *result = mxCreateStructArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), 3, fields);
    for (mwIndex index = 0; index < count; ++index) {
        RmFinitefieldscodesBinaryDecoded out;
        RmFinitefieldscodesErrorDetail detail = {0};
        const uint32_t m = (uint32_t)integer(args[0], index, 4294967296.0);
        const uint64_t word = (uint64_t)integer(args[1], index, 18446744073709551616.0);
        check(rm_finitefieldscodes_rm1_decode_ml(m, word, &out, &detail), &detail);
        mxSetFieldByNumber(result, index, 0, scalar(&out.codeword, mxUINT64_CLASS));
        mxSetFieldByNumber(result, index, 1, scalar(&out.message, mxUINT64_CLASS));
        mxSetFieldByNumber(result, index, 2, scalar(&out.errors, mxUINT32_CLASS));
    }
    return result;
}
static mxArray *call_singleton_bound(const mxArray **args) {
    const mwSize count = mxGetNumberOfElements(args[0]);
    const char *fields[] = {"lo", "hi"};
    mxArray *result = mxCreateStructArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), 2, fields);
    for (mwIndex index = 0; index < count; ++index) {
        RmFinitefieldscodesU128 out;
        RmFinitefieldscodesErrorDetail detail = {0};
        const uint32_t q = (uint32_t)integer(args[0], index, 4294967296.0);
        const uint32_t n = (uint32_t)integer(args[1], index, 4294967296.0);
        const uint32_t d = (uint32_t)integer(args[2], index, 4294967296.0);
        check(rm_finitefieldscodes_singleton_bound(q, n, d, &out, &detail), &detail);
        mxSetFieldByNumber(result, index, 0, scalar(&out.lo, mxUINT64_CLASS));
        mxSetFieldByNumber(result, index, 1, scalar(&out.hi, mxUINT64_CLASS));
    }
    return result;
}
static mxArray *call_hamming_bound(const mxArray **args) {
    const mwSize count = mxGetNumberOfElements(args[0]);
    const char *fields[] = {"lo", "hi"};
    mxArray *result = mxCreateStructArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), 2, fields);
    for (mwIndex index = 0; index < count; ++index) {
        RmFinitefieldscodesU128 out;
        RmFinitefieldscodesErrorDetail detail = {0};
        const uint32_t q = (uint32_t)integer(args[0], index, 4294967296.0);
        const uint32_t n = (uint32_t)integer(args[1], index, 4294967296.0);
        const uint32_t d = (uint32_t)integer(args[2], index, 4294967296.0);
        check(rm_finitefieldscodes_hamming_bound(q, n, d, &out, &detail), &detail);
        mxSetFieldByNumber(result, index, 0, scalar(&out.lo, mxUINT64_CLASS));
        mxSetFieldByNumber(result, index, 1, scalar(&out.hi, mxUINT64_CLASS));
    }
    return result;
}
static mxArray *call_gilbert_varshamov_bound(const mxArray **args) {
    const mwSize count = mxGetNumberOfElements(args[0]);
    const char *fields[] = {"lo", "hi"};
    mxArray *result = mxCreateStructArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), 2, fields);
    for (mwIndex index = 0; index < count; ++index) {
        RmFinitefieldscodesU128 out;
        RmFinitefieldscodesErrorDetail detail = {0};
        const uint32_t q = (uint32_t)integer(args[0], index, 4294967296.0);
        const uint32_t n = (uint32_t)integer(args[1], index, 4294967296.0);
        const uint32_t d = (uint32_t)integer(args[2], index, 4294967296.0);
        check(rm_finitefieldscodes_gilbert_varshamov_bound(q, n, d, &out, &detail), &detail);
        mxSetFieldByNumber(result, index, 0, scalar(&out.lo, mxUINT64_CLASS));
        mxSetFieldByNumber(result, index, 1, scalar(&out.hi, mxUINT64_CLASS));
    }
    return result;
}
static const Entry entries[] = {
    {"is_prime", 1, call_is_prime},
    {"krawtchouk", 4, call_krawtchouk},
    {"bch_generator", 3, call_bch_generator},
    {"bch_dimension", 3, call_bch_dimension},
    {"bch_encode", 4, call_bch_encode},
    {"bch_syndromes", 5, call_bch_syndromes},
    {"qr_generators", 1, call_qr_generators},
    {"cyclic_encode", 3, call_cyclic_encode},
    {"bch_decode", 4, call_bch_decode},
    {"sphere_volume", 3, call_sphere_volume},
    {"plotkin_bound", 2, call_plotkin_bound},
    {"griesmer_length", 3, call_griesmer_length},
    {"hamming_encode", 2, call_hamming_encode},
    {"hamming_syndrome", 2, call_hamming_syndrome},
    {"hamming_decode", 2, call_hamming_decode},
    {"extended_hamming_encode", 2, call_extended_hamming_encode},
    {"extended_hamming_decode", 2, call_extended_hamming_decode},
    {"count_irreducible", 2, call_count_irreducible},
    {"count_primitive", 2, call_count_primitive},
    {"rm_dimension", 2, call_rm_dimension},
    {"rm_encode", 3, call_rm_encode},
    {"rm_decode", 3, call_rm_decode},
    {"rm1_decode_ml", 2, call_rm1_decode_ml},
    {"singleton_bound", 3, call_singleton_bound},
    {"hamming_bound", 3, call_hamming_bound},
    {"gilbert_varshamov_bound", 3, call_gilbert_varshamov_bound},
};
