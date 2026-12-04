static mxArray *call_is_prime(const mxArray **args) {
    const mwSize count = element_count(args[0]);
    mxArray *result = mxCreateNumericArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), mxUINT32_CLASS, mxREAL);
    for (mwIndex index = 0; index < count; ++index) {
        uint32_t out;
        RmFinitefieldscodesErrorDetail detail = {0};
        const uint32_t n = (uint32_t)integer(args[0], index, 4294967296.0);
        check(rm_finitefieldscodes_is_prime(n, &out, &detail), &detail);
        memcpy((char *)mxGetData(result) + (size_t)index * sizeof(out), &out, sizeof(out));
    }
    return result;
}
static mxArray *call_rs_generator(const mxArray **args) {
    RmFinitefieldscodesErrorDetail detail = {0};
    check_scalar(args[0]);
    const uint32_t field = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    check_scalar(args[1]);
    const size_t n = (size_t)input_integer(args[1], 0, ((double)SIZE_MAX + 1.0), 0);
    check_scalar(args[2]);
    const size_t k = (size_t)input_integer(args[2], 0, ((double)SIZE_MAX + 1.0), 0);
    check_scalar(args[3]);
    const uint32_t alpha = (uint32_t)input_integer(args[3], 0, 4294967296.0, 0);
    uint32_t out[130] = {0};
    size_t out_len = {0};
    check(rm_finitefieldscodes_rs_generator(field, n, k, alpha, out, 130, &out_len, &detail), &detail);
    return column(out, out_len, mxUINT32_CLASS, sizeof(*out));
}
static mxArray *call_rs_encode(const mxArray **args) {
    RmFinitefieldscodesErrorDetail detail = {0};
    check_scalar(args[0]);
    const uint32_t field = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    check_scalar(args[1]);
    const size_t n = (size_t)input_integer(args[1], 0, ((double)SIZE_MAX + 1.0), 0);
    check_scalar(args[2]);
    const size_t k = (size_t)input_integer(args[2], 0, ((double)SIZE_MAX + 1.0), 0);
    check_scalar(args[3]);
    const uint32_t alpha = (uint32_t)input_integer(args[3], 0, 4294967296.0, 0);
    const size_t message_len = (size_t)element_count(args[4]);
    uint32_t *message = mxCalloc(message_len + 1, sizeof(*message));
    for (mwIndex i = 0; i < message_len; ++i) {
        message[i] = (uint32_t)input_integer(args[4], i, 4294967296.0, 0);
    }
    uint32_t out[130] = {0};
    check(rm_finitefieldscodes_rs_encode(field, n, k, alpha, message, message_len, out, 130, &detail), &detail);
    mxFree(message);
    return column(out, n, mxUINT32_CLASS, sizeof(*out));
}
static mxArray *call_rs_syndromes(const mxArray **args) {
    RmFinitefieldscodesErrorDetail detail = {0};
    check_scalar(args[0]);
    const uint32_t field = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    check_scalar(args[1]);
    const size_t n = (size_t)input_integer(args[1], 0, ((double)SIZE_MAX + 1.0), 0);
    check_scalar(args[2]);
    const size_t k = (size_t)input_integer(args[2], 0, ((double)SIZE_MAX + 1.0), 0);
    check_scalar(args[3]);
    const uint32_t alpha = (uint32_t)input_integer(args[3], 0, 4294967296.0, 0);
    const size_t word_len = (size_t)element_count(args[4]);
    uint32_t *word = mxCalloc(word_len + 1, sizeof(*word));
    for (mwIndex i = 0; i < word_len; ++i) {
        word[i] = (uint32_t)input_integer(args[4], i, 4294967296.0, 0);
    }
    uint32_t out[130] = {0};
    check(rm_finitefieldscodes_rs_syndromes(field, n, k, alpha, word, word_len, out, 130, &detail), &detail);
    mxFree(word);
    return column(out, n - k, mxUINT32_CLASS, sizeof(*out));
}
static mxArray *call_rs_decode(const mxArray **args) {
    RmFinitefieldscodesErrorDetail detail = {0};
    check_scalar(args[0]);
    const uint32_t field = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    check_scalar(args[1]);
    const size_t n = (size_t)input_integer(args[1], 0, ((double)SIZE_MAX + 1.0), 0);
    check_scalar(args[2]);
    const size_t k = (size_t)input_integer(args[2], 0, ((double)SIZE_MAX + 1.0), 0);
    check_scalar(args[3]);
    const uint32_t alpha = (uint32_t)input_integer(args[3], 0, 4294967296.0, 0);
    const size_t word_len = (size_t)element_count(args[4]);
    uint32_t *word = mxCalloc(word_len + 1, sizeof(*word));
    for (mwIndex i = 0; i < word_len; ++i) {
        word[i] = (uint32_t)input_integer(args[4], i, 4294967296.0, 0);
    }
    uint32_t out[130] = {0};
    size_t out_errors = {0};
    check(rm_finitefieldscodes_rs_decode(field, n, k, alpha, word, word_len, out, 130, &out_errors, &detail), &detail);
    mxFree(word);
    const char *fields[] = {"out", "errors"};
    mxArray *result = mxCreateStructMatrix(1, 1, 2, fields);
    mxSetFieldByNumber(result, 0, 0, column(out, n, mxUINT32_CLASS, sizeof(*out)));
    mxSetFieldByNumber(result, 0, 1, scalar(&out_errors, mxUINT64_CLASS));
    return result;
}
static mxArray *call_rs_decode_erasures(const mxArray **args) {
    RmFinitefieldscodesErrorDetail detail = {0};
    check_scalar(args[0]);
    const uint32_t field = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    check_scalar(args[1]);
    const size_t n = (size_t)input_integer(args[1], 0, ((double)SIZE_MAX + 1.0), 0);
    check_scalar(args[2]);
    const size_t k = (size_t)input_integer(args[2], 0, ((double)SIZE_MAX + 1.0), 0);
    check_scalar(args[3]);
    const uint32_t alpha = (uint32_t)input_integer(args[3], 0, 4294967296.0, 0);
    const size_t word_len = (size_t)element_count(args[4]);
    uint32_t *word = mxCalloc(word_len + 1, sizeof(*word));
    for (mwIndex i = 0; i < word_len; ++i) {
        word[i] = (uint32_t)input_integer(args[4], i, 4294967296.0, 0);
    }
    const size_t erasures_len = (size_t)element_count(args[5]);
    size_t *erasures = mxCalloc(erasures_len + 1, sizeof(*erasures));
    for (mwIndex i = 0; i < erasures_len; ++i) {
        erasures[i] = (size_t)input_integer(args[5], i, ((double)SIZE_MAX + 1.0), 0);
    }
    uint32_t out[130] = {0};
    size_t out_errors = {0};
    check(rm_finitefieldscodes_rs_decode_erasures(field, n, k, alpha, word, word_len, erasures, erasures_len, out, 130, &out_errors, &detail), &detail);
    mxFree(word);
    mxFree(erasures);
    const char *fields[] = {"out", "errors"};
    mxArray *result = mxCreateStructMatrix(1, 1, 2, fields);
    mxSetFieldByNumber(result, 0, 0, column(out, n, mxUINT32_CLASS, sizeof(*out)));
    mxSetFieldByNumber(result, 0, 1, scalar(&out_errors, mxUINT64_CLASS));
    return result;
}
static mxArray *call_squarefree_factorization(const mxArray **args) {
    RmFinitefieldscodesErrorDetail detail = {0};
    check_scalar(args[0]);
    const uint32_t field = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    const size_t f_len = (size_t)element_count(args[1]);
    uint32_t *f = mxCalloc(f_len + 1, sizeof(*f));
    for (mwIndex i = 0; i < f_len; ++i) {
        f[i] = (uint32_t)input_integer(args[1], i, 4294967296.0, 0);
    }
    RmFinitefieldscodesFactor out[130] = {0};
    size_t out_len = {0};
    check(rm_finitefieldscodes_squarefree_factorization(field, f, f_len, out, 130, &out_len, &detail), &detail);
    mxFree(f);
    return factors(out, out_len);
}
static mxArray *call_distinct_degree_factorization(const mxArray **args) {
    RmFinitefieldscodesErrorDetail detail = {0};
    check_scalar(args[0]);
    const uint32_t field = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    const size_t f_len = (size_t)element_count(args[1]);
    uint32_t *f = mxCalloc(f_len + 1, sizeof(*f));
    for (mwIndex i = 0; i < f_len; ++i) {
        f[i] = (uint32_t)input_integer(args[1], i, 4294967296.0, 0);
    }
    RmFinitefieldscodesFactor out[130] = {0};
    size_t out_len = {0};
    check(rm_finitefieldscodes_distinct_degree_factorization(field, f, f_len, out, 130, &out_len, &detail), &detail);
    mxFree(f);
    return factors(out, out_len);
}
static mxArray *call_equal_degree_factorization(const mxArray **args) {
    RmFinitefieldscodesErrorDetail detail = {0};
    check_scalar(args[0]);
    const uint32_t field = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    const size_t f_len = (size_t)element_count(args[1]);
    uint32_t *f = mxCalloc(f_len + 1, sizeof(*f));
    for (mwIndex i = 0; i < f_len; ++i) {
        f[i] = (uint32_t)input_integer(args[1], i, 4294967296.0, 0);
    }
    check_scalar(args[2]);
    const size_t d = (size_t)input_integer(args[2], 0, ((double)SIZE_MAX + 1.0), 0);
    RmFinitefieldscodesFactor out[130] = {0};
    size_t out_len = {0};
    check(rm_finitefieldscodes_equal_degree_factorization(field, f, f_len, d, out, 130, &out_len, &detail), &detail);
    mxFree(f);
    return factors(out, out_len);
}
static mxArray *call_factor(const mxArray **args) {
    RmFinitefieldscodesErrorDetail detail = {0};
    check_scalar(args[0]);
    const uint32_t field = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    const size_t f_len = (size_t)element_count(args[1]);
    uint32_t *f = mxCalloc(f_len + 1, sizeof(*f));
    for (mwIndex i = 0; i < f_len; ++i) {
        f[i] = (uint32_t)input_integer(args[1], i, 4294967296.0, 0);
    }
    RmFinitefieldscodesFactor out[130] = {0};
    size_t out_len = {0};
    check(rm_finitefieldscodes_factor(field, f, f_len, out, 130, &out_len, &detail), &detail);
    mxFree(f);
    return factors(out, out_len);
}
static mxArray *call_weight_distribution(const mxArray **args) {
    RmFinitefieldscodesErrorDetail detail = {0};
    check_scalar(args[0]);
    const uint32_t field = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    check_scalar(args[1]);
    const size_t n = (size_t)input_integer(args[1], 0, ((double)SIZE_MAX + 1.0), 0);
    check_scalar(args[2]);
    const size_t k = (size_t)input_integer(args[2], 0, ((double)SIZE_MAX + 1.0), 0);
    const size_t generator_len = (size_t)element_count(args[3]);
    uint32_t *generator = mxCalloc(generator_len + 1, sizeof(*generator));
    for (mwIndex i = 0; i < generator_len; ++i) {
        generator[i] = (uint32_t)input_integer(args[3], i, 4294967296.0, 0);
    }
    uint64_t out[130] = {0};
    check(rm_finitefieldscodes_weight_distribution(field, n, k, generator, generator_len, out, 130, &detail), &detail);
    mxFree(generator);
    return column(out, n + 1, mxUINT64_CLASS, sizeof(*out));
}
static mxArray *call_krawtchouk(const mxArray **args) {
    const mwSize count = element_count(args[0]);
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
static mxArray *call_macwilliams(const mxArray **args) {
    RmFinitefieldscodesErrorDetail detail = {0};
    check_scalar(args[0]);
    const uint32_t q = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    check_scalar(args[1]);
    const size_t n = (size_t)input_integer(args[1], 0, ((double)SIZE_MAX + 1.0), 0);
    check_scalar(args[2]);
    const uint32_t k = (uint32_t)input_integer(args[2], 0, 4294967296.0, 0);
    const size_t a_len = (size_t)element_count(args[3]);
    uint64_t *a = mxCalloc(a_len + 1, sizeof(*a));
    for (mwIndex i = 0; i < a_len; ++i) {
        a[i] = input_word(args[3], i);
    }
    uint64_t out[130] = {0};
    check(rm_finitefieldscodes_macwilliams(q, n, k, a, a_len, out, 130, &detail), &detail);
    mxFree(a);
    return column(out, n + 1, mxUINT64_CLASS, sizeof(*out));
}
static mxArray *call_poly_degree(const mxArray **args) {
    RmFinitefieldscodesErrorDetail detail = {0};
    const size_t a_len = (size_t)element_count(args[0]);
    uint32_t *a = mxCalloc(a_len + 1, sizeof(*a));
    for (mwIndex i = 0; i < a_len; ++i) {
        a[i] = (uint32_t)input_integer(args[0], i, 4294967296.0, 0);
    }
    size_t out = {0};
    int32_t found = {0};
    check(rm_finitefieldscodes_poly_degree(a, a_len, &out, &found, &detail), &detail);
    mxFree(a);
    const char *fields[] = {"out", "found"};
    mxArray *result = mxCreateStructMatrix(1, 1, 2, fields);
    mxSetFieldByNumber(result, 0, 0, scalar(&out, mxUINT64_CLASS));
    mxSetFieldByNumber(result, 0, 1, scalar(&found, mxINT32_CLASS));
    return result;
}
static mxArray *call_poly_scale(const mxArray **args) {
    RmFinitefieldscodesErrorDetail detail = {0};
    check_scalar(args[0]);
    const uint32_t field = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    const size_t a_len = (size_t)element_count(args[1]);
    uint32_t *a = mxCalloc(a_len + 1, sizeof(*a));
    for (mwIndex i = 0; i < a_len; ++i) {
        a[i] = (uint32_t)input_integer(args[1], i, 4294967296.0, 0);
    }
    check_scalar(args[2]);
    const uint32_t c = (uint32_t)input_integer(args[2], 0, 4294967296.0, 0);
    uint32_t out[130] = {0};
    size_t out_len = {0};
    check(rm_finitefieldscodes_poly_scale(field, a, a_len, c, out, 130, &out_len, &detail), &detail);
    mxFree(a);
    return column(out, out_len, mxUINT32_CLASS, sizeof(*out));
}
static mxArray *call_poly_div_rem(const mxArray **args) {
    RmFinitefieldscodesErrorDetail detail = {0};
    check_scalar(args[0]);
    const uint32_t field = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    const size_t a_len = (size_t)element_count(args[1]);
    uint32_t *a = mxCalloc(a_len + 1, sizeof(*a));
    for (mwIndex i = 0; i < a_len; ++i) {
        a[i] = (uint32_t)input_integer(args[1], i, 4294967296.0, 0);
    }
    const size_t b_len = (size_t)element_count(args[2]);
    uint32_t *b = mxCalloc(b_len + 1, sizeof(*b));
    for (mwIndex i = 0; i < b_len; ++i) {
        b[i] = (uint32_t)input_integer(args[2], i, 4294967296.0, 0);
    }
    uint32_t q[130] = {0};
    size_t q_len = {0};
    uint32_t r[130] = {0};
    size_t r_len = {0};
    check(rm_finitefieldscodes_poly_div_rem(field, a, a_len, b, b_len, q, 130, &q_len, r, 130, &r_len, &detail), &detail);
    mxFree(a);
    mxFree(b);
    const char *fields[] = {"q", "r"};
    mxArray *result = mxCreateStructMatrix(1, 1, 2, fields);
    mxSetFieldByNumber(result, 0, 0, column(q, q_len, mxUINT32_CLASS, sizeof(*q)));
    mxSetFieldByNumber(result, 0, 1, column(r, r_len, mxUINT32_CLASS, sizeof(*r)));
    return result;
}
static mxArray *call_poly_eval(const mxArray **args) {
    RmFinitefieldscodesErrorDetail detail = {0};
    check_scalar(args[0]);
    const uint32_t field = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    const size_t a_len = (size_t)element_count(args[1]);
    uint32_t *a = mxCalloc(a_len + 1, sizeof(*a));
    for (mwIndex i = 0; i < a_len; ++i) {
        a[i] = (uint32_t)input_integer(args[1], i, 4294967296.0, 0);
    }
    check_scalar(args[2]);
    const uint32_t x = (uint32_t)input_integer(args[2], 0, 4294967296.0, 0);
    uint32_t out = {0};
    check(rm_finitefieldscodes_poly_eval(field, a, a_len, x, &out, &detail), &detail);
    mxFree(a);
    return scalar(&out, mxUINT32_CLASS);
}
static mxArray *call_poly_mul_mod(const mxArray **args) {
    RmFinitefieldscodesErrorDetail detail = {0};
    check_scalar(args[0]);
    const uint32_t field = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    const size_t a_len = (size_t)element_count(args[1]);
    uint32_t *a = mxCalloc(a_len + 1, sizeof(*a));
    for (mwIndex i = 0; i < a_len; ++i) {
        a[i] = (uint32_t)input_integer(args[1], i, 4294967296.0, 0);
    }
    const size_t b_len = (size_t)element_count(args[2]);
    uint32_t *b = mxCalloc(b_len + 1, sizeof(*b));
    for (mwIndex i = 0; i < b_len; ++i) {
        b[i] = (uint32_t)input_integer(args[2], i, 4294967296.0, 0);
    }
    const size_t m_len = (size_t)element_count(args[3]);
    uint32_t *m = mxCalloc(m_len + 1, sizeof(*m));
    for (mwIndex i = 0; i < m_len; ++i) {
        m[i] = (uint32_t)input_integer(args[3], i, 4294967296.0, 0);
    }
    uint32_t out[130] = {0};
    size_t out_len = {0};
    check(rm_finitefieldscodes_poly_mul_mod(field, a, a_len, b, b_len, m, m_len, out, 130, &out_len, &detail), &detail);
    mxFree(a);
    mxFree(b);
    mxFree(m);
    return column(out, out_len, mxUINT32_CLASS, sizeof(*out));
}
static mxArray *call_poly_pow_mod(const mxArray **args) {
    RmFinitefieldscodesErrorDetail detail = {0};
    check_scalar(args[0]);
    const uint32_t field = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    const size_t a_len = (size_t)element_count(args[1]);
    uint32_t *a = mxCalloc(a_len + 1, sizeof(*a));
    for (mwIndex i = 0; i < a_len; ++i) {
        a[i] = (uint32_t)input_integer(args[1], i, 4294967296.0, 0);
    }
    check_scalar(args[2]);
    const uint64_t e = input_word(args[2], 0);
    const size_t m_len = (size_t)element_count(args[3]);
    uint32_t *m = mxCalloc(m_len + 1, sizeof(*m));
    for (mwIndex i = 0; i < m_len; ++i) {
        m[i] = (uint32_t)input_integer(args[3], i, 4294967296.0, 0);
    }
    uint32_t out[130] = {0};
    size_t out_len = {0};
    check(rm_finitefieldscodes_poly_pow_mod(field, a, a_len, e, m, m_len, out, 130, &out_len, &detail), &detail);
    mxFree(a);
    mxFree(m);
    return column(out, out_len, mxUINT32_CLASS, sizeof(*out));
}
static mxArray *call_bch_generator(const mxArray **args) {
    const mwSize count = element_count(args[0]);
    mxArray *result = mxCreateNumericArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), mxUINT64_CLASS, mxREAL);
    for (mwIndex index = 0; index < count; ++index) {
        uint64_t out;
        RmFinitefieldscodesErrorDetail detail = {0};
        const uint32_t m = (uint32_t)integer(args[0], index, 4294967296.0);
        const uint32_t prim = (uint32_t)integer(args[1], index, 4294967296.0);
        const uint32_t t = (uint32_t)integer(args[2], index, 4294967296.0);
        check(rm_finitefieldscodes_bch_generator(m, prim, t, &out, &detail), &detail);
        memcpy((char *)mxGetData(result) + (size_t)index * sizeof(out), &out, sizeof(out));
    }
    return result;
}
static mxArray *call_bch_dimension(const mxArray **args) {
    const mwSize count = element_count(args[0]);
    mxArray *result = mxCreateNumericArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), mxUINT32_CLASS, mxREAL);
    for (mwIndex index = 0; index < count; ++index) {
        uint32_t out;
        RmFinitefieldscodesErrorDetail detail = {0};
        const uint32_t m = (uint32_t)integer(args[0], index, 4294967296.0);
        const uint32_t prim = (uint32_t)integer(args[1], index, 4294967296.0);
        const uint32_t t = (uint32_t)integer(args[2], index, 4294967296.0);
        check(rm_finitefieldscodes_bch_dimension(m, prim, t, &out, &detail), &detail);
        memcpy((char *)mxGetData(result) + (size_t)index * sizeof(out), &out, sizeof(out));
    }
    return result;
}
static mxArray *call_bch_encode(const mxArray **args) {
    const mwSize count = element_count(args[0]);
    mxArray *result = mxCreateNumericArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), mxUINT64_CLASS, mxREAL);
    for (mwIndex index = 0; index < count; ++index) {
        uint64_t out;
        RmFinitefieldscodesErrorDetail detail = {0};
        const uint32_t m = (uint32_t)integer(args[0], index, 4294967296.0);
        const uint32_t prim = (uint32_t)integer(args[1], index, 4294967296.0);
        const uint32_t t = (uint32_t)integer(args[2], index, 4294967296.0);
        const uint64_t message = (uint64_t)integer(args[3], index, 18446744073709551616.0);
        check(rm_finitefieldscodes_bch_encode(m, prim, t, message, &out, &detail), &detail);
        memcpy((char *)mxGetData(result) + (size_t)index * sizeof(out), &out, sizeof(out));
    }
    return result;
}
static mxArray *call_bch_syndromes(const mxArray **args) {
    RmFinitefieldscodesErrorDetail detail = {0};
    check_scalar(args[0]);
    const uint32_t m = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    check_scalar(args[1]);
    const uint32_t prim = (uint32_t)input_integer(args[1], 0, 4294967296.0, 0);
    check_scalar(args[2]);
    const uint32_t t = (uint32_t)input_integer(args[2], 0, 4294967296.0, 0);
    check_scalar(args[3]);
    const uint64_t word = input_word(args[3], 0);
    uint32_t out[130] = {0};
    check(rm_finitefieldscodes_bch_syndromes(m, prim, t, word, out, 130, &detail), &detail);
    return column(out, (size_t)t * 2, mxUINT32_CLASS, sizeof(*out));
}
static mxArray *call_qr_generators(const mxArray **args) {
    const mwSize count = element_count(args[0]);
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
    const mwSize count = element_count(args[0]);
    mxArray *result = mxCreateNumericArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), mxUINT64_CLASS, mxREAL);
    for (mwIndex index = 0; index < count; ++index) {
        uint64_t out;
        RmFinitefieldscodesErrorDetail detail = {0};
        const uint32_t n = (uint32_t)integer(args[0], index, 4294967296.0);
        const uint64_t g = (uint64_t)integer(args[1], index, 18446744073709551616.0);
        const uint64_t message = (uint64_t)integer(args[2], index, 18446744073709551616.0);
        check(rm_finitefieldscodes_cyclic_encode(n, g, message, &out, &detail), &detail);
        memcpy((char *)mxGetData(result) + (size_t)index * sizeof(out), &out, sizeof(out));
    }
    return result;
}
static mxArray *call_bch_decode(const mxArray **args) {
    const mwSize count = element_count(args[0]);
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
    const mwSize count = element_count(args[0]);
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
    const mwSize count = element_count(args[0]);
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
    const mwSize count = element_count(args[0]);
    mxArray *result = mxCreateNumericArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), mxUINT64_CLASS, mxREAL);
    for (mwIndex index = 0; index < count; ++index) {
        uint64_t out;
        RmFinitefieldscodesErrorDetail detail = {0};
        const uint32_t q = (uint32_t)integer(args[0], index, 4294967296.0);
        const uint32_t k = (uint32_t)integer(args[1], index, 4294967296.0);
        const uint64_t d = (uint64_t)integer(args[2], index, 18446744073709551616.0);
        check(rm_finitefieldscodes_griesmer_length(q, k, d, &out, &detail), &detail);
        memcpy((char *)mxGetData(result) + (size_t)index * sizeof(out), &out, sizeof(out));
    }
    return result;
}
static mxArray *call_hamming_encode(const mxArray **args) {
    const mwSize count = element_count(args[0]);
    mxArray *result = mxCreateNumericArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), mxUINT64_CLASS, mxREAL);
    for (mwIndex index = 0; index < count; ++index) {
        uint64_t out;
        RmFinitefieldscodesErrorDetail detail = {0};
        const uint32_t r = (uint32_t)integer(args[0], index, 4294967296.0);
        const uint64_t message = (uint64_t)integer(args[1], index, 18446744073709551616.0);
        check(rm_finitefieldscodes_hamming_encode(r, message, &out, &detail), &detail);
        memcpy((char *)mxGetData(result) + (size_t)index * sizeof(out), &out, sizeof(out));
    }
    return result;
}
static mxArray *call_hamming_syndrome(const mxArray **args) {
    const mwSize count = element_count(args[0]);
    mxArray *result = mxCreateNumericArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), mxUINT32_CLASS, mxREAL);
    for (mwIndex index = 0; index < count; ++index) {
        uint32_t out;
        RmFinitefieldscodesErrorDetail detail = {0};
        const uint32_t r = (uint32_t)integer(args[0], index, 4294967296.0);
        const uint64_t word = (uint64_t)integer(args[1], index, 18446744073709551616.0);
        check(rm_finitefieldscodes_hamming_syndrome(r, word, &out, &detail), &detail);
        memcpy((char *)mxGetData(result) + (size_t)index * sizeof(out), &out, sizeof(out));
    }
    return result;
}
static mxArray *call_hamming_decode(const mxArray **args) {
    const mwSize count = element_count(args[0]);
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
    const mwSize count = element_count(args[0]);
    mxArray *result = mxCreateNumericArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), mxUINT64_CLASS, mxREAL);
    for (mwIndex index = 0; index < count; ++index) {
        uint64_t out;
        RmFinitefieldscodesErrorDetail detail = {0};
        const uint32_t r = (uint32_t)integer(args[0], index, 4294967296.0);
        const uint64_t message = (uint64_t)integer(args[1], index, 18446744073709551616.0);
        check(rm_finitefieldscodes_extended_hamming_encode(r, message, &out, &detail), &detail);
        memcpy((char *)mxGetData(result) + (size_t)index * sizeof(out), &out, sizeof(out));
    }
    return result;
}
static mxArray *call_extended_hamming_decode(const mxArray **args) {
    const mwSize count = element_count(args[0]);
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
static mxArray *call_is_irreducible(const mxArray **args) {
    RmFinitefieldscodesErrorDetail detail = {0};
    check_scalar(args[0]);
    const uint32_t field = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    const size_t f_len = (size_t)element_count(args[1]);
    uint32_t *f = mxCalloc(f_len + 1, sizeof(*f));
    for (mwIndex i = 0; i < f_len; ++i) {
        f[i] = (uint32_t)input_integer(args[1], i, 4294967296.0, 0);
    }
    int32_t out = {0};
    check(rm_finitefieldscodes_is_irreducible(field, f, f_len, &out, &detail), &detail);
    mxFree(f);
    return scalar(&out, mxINT32_CLASS);
}
static mxArray *call_order_of_x(const mxArray **args) {
    RmFinitefieldscodesErrorDetail detail = {0};
    check_scalar(args[0]);
    const uint32_t field = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    const size_t f_len = (size_t)element_count(args[1]);
    uint32_t *f = mxCalloc(f_len + 1, sizeof(*f));
    for (mwIndex i = 0; i < f_len; ++i) {
        f[i] = (uint32_t)input_integer(args[1], i, 4294967296.0, 0);
    }
    uint64_t out = {0};
    check(rm_finitefieldscodes_order_of_x(field, f, f_len, &out, &detail), &detail);
    mxFree(f);
    return scalar(&out, mxUINT64_CLASS);
}
static mxArray *call_is_primitive(const mxArray **args) {
    RmFinitefieldscodesErrorDetail detail = {0};
    check_scalar(args[0]);
    const uint32_t field = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    const size_t f_len = (size_t)element_count(args[1]);
    uint32_t *f = mxCalloc(f_len + 1, sizeof(*f));
    for (mwIndex i = 0; i < f_len; ++i) {
        f[i] = (uint32_t)input_integer(args[1], i, 4294967296.0, 0);
    }
    int32_t out = {0};
    check(rm_finitefieldscodes_is_primitive(field, f, f_len, &out, &detail), &detail);
    mxFree(f);
    return scalar(&out, mxINT32_CLASS);
}
static mxArray *call_first_irreducible(const mxArray **args) {
    RmFinitefieldscodesErrorDetail detail = {0};
    check_scalar(args[0]);
    const uint32_t field = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    check_scalar(args[1]);
    const size_t m = (size_t)input_integer(args[1], 0, ((double)SIZE_MAX + 1.0), 0);
    uint32_t out[130] = {0};
    size_t out_len = {0};
    check(rm_finitefieldscodes_first_irreducible(field, m, out, 130, &out_len, &detail), &detail);
    return column(out, out_len, mxUINT32_CLASS, sizeof(*out));
}
static mxArray *call_first_primitive(const mxArray **args) {
    RmFinitefieldscodesErrorDetail detail = {0};
    check_scalar(args[0]);
    const uint32_t field = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    check_scalar(args[1]);
    const size_t m = (size_t)input_integer(args[1], 0, ((double)SIZE_MAX + 1.0), 0);
    uint32_t out[130] = {0};
    size_t out_len = {0};
    check(rm_finitefieldscodes_first_primitive(field, m, out, 130, &out_len, &detail), &detail);
    return column(out, out_len, mxUINT32_CLASS, sizeof(*out));
}
static mxArray *call_count_irreducible(const mxArray **args) {
    const mwSize count = element_count(args[0]);
    const char *fields[] = {"lo", "hi"};
    mxArray *result = mxCreateStructArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), 2, fields);
    for (mwIndex index = 0; index < count; ++index) {
        RmFinitefieldscodesU128 out;
        RmFinitefieldscodesErrorDetail detail = {0};
        const uint32_t field = (uint32_t)integer(args[0], index, 4294967296.0);
        const size_t m = (size_t)integer(args[1], index, ((double)SIZE_MAX + 1.0));
        check(rm_finitefieldscodes_count_irreducible(field, m, &out, &detail), &detail);
        mxSetFieldByNumber(result, index, 0, scalar(&out.lo, mxUINT64_CLASS));
        mxSetFieldByNumber(result, index, 1, scalar(&out.hi, mxUINT64_CLASS));
    }
    return result;
}
static mxArray *call_count_primitive(const mxArray **args) {
    const mwSize count = element_count(args[0]);
    mxArray *result = mxCreateNumericArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), mxUINT64_CLASS, mxREAL);
    for (mwIndex index = 0; index < count; ++index) {
        uint64_t out;
        RmFinitefieldscodesErrorDetail detail = {0};
        const uint32_t field = (uint32_t)integer(args[0], index, 4294967296.0);
        const size_t m = (size_t)integer(args[1], index, ((double)SIZE_MAX + 1.0));
        check(rm_finitefieldscodes_count_primitive(field, m, &out, &detail), &detail);
        memcpy((char *)mxGetData(result) + (size_t)index * sizeof(out), &out, sizeof(out));
    }
    return result;
}
static mxArray *call_rm_dimension(const mxArray **args) {
    const mwSize count = element_count(args[0]);
    mxArray *result = mxCreateNumericArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), mxUINT32_CLASS, mxREAL);
    for (mwIndex index = 0; index < count; ++index) {
        uint32_t out;
        RmFinitefieldscodesErrorDetail detail = {0};
        const uint32_t r = (uint32_t)integer(args[0], index, 4294967296.0);
        const uint32_t m = (uint32_t)integer(args[1], index, 4294967296.0);
        check(rm_finitefieldscodes_rm_dimension(r, m, &out, &detail), &detail);
        memcpy((char *)mxGetData(result) + (size_t)index * sizeof(out), &out, sizeof(out));
    }
    return result;
}
static mxArray *call_rm_generator(const mxArray **args) {
    RmFinitefieldscodesErrorDetail detail = {0};
    check_scalar(args[0]);
    const uint32_t r = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    check_scalar(args[1]);
    const uint32_t m = (uint32_t)input_integer(args[1], 0, 4294967296.0, 0);
    uint64_t rows[130] = {0};
    size_t rows_len = {0};
    check(rm_finitefieldscodes_rm_generator(r, m, rows, 130, &rows_len, &detail), &detail);
    return column(rows, rows_len, mxUINT64_CLASS, sizeof(*rows));
}
static mxArray *call_rm_encode(const mxArray **args) {
    const mwSize count = element_count(args[0]);
    mxArray *result = mxCreateNumericArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), mxUINT64_CLASS, mxREAL);
    for (mwIndex index = 0; index < count; ++index) {
        uint64_t out;
        RmFinitefieldscodesErrorDetail detail = {0};
        const uint32_t r = (uint32_t)integer(args[0], index, 4294967296.0);
        const uint32_t m = (uint32_t)integer(args[1], index, 4294967296.0);
        const uint64_t message = (uint64_t)integer(args[2], index, 18446744073709551616.0);
        check(rm_finitefieldscodes_rm_encode(r, m, message, &out, &detail), &detail);
        memcpy((char *)mxGetData(result) + (size_t)index * sizeof(out), &out, sizeof(out));
    }
    return result;
}
static mxArray *call_rm_decode(const mxArray **args) {
    const mwSize count = element_count(args[0]);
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
    const mwSize count = element_count(args[0]);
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
static mxArray *call_rm1_decode_soft(const mxArray **args) {
    RmFinitefieldscodesErrorDetail detail = {0};
    check_scalar(args[0]);
    const uint32_t m = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    const size_t soft_len = (size_t)element_count(args[1]);
    int32_t *soft = mxCalloc(soft_len + 1, sizeof(*soft));
    for (mwIndex i = 0; i < soft_len; ++i) {
        soft[i] = (int32_t)input_integer(args[1], i, 2147483648.0, 1);
    }
    RmFinitefieldscodesBinaryDecoded out = {0};
    check(rm_finitefieldscodes_rm1_decode_soft(m, soft, soft_len, &out, &detail), &detail);
    mxFree(soft);
    const char *fields[] = {"codeword", "message", "errors"};
    mxArray *result = mxCreateStructMatrix(1, 1, 3, fields);
    mxSetFieldByNumber(result, 0, 0, scalar(&out.codeword, mxUINT64_CLASS));
    mxSetFieldByNumber(result, 0, 1, scalar(&out.message, mxUINT64_CLASS));
    mxSetFieldByNumber(result, 0, 2, scalar(&out.errors, mxUINT32_CLASS));
    return result;
}
static mxArray *call_poly_add(const mxArray **args) {
    RmFinitefieldscodesErrorDetail detail = {0};
    check_scalar(args[0]);
    const uint32_t field = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    const size_t a_len = (size_t)element_count(args[1]);
    uint32_t *a = mxCalloc(a_len + 1, sizeof(*a));
    for (mwIndex i = 0; i < a_len; ++i) {
        a[i] = (uint32_t)input_integer(args[1], i, 4294967296.0, 0);
    }
    const size_t b_len = (size_t)element_count(args[2]);
    uint32_t *b = mxCalloc(b_len + 1, sizeof(*b));
    for (mwIndex i = 0; i < b_len; ++i) {
        b[i] = (uint32_t)input_integer(args[2], i, 4294967296.0, 0);
    }
    uint32_t out[130] = {0};
    size_t out_len = {0};
    check(rm_finitefieldscodes_poly_add(field, a, a_len, b, b_len, out, 130, &out_len, &detail), &detail);
    mxFree(a);
    mxFree(b);
    return column(out, out_len, mxUINT32_CLASS, sizeof(*out));
}
static mxArray *call_poly_sub(const mxArray **args) {
    RmFinitefieldscodesErrorDetail detail = {0};
    check_scalar(args[0]);
    const uint32_t field = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    const size_t a_len = (size_t)element_count(args[1]);
    uint32_t *a = mxCalloc(a_len + 1, sizeof(*a));
    for (mwIndex i = 0; i < a_len; ++i) {
        a[i] = (uint32_t)input_integer(args[1], i, 4294967296.0, 0);
    }
    const size_t b_len = (size_t)element_count(args[2]);
    uint32_t *b = mxCalloc(b_len + 1, sizeof(*b));
    for (mwIndex i = 0; i < b_len; ++i) {
        b[i] = (uint32_t)input_integer(args[2], i, 4294967296.0, 0);
    }
    uint32_t out[130] = {0};
    size_t out_len = {0};
    check(rm_finitefieldscodes_poly_sub(field, a, a_len, b, b_len, out, 130, &out_len, &detail), &detail);
    mxFree(a);
    mxFree(b);
    return column(out, out_len, mxUINT32_CLASS, sizeof(*out));
}
static mxArray *call_poly_mul(const mxArray **args) {
    RmFinitefieldscodesErrorDetail detail = {0};
    check_scalar(args[0]);
    const uint32_t field = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    const size_t a_len = (size_t)element_count(args[1]);
    uint32_t *a = mxCalloc(a_len + 1, sizeof(*a));
    for (mwIndex i = 0; i < a_len; ++i) {
        a[i] = (uint32_t)input_integer(args[1], i, 4294967296.0, 0);
    }
    const size_t b_len = (size_t)element_count(args[2]);
    uint32_t *b = mxCalloc(b_len + 1, sizeof(*b));
    for (mwIndex i = 0; i < b_len; ++i) {
        b[i] = (uint32_t)input_integer(args[2], i, 4294967296.0, 0);
    }
    uint32_t out[130] = {0};
    size_t out_len = {0};
    check(rm_finitefieldscodes_poly_mul(field, a, a_len, b, b_len, out, 130, &out_len, &detail), &detail);
    mxFree(a);
    mxFree(b);
    return column(out, out_len, mxUINT32_CLASS, sizeof(*out));
}
static mxArray *call_poly_rem(const mxArray **args) {
    RmFinitefieldscodesErrorDetail detail = {0};
    check_scalar(args[0]);
    const uint32_t field = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    const size_t a_len = (size_t)element_count(args[1]);
    uint32_t *a = mxCalloc(a_len + 1, sizeof(*a));
    for (mwIndex i = 0; i < a_len; ++i) {
        a[i] = (uint32_t)input_integer(args[1], i, 4294967296.0, 0);
    }
    const size_t b_len = (size_t)element_count(args[2]);
    uint32_t *b = mxCalloc(b_len + 1, sizeof(*b));
    for (mwIndex i = 0; i < b_len; ++i) {
        b[i] = (uint32_t)input_integer(args[2], i, 4294967296.0, 0);
    }
    uint32_t out[130] = {0};
    size_t out_len = {0};
    check(rm_finitefieldscodes_poly_rem(field, a, a_len, b, b_len, out, 130, &out_len, &detail), &detail);
    mxFree(a);
    mxFree(b);
    return column(out, out_len, mxUINT32_CLASS, sizeof(*out));
}
static mxArray *call_poly_gcd(const mxArray **args) {
    RmFinitefieldscodesErrorDetail detail = {0};
    check_scalar(args[0]);
    const uint32_t field = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    const size_t a_len = (size_t)element_count(args[1]);
    uint32_t *a = mxCalloc(a_len + 1, sizeof(*a));
    for (mwIndex i = 0; i < a_len; ++i) {
        a[i] = (uint32_t)input_integer(args[1], i, 4294967296.0, 0);
    }
    const size_t b_len = (size_t)element_count(args[2]);
    uint32_t *b = mxCalloc(b_len + 1, sizeof(*b));
    for (mwIndex i = 0; i < b_len; ++i) {
        b[i] = (uint32_t)input_integer(args[2], i, 4294967296.0, 0);
    }
    uint32_t out[130] = {0};
    size_t out_len = {0};
    check(rm_finitefieldscodes_poly_gcd(field, a, a_len, b, b_len, out, 130, &out_len, &detail), &detail);
    mxFree(a);
    mxFree(b);
    return column(out, out_len, mxUINT32_CLASS, sizeof(*out));
}
static mxArray *call_poly_monic(const mxArray **args) {
    RmFinitefieldscodesErrorDetail detail = {0};
    check_scalar(args[0]);
    const uint32_t field = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    const size_t a_len = (size_t)element_count(args[1]);
    uint32_t *a = mxCalloc(a_len + 1, sizeof(*a));
    for (mwIndex i = 0; i < a_len; ++i) {
        a[i] = (uint32_t)input_integer(args[1], i, 4294967296.0, 0);
    }
    uint32_t out[130] = {0};
    size_t out_len = {0};
    check(rm_finitefieldscodes_poly_monic(field, a, a_len, out, 130, &out_len, &detail), &detail);
    mxFree(a);
    return column(out, out_len, mxUINT32_CLASS, sizeof(*out));
}
static mxArray *call_poly_derivative(const mxArray **args) {
    RmFinitefieldscodesErrorDetail detail = {0};
    check_scalar(args[0]);
    const uint32_t field = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    const size_t a_len = (size_t)element_count(args[1]);
    uint32_t *a = mxCalloc(a_len + 1, sizeof(*a));
    for (mwIndex i = 0; i < a_len; ++i) {
        a[i] = (uint32_t)input_integer(args[1], i, 4294967296.0, 0);
    }
    uint32_t out[130] = {0};
    size_t out_len = {0};
    check(rm_finitefieldscodes_poly_derivative(field, a, a_len, out, 130, &out_len, &detail), &detail);
    mxFree(a);
    return column(out, out_len, mxUINT32_CLASS, sizeof(*out));
}
static mxArray *call_singleton_bound(const mxArray **args) {
    const mwSize count = element_count(args[0]);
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
    const mwSize count = element_count(args[0]);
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
    const mwSize count = element_count(args[0]);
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
    {"is_prime", 1, 0, call_is_prime},
    {"rs_generator", 4, 1, call_rs_generator},
    {"rs_encode", 5, 1, call_rs_encode},
    {"rs_syndromes", 5, 1, call_rs_syndromes},
    {"rs_decode", 5, 1, call_rs_decode},
    {"rs_decode_erasures", 6, 1, call_rs_decode_erasures},
    {"squarefree_factorization", 2, 1, call_squarefree_factorization},
    {"distinct_degree_factorization", 2, 1, call_distinct_degree_factorization},
    {"equal_degree_factorization", 3, 1, call_equal_degree_factorization},
    {"factor", 2, 1, call_factor},
    {"weight_distribution", 4, 1, call_weight_distribution},
    {"krawtchouk", 4, 0, call_krawtchouk},
    {"macwilliams", 4, 1, call_macwilliams},
    {"poly_degree", 1, 1, call_poly_degree},
    {"poly_scale", 3, 1, call_poly_scale},
    {"poly_div_rem", 3, 1, call_poly_div_rem},
    {"poly_eval", 3, 1, call_poly_eval},
    {"poly_mul_mod", 4, 1, call_poly_mul_mod},
    {"poly_pow_mod", 4, 1, call_poly_pow_mod},
    {"bch_generator", 3, 0, call_bch_generator},
    {"bch_dimension", 3, 0, call_bch_dimension},
    {"bch_encode", 4, 0, call_bch_encode},
    {"bch_syndromes", 4, 1, call_bch_syndromes},
    {"qr_generators", 1, 0, call_qr_generators},
    {"cyclic_encode", 3, 0, call_cyclic_encode},
    {"bch_decode", 4, 0, call_bch_decode},
    {"sphere_volume", 3, 0, call_sphere_volume},
    {"plotkin_bound", 2, 0, call_plotkin_bound},
    {"griesmer_length", 3, 0, call_griesmer_length},
    {"hamming_encode", 2, 0, call_hamming_encode},
    {"hamming_syndrome", 2, 0, call_hamming_syndrome},
    {"hamming_decode", 2, 0, call_hamming_decode},
    {"extended_hamming_encode", 2, 0, call_extended_hamming_encode},
    {"extended_hamming_decode", 2, 0, call_extended_hamming_decode},
    {"is_irreducible", 2, 1, call_is_irreducible},
    {"order_of_x", 2, 1, call_order_of_x},
    {"is_primitive", 2, 1, call_is_primitive},
    {"first_irreducible", 2, 1, call_first_irreducible},
    {"first_primitive", 2, 1, call_first_primitive},
    {"count_irreducible", 2, 0, call_count_irreducible},
    {"count_primitive", 2, 0, call_count_primitive},
    {"rm_dimension", 2, 0, call_rm_dimension},
    {"rm_generator", 2, 1, call_rm_generator},
    {"rm_encode", 3, 0, call_rm_encode},
    {"rm_decode", 3, 0, call_rm_decode},
    {"rm1_decode_ml", 2, 0, call_rm1_decode_ml},
    {"rm1_decode_soft", 2, 1, call_rm1_decode_soft},
    {"poly_add", 3, 1, call_poly_add},
    {"poly_sub", 3, 1, call_poly_sub},
    {"poly_mul", 3, 1, call_poly_mul},
    {"poly_rem", 3, 1, call_poly_rem},
    {"poly_gcd", 3, 1, call_poly_gcd},
    {"poly_monic", 2, 1, call_poly_monic},
    {"poly_derivative", 2, 1, call_poly_derivative},
    {"singleton_bound", 3, 0, call_singleton_bound},
    {"hamming_bound", 3, 0, call_hamming_bound},
    {"gilbert_varshamov_bound", 3, 0, call_gilbert_varshamov_bound},
};
