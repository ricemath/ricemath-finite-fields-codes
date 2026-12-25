static mxArray *call_is_prime(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    const mwSize count = element_count(args[0]);
    mxArray *result = mxCreateNumericArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), mxUINT32_CLASS, mxREAL);
    for (mwIndex index = 0; index < count; ++index) {
        uint32_t out;
        const uint32_t n = (uint32_t)input_integer(args[0], (size_t)index, 4294967296.0, 0);
        if (rm_finitefieldscodes_is_prime(n, &out, detail) != 0) {
            mxDestroyArray(result);
            return mxCreateDoubleMatrix(0, 0, mxREAL);
        }
        memcpy((char *)mxGetData(result) + (size_t)index * sizeof(out), &out, sizeof(out));
    }
    return result;
}
static mxArray *call_rs_generator(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    check_scalar(args[0]);
    const uint32_t field = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    check_scalar(args[1]);
    const size_t n = (size_t)input_integer(args[1], 0, ((double)SIZE_MAX + 1.0), 0);
    check_scalar(args[2]);
    const size_t k = (size_t)input_integer(args[2], 0, ((double)SIZE_MAX + 1.0), 0);
    check_scalar(args[3]);
    const uint32_t alpha = (uint32_t)input_integer(args[3], 0, 4294967296.0, 0);
    uint32_t out[65] = {0};
    size_t out_len = {0};
    const int32_t status = rm_finitefieldscodes_rs_generator(field, n, k, alpha, out, 65, &out_len, detail);
    if (status != 0) {
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    return column(out, out_len, mxUINT32_CLASS, sizeof(*out));
}
static mxArray *call_rs_encode(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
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
    for (size_t i = 0; i < message_len; ++i) {
        message[i] = (uint32_t)input_integer(args[4], i, 4294967296.0, 0);
    }
    uint32_t out[65] = {0};
    const int32_t status = rm_finitefieldscodes_rs_encode(field, n, k, alpha, message, message_len, out, 65, detail);
    mxFree(message);
    if (status != 0) {
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    return column(out, n, mxUINT32_CLASS, sizeof(*out));
}
static mxArray *call_rs_syndromes(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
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
    for (size_t i = 0; i < word_len; ++i) {
        word[i] = (uint32_t)input_integer(args[4], i, 4294967296.0, 0);
    }
    uint32_t out[65] = {0};
    const int32_t status = rm_finitefieldscodes_rs_syndromes(field, n, k, alpha, word, word_len, out, 65, detail);
    mxFree(word);
    if (status != 0) {
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    return column(out, n - k, mxUINT32_CLASS, sizeof(*out));
}
static mxArray *call_rs_decode(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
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
    for (size_t i = 0; i < word_len; ++i) {
        word[i] = (uint32_t)input_integer(args[4], i, 4294967296.0, 0);
    }
    uint32_t out[65] = {0};
    size_t out_errors = {0};
    const int32_t status = rm_finitefieldscodes_rs_decode(field, n, k, alpha, word, word_len, out, 65, &out_errors, detail);
    mxFree(word);
    if (status != 0) {
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    const char *fields[] = {"out", "errors"};
    mxArray *result = mxCreateStructMatrix(1, 1, 2, fields);
    mxSetFieldByNumber(result, 0, 0, column(out, n, mxUINT32_CLASS, sizeof(*out)));
    mxSetFieldByNumber(result, 0, 1, scalar(&out_errors, mxUINT64_CLASS));
    return result;
}
static mxArray *call_rs_decode_erasures(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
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
    for (size_t i = 0; i < word_len; ++i) {
        word[i] = (uint32_t)input_integer(args[4], i, 4294967296.0, 0);
    }
    const size_t erasures_len = (size_t)element_count(args[5]);
    size_t *erasures = mxCalloc(erasures_len + 1, sizeof(*erasures));
    for (size_t i = 0; i < erasures_len; ++i) {
        erasures[i] = (size_t)input_integer(args[5], i, ((double)SIZE_MAX + 1.0), 0);
    }
    uint32_t out[65] = {0};
    size_t out_errors = {0};
    const int32_t status = rm_finitefieldscodes_rs_decode_erasures(field, n, k, alpha, word, word_len, erasures, erasures_len, out, 65, &out_errors, detail);
    mxFree(word);
    mxFree(erasures);
    if (status != 0) {
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    const char *fields[] = {"out", "errors"};
    mxArray *result = mxCreateStructMatrix(1, 1, 2, fields);
    mxSetFieldByNumber(result, 0, 0, column(out, n, mxUINT32_CLASS, sizeof(*out)));
    mxSetFieldByNumber(result, 0, 1, scalar(&out_errors, mxUINT64_CLASS));
    return result;
}
static mxArray *call_squarefree_factorization(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    check_scalar(args[0]);
    const uint32_t field = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    const size_t f_len = (size_t)element_count(args[1]);
    uint32_t *f = mxCalloc(f_len + 1, sizeof(*f));
    for (size_t i = 0; i < f_len; ++i) {
        f[i] = (uint32_t)input_integer(args[1], i, 4294967296.0, 0);
    }
    RmFinitefieldscodesFactor *out = mxCalloc(65, sizeof(*out));
    size_t out_len = {0};
    const int32_t status = rm_finitefieldscodes_squarefree_factorization(field, f, f_len, out, 65, &out_len, detail);
    mxFree(f);
    if (status != 0) {
        mxFree(out);
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    return factors(out, out_len);
}
static mxArray *call_distinct_degree_factorization(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    check_scalar(args[0]);
    const uint32_t field = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    const size_t f_len = (size_t)element_count(args[1]);
    uint32_t *f = mxCalloc(f_len + 1, sizeof(*f));
    for (size_t i = 0; i < f_len; ++i) {
        f[i] = (uint32_t)input_integer(args[1], i, 4294967296.0, 0);
    }
    RmFinitefieldscodesFactor *out = mxCalloc(65, sizeof(*out));
    size_t out_len = {0};
    const int32_t status = rm_finitefieldscodes_distinct_degree_factorization(field, f, f_len, out, 65, &out_len, detail);
    mxFree(f);
    if (status != 0) {
        mxFree(out);
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    return factors(out, out_len);
}
static mxArray *call_equal_degree_factorization(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    check_scalar(args[0]);
    const uint32_t field = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    const size_t f_len = (size_t)element_count(args[1]);
    uint32_t *f = mxCalloc(f_len + 1, sizeof(*f));
    for (size_t i = 0; i < f_len; ++i) {
        f[i] = (uint32_t)input_integer(args[1], i, 4294967296.0, 0);
    }
    check_scalar(args[2]);
    const size_t d = (size_t)input_integer(args[2], 0, ((double)SIZE_MAX + 1.0), 0);
    RmFinitefieldscodesFactor *out = mxCalloc(65, sizeof(*out));
    size_t out_len = {0};
    const int32_t status = rm_finitefieldscodes_equal_degree_factorization(field, f, f_len, d, out, 65, &out_len, detail);
    mxFree(f);
    if (status != 0) {
        mxFree(out);
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    return factors(out, out_len);
}
static mxArray *call_factor(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    check_scalar(args[0]);
    const uint32_t field = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    const size_t f_len = (size_t)element_count(args[1]);
    uint32_t *f = mxCalloc(f_len + 1, sizeof(*f));
    for (size_t i = 0; i < f_len; ++i) {
        f[i] = (uint32_t)input_integer(args[1], i, 4294967296.0, 0);
    }
    RmFinitefieldscodesFactor *out = mxCalloc(65, sizeof(*out));
    size_t out_len = {0};
    const int32_t status = rm_finitefieldscodes_factor(field, f, f_len, out, 65, &out_len, detail);
    mxFree(f);
    if (status != 0) {
        mxFree(out);
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    return factors(out, out_len);
}
static mxArray *call_weight_distribution(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    check_scalar(args[0]);
    const uint32_t field = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    check_scalar(args[1]);
    const size_t n = (size_t)input_integer(args[1], 0, ((double)SIZE_MAX + 1.0), 0);
    check_scalar(args[2]);
    const size_t k = (size_t)input_integer(args[2], 0, ((double)SIZE_MAX + 1.0), 0);
    const size_t generator_len = (size_t)element_count(args[3]);
    uint32_t *generator = mxCalloc(generator_len + 1, sizeof(*generator));
    for (size_t i = 0; i < generator_len; ++i) {
        generator[i] = (uint32_t)input_integer(args[3], i, 4294967296.0, 0);
    }
    uint64_t out[65] = {0};
    const int32_t status = rm_finitefieldscodes_weight_distribution(field, n, k, generator, generator_len, out, 65, detail);
    mxFree(generator);
    if (status != 0) {
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    return column(out, n + 1, mxUINT64_CLASS, sizeof(*out));
}
static mxArray *call_krawtchouk(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    const mwSize count = element_count(args[0]);
    const char *fields[] = {"lo", "hi"};
    mxArray *result = mxCreateStructArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), 2, fields);
    for (mwIndex index = 0; index < count; ++index) {
        RmFinitefieldscodesI128 out;
        const uint32_t q = (uint32_t)input_integer(args[0], (size_t)index, 4294967296.0, 0);
        const uint32_t n = (uint32_t)input_integer(args[1], (size_t)index, 4294967296.0, 0);
        const uint32_t j = (uint32_t)input_integer(args[2], (size_t)index, 4294967296.0, 0);
        const uint32_t x = (uint32_t)input_integer(args[3], (size_t)index, 4294967296.0, 0);
        if (rm_finitefieldscodes_krawtchouk(q, n, j, x, &out, detail) != 0) {
            mxDestroyArray(result);
            return mxCreateDoubleMatrix(0, 0, mxREAL);
        }
        mxSetFieldByNumber(result, index, 0, scalar(&out.lo, mxUINT64_CLASS));
        mxSetFieldByNumber(result, index, 1, scalar(&out.hi, mxINT64_CLASS));
    }
    return result;
}
static mxArray *call_macwilliams(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    check_scalar(args[0]);
    const uint32_t q = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    check_scalar(args[1]);
    const size_t n = (size_t)input_integer(args[1], 0, ((double)SIZE_MAX + 1.0), 0);
    check_scalar(args[2]);
    const uint32_t k = (uint32_t)input_integer(args[2], 0, 4294967296.0, 0);
    const size_t a_len = (size_t)element_count(args[3]);
    uint64_t *a = mxCalloc(a_len + 1, sizeof(*a));
    for (size_t i = 0; i < a_len; ++i) {
        a[i] = input_word(args[3], i);
    }
    uint64_t out[65] = {0};
    const int32_t status = rm_finitefieldscodes_macwilliams(q, n, k, a, a_len, out, 65, detail);
    mxFree(a);
    if (status != 0) {
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    return column(out, n + 1, mxUINT64_CLASS, sizeof(*out));
}
static mxArray *call_poly_degree(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    const size_t a_len = (size_t)element_count(args[0]);
    uint32_t *a = mxCalloc(a_len + 1, sizeof(*a));
    for (size_t i = 0; i < a_len; ++i) {
        a[i] = (uint32_t)input_integer(args[0], i, 4294967296.0, 0);
    }
    size_t out = {0};
    int32_t found = {0};
    const int32_t status = rm_finitefieldscodes_poly_degree(a, a_len, &out, &found, detail);
    mxFree(a);
    if (status != 0) {
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    const char *fields[] = {"out", "found"};
    mxArray *result = mxCreateStructMatrix(1, 1, 2, fields);
    mxSetFieldByNumber(result, 0, 0, scalar(&out, mxUINT64_CLASS));
    mxSetFieldByNumber(result, 0, 1, scalar(&found, mxINT32_CLASS));
    return result;
}
static mxArray *call_poly_scale(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    check_scalar(args[0]);
    const uint32_t field = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    const size_t a_len = (size_t)element_count(args[1]);
    uint32_t *a = mxCalloc(a_len + 1, sizeof(*a));
    for (size_t i = 0; i < a_len; ++i) {
        a[i] = (uint32_t)input_integer(args[1], i, 4294967296.0, 0);
    }
    check_scalar(args[2]);
    const uint32_t c = (uint32_t)input_integer(args[2], 0, 4294967296.0, 0);
    uint32_t out[65] = {0};
    size_t out_len = {0};
    const int32_t status = rm_finitefieldscodes_poly_scale(field, a, a_len, c, out, 65, &out_len, detail);
    mxFree(a);
    if (status != 0) {
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    return column(out, out_len, mxUINT32_CLASS, sizeof(*out));
}
static mxArray *call_poly_div_rem(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    check_scalar(args[0]);
    const uint32_t field = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    const size_t a_len = (size_t)element_count(args[1]);
    uint32_t *a = mxCalloc(a_len + 1, sizeof(*a));
    for (size_t i = 0; i < a_len; ++i) {
        a[i] = (uint32_t)input_integer(args[1], i, 4294967296.0, 0);
    }
    const size_t b_len = (size_t)element_count(args[2]);
    uint32_t *b = mxCalloc(b_len + 1, sizeof(*b));
    for (size_t i = 0; i < b_len; ++i) {
        b[i] = (uint32_t)input_integer(args[2], i, 4294967296.0, 0);
    }
    uint32_t q[65] = {0};
    size_t q_len = {0};
    uint32_t r[65] = {0};
    size_t r_len = {0};
    const int32_t status = rm_finitefieldscodes_poly_div_rem(field, a, a_len, b, b_len, q, 65, &q_len, r, 65, &r_len, detail);
    mxFree(a);
    mxFree(b);
    if (status != 0) {
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    const char *fields[] = {"q", "r"};
    mxArray *result = mxCreateStructMatrix(1, 1, 2, fields);
    mxSetFieldByNumber(result, 0, 0, column(q, q_len, mxUINT32_CLASS, sizeof(*q)));
    mxSetFieldByNumber(result, 0, 1, column(r, r_len, mxUINT32_CLASS, sizeof(*r)));
    return result;
}
static mxArray *call_poly_eval(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    check_scalar(args[0]);
    const uint32_t field = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    const size_t a_len = (size_t)element_count(args[1]);
    uint32_t *a = mxCalloc(a_len + 1, sizeof(*a));
    for (size_t i = 0; i < a_len; ++i) {
        a[i] = (uint32_t)input_integer(args[1], i, 4294967296.0, 0);
    }
    check_scalar(args[2]);
    const uint32_t x = (uint32_t)input_integer(args[2], 0, 4294967296.0, 0);
    uint32_t out = {0};
    const int32_t status = rm_finitefieldscodes_poly_eval(field, a, a_len, x, &out, detail);
    mxFree(a);
    if (status != 0) {
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    return scalar(&out, mxUINT32_CLASS);
}
static mxArray *call_poly_mul_mod(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    check_scalar(args[0]);
    const uint32_t field = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    const size_t a_len = (size_t)element_count(args[1]);
    uint32_t *a = mxCalloc(a_len + 1, sizeof(*a));
    for (size_t i = 0; i < a_len; ++i) {
        a[i] = (uint32_t)input_integer(args[1], i, 4294967296.0, 0);
    }
    const size_t b_len = (size_t)element_count(args[2]);
    uint32_t *b = mxCalloc(b_len + 1, sizeof(*b));
    for (size_t i = 0; i < b_len; ++i) {
        b[i] = (uint32_t)input_integer(args[2], i, 4294967296.0, 0);
    }
    const size_t m_len = (size_t)element_count(args[3]);
    uint32_t *m = mxCalloc(m_len + 1, sizeof(*m));
    for (size_t i = 0; i < m_len; ++i) {
        m[i] = (uint32_t)input_integer(args[3], i, 4294967296.0, 0);
    }
    uint32_t out[65] = {0};
    size_t out_len = {0};
    const int32_t status = rm_finitefieldscodes_poly_mul_mod(field, a, a_len, b, b_len, m, m_len, out, 65, &out_len, detail);
    mxFree(a);
    mxFree(b);
    mxFree(m);
    if (status != 0) {
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    return column(out, out_len, mxUINT32_CLASS, sizeof(*out));
}
static mxArray *call_poly_pow_mod(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    check_scalar(args[0]);
    const uint32_t field = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    const size_t a_len = (size_t)element_count(args[1]);
    uint32_t *a = mxCalloc(a_len + 1, sizeof(*a));
    for (size_t i = 0; i < a_len; ++i) {
        a[i] = (uint32_t)input_integer(args[1], i, 4294967296.0, 0);
    }
    check_scalar(args[2]);
    const uint64_t e = input_word(args[2], 0);
    const size_t m_len = (size_t)element_count(args[3]);
    uint32_t *m = mxCalloc(m_len + 1, sizeof(*m));
    for (size_t i = 0; i < m_len; ++i) {
        m[i] = (uint32_t)input_integer(args[3], i, 4294967296.0, 0);
    }
    uint32_t out[65] = {0};
    size_t out_len = {0};
    const int32_t status = rm_finitefieldscodes_poly_pow_mod(field, a, a_len, e, m, m_len, out, 65, &out_len, detail);
    mxFree(a);
    mxFree(m);
    if (status != 0) {
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    return column(out, out_len, mxUINT32_CLASS, sizeof(*out));
}
static mxArray *call_bch_generator(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    const mwSize count = element_count(args[0]);
    mxArray *result = mxCreateNumericArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), mxUINT64_CLASS, mxREAL);
    for (mwIndex index = 0; index < count; ++index) {
        uint64_t out;
        const uint32_t m = (uint32_t)input_integer(args[0], (size_t)index, 4294967296.0, 0);
        const uint32_t prim = (uint32_t)input_integer(args[1], (size_t)index, 4294967296.0, 0);
        const uint32_t t = (uint32_t)input_integer(args[2], (size_t)index, 4294967296.0, 0);
        if (rm_finitefieldscodes_bch_generator(m, prim, t, &out, detail) != 0) {
            mxDestroyArray(result);
            return mxCreateDoubleMatrix(0, 0, mxREAL);
        }
        memcpy((char *)mxGetData(result) + (size_t)index * sizeof(out), &out, sizeof(out));
    }
    return result;
}
static mxArray *call_bch_dimension(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    const mwSize count = element_count(args[0]);
    mxArray *result = mxCreateNumericArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), mxUINT32_CLASS, mxREAL);
    for (mwIndex index = 0; index < count; ++index) {
        uint32_t out;
        const uint32_t m = (uint32_t)input_integer(args[0], (size_t)index, 4294967296.0, 0);
        const uint32_t prim = (uint32_t)input_integer(args[1], (size_t)index, 4294967296.0, 0);
        const uint32_t t = (uint32_t)input_integer(args[2], (size_t)index, 4294967296.0, 0);
        if (rm_finitefieldscodes_bch_dimension(m, prim, t, &out, detail) != 0) {
            mxDestroyArray(result);
            return mxCreateDoubleMatrix(0, 0, mxREAL);
        }
        memcpy((char *)mxGetData(result) + (size_t)index * sizeof(out), &out, sizeof(out));
    }
    return result;
}
static mxArray *call_bch_encode(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    const mwSize count = element_count(args[0]);
    mxArray *result = mxCreateNumericArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), mxUINT64_CLASS, mxREAL);
    for (mwIndex index = 0; index < count; ++index) {
        uint64_t out;
        const uint32_t m = (uint32_t)input_integer(args[0], (size_t)index, 4294967296.0, 0);
        const uint32_t prim = (uint32_t)input_integer(args[1], (size_t)index, 4294967296.0, 0);
        const uint32_t t = (uint32_t)input_integer(args[2], (size_t)index, 4294967296.0, 0);
        const uint64_t message = input_word(args[3], (size_t)index);
        if (rm_finitefieldscodes_bch_encode(m, prim, t, message, &out, detail) != 0) {
            mxDestroyArray(result);
            return mxCreateDoubleMatrix(0, 0, mxREAL);
        }
        memcpy((char *)mxGetData(result) + (size_t)index * sizeof(out), &out, sizeof(out));
    }
    return result;
}
static mxArray *call_bch_syndromes(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    check_scalar(args[0]);
    const uint32_t m = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    check_scalar(args[1]);
    const uint32_t prim = (uint32_t)input_integer(args[1], 0, 4294967296.0, 0);
    check_scalar(args[2]);
    const uint32_t t = (uint32_t)input_integer(args[2], 0, 4294967296.0, 0);
    check_scalar(args[3]);
    const uint64_t word = input_word(args[3], 0);
    uint32_t out[65] = {0};
    const int32_t status = rm_finitefieldscodes_bch_syndromes(m, prim, t, word, out, 65, detail);
    if (status != 0) {
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    return column(out, (size_t)t * 2, mxUINT32_CLASS, sizeof(*out));
}
static mxArray *call_qr_generators(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    const mwSize count = element_count(args[0]);
    const char *fields[] = {"g1", "g2"};
    mxArray *result = mxCreateStructArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), 2, fields);
    for (mwIndex index = 0; index < count; ++index) {
        RmFinitefieldscodesQrGenerators out;
        const uint32_t n = (uint32_t)input_integer(args[0], (size_t)index, 4294967296.0, 0);
        if (rm_finitefieldscodes_qr_generators(n, &out, detail) != 0) {
            mxDestroyArray(result);
            return mxCreateDoubleMatrix(0, 0, mxREAL);
        }
        mxSetFieldByNumber(result, index, 0, scalar(&out.g1, mxUINT64_CLASS));
        mxSetFieldByNumber(result, index, 1, scalar(&out.g2, mxUINT64_CLASS));
    }
    return result;
}
static mxArray *call_cyclic_encode(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    const mwSize count = element_count(args[0]);
    mxArray *result = mxCreateNumericArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), mxUINT64_CLASS, mxREAL);
    for (mwIndex index = 0; index < count; ++index) {
        uint64_t out;
        const uint32_t n = (uint32_t)input_integer(args[0], (size_t)index, 4294967296.0, 0);
        const uint64_t g = input_word(args[1], (size_t)index);
        const uint64_t message = input_word(args[2], (size_t)index);
        if (rm_finitefieldscodes_cyclic_encode(n, g, message, &out, detail) != 0) {
            mxDestroyArray(result);
            return mxCreateDoubleMatrix(0, 0, mxREAL);
        }
        memcpy((char *)mxGetData(result) + (size_t)index * sizeof(out), &out, sizeof(out));
    }
    return result;
}
static mxArray *call_bch_decode(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    const mwSize count = element_count(args[0]);
    const char *fields[] = {"codeword", "message", "errors"};
    mxArray *result = mxCreateStructArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), 3, fields);
    for (mwIndex index = 0; index < count; ++index) {
        RmFinitefieldscodesBinaryDecoded out;
        const uint32_t m = (uint32_t)input_integer(args[0], (size_t)index, 4294967296.0, 0);
        const uint32_t prim = (uint32_t)input_integer(args[1], (size_t)index, 4294967296.0, 0);
        const uint32_t t = (uint32_t)input_integer(args[2], (size_t)index, 4294967296.0, 0);
        const uint64_t word = input_word(args[3], (size_t)index);
        if (rm_finitefieldscodes_bch_decode(m, prim, t, word, &out, detail) != 0) {
            mxDestroyArray(result);
            return mxCreateDoubleMatrix(0, 0, mxREAL);
        }
        mxSetFieldByNumber(result, index, 0, scalar(&out.codeword, mxUINT64_CLASS));
        mxSetFieldByNumber(result, index, 1, scalar(&out.message, mxUINT64_CLASS));
        mxSetFieldByNumber(result, index, 2, scalar(&out.errors, mxUINT32_CLASS));
    }
    return result;
}
static mxArray *call_sphere_volume(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    const mwSize count = element_count(args[0]);
    const char *fields[] = {"lo", "hi"};
    mxArray *result = mxCreateStructArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), 2, fields);
    for (mwIndex index = 0; index < count; ++index) {
        RmFinitefieldscodesU128 out;
        const uint32_t q = (uint32_t)input_integer(args[0], (size_t)index, 4294967296.0, 0);
        const uint32_t n = (uint32_t)input_integer(args[1], (size_t)index, 4294967296.0, 0);
        const uint32_t r = (uint32_t)input_integer(args[2], (size_t)index, 4294967296.0, 0);
        if (rm_finitefieldscodes_sphere_volume(q, n, r, &out, detail) != 0) {
            mxDestroyArray(result);
            return mxCreateDoubleMatrix(0, 0, mxREAL);
        }
        mxSetFieldByNumber(result, index, 0, scalar(&out.lo, mxUINT64_CLASS));
        mxSetFieldByNumber(result, index, 1, scalar(&out.hi, mxUINT64_CLASS));
    }
    return result;
}
static mxArray *call_plotkin_bound(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    const mwSize count = element_count(args[0]);
    const char *fields[] = {"lo", "hi"};
    mxArray *result = mxCreateStructArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), 2, fields);
    for (mwIndex index = 0; index < count; ++index) {
        RmFinitefieldscodesU128 out;
        const uint32_t n = (uint32_t)input_integer(args[0], (size_t)index, 4294967296.0, 0);
        const uint32_t d = (uint32_t)input_integer(args[1], (size_t)index, 4294967296.0, 0);
        if (rm_finitefieldscodes_plotkin_bound(n, d, &out, detail) != 0) {
            mxDestroyArray(result);
            return mxCreateDoubleMatrix(0, 0, mxREAL);
        }
        mxSetFieldByNumber(result, index, 0, scalar(&out.lo, mxUINT64_CLASS));
        mxSetFieldByNumber(result, index, 1, scalar(&out.hi, mxUINT64_CLASS));
    }
    return result;
}
static mxArray *call_griesmer_length(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    const mwSize count = element_count(args[0]);
    mxArray *result = mxCreateNumericArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), mxUINT64_CLASS, mxREAL);
    for (mwIndex index = 0; index < count; ++index) {
        uint64_t out;
        const uint32_t q = (uint32_t)input_integer(args[0], (size_t)index, 4294967296.0, 0);
        const uint32_t k = (uint32_t)input_integer(args[1], (size_t)index, 4294967296.0, 0);
        const uint64_t d = input_word(args[2], (size_t)index);
        if (rm_finitefieldscodes_griesmer_length(q, k, d, &out, detail) != 0) {
            mxDestroyArray(result);
            return mxCreateDoubleMatrix(0, 0, mxREAL);
        }
        memcpy((char *)mxGetData(result) + (size_t)index * sizeof(out), &out, sizeof(out));
    }
    return result;
}
static mxArray *call_hamming_encode(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    const mwSize count = element_count(args[0]);
    mxArray *result = mxCreateNumericArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), mxUINT64_CLASS, mxREAL);
    for (mwIndex index = 0; index < count; ++index) {
        uint64_t out;
        const uint32_t r = (uint32_t)input_integer(args[0], (size_t)index, 4294967296.0, 0);
        const uint64_t message = input_word(args[1], (size_t)index);
        if (rm_finitefieldscodes_hamming_encode(r, message, &out, detail) != 0) {
            mxDestroyArray(result);
            return mxCreateDoubleMatrix(0, 0, mxREAL);
        }
        memcpy((char *)mxGetData(result) + (size_t)index * sizeof(out), &out, sizeof(out));
    }
    return result;
}
static mxArray *call_hamming_syndrome(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    const mwSize count = element_count(args[0]);
    mxArray *result = mxCreateNumericArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), mxUINT32_CLASS, mxREAL);
    for (mwIndex index = 0; index < count; ++index) {
        uint32_t out;
        const uint32_t r = (uint32_t)input_integer(args[0], (size_t)index, 4294967296.0, 0);
        const uint64_t word = input_word(args[1], (size_t)index);
        if (rm_finitefieldscodes_hamming_syndrome(r, word, &out, detail) != 0) {
            mxDestroyArray(result);
            return mxCreateDoubleMatrix(0, 0, mxREAL);
        }
        memcpy((char *)mxGetData(result) + (size_t)index * sizeof(out), &out, sizeof(out));
    }
    return result;
}
static mxArray *call_hamming_decode(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    const mwSize count = element_count(args[0]);
    const char *fields[] = {"codeword", "message", "errors"};
    mxArray *result = mxCreateStructArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), 3, fields);
    for (mwIndex index = 0; index < count; ++index) {
        RmFinitefieldscodesBinaryDecoded out;
        const uint32_t r = (uint32_t)input_integer(args[0], (size_t)index, 4294967296.0, 0);
        const uint64_t word = input_word(args[1], (size_t)index);
        if (rm_finitefieldscodes_hamming_decode(r, word, &out, detail) != 0) {
            mxDestroyArray(result);
            return mxCreateDoubleMatrix(0, 0, mxREAL);
        }
        mxSetFieldByNumber(result, index, 0, scalar(&out.codeword, mxUINT64_CLASS));
        mxSetFieldByNumber(result, index, 1, scalar(&out.message, mxUINT64_CLASS));
        mxSetFieldByNumber(result, index, 2, scalar(&out.errors, mxUINT32_CLASS));
    }
    return result;
}
static mxArray *call_extended_hamming_encode(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    const mwSize count = element_count(args[0]);
    mxArray *result = mxCreateNumericArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), mxUINT64_CLASS, mxREAL);
    for (mwIndex index = 0; index < count; ++index) {
        uint64_t out;
        const uint32_t r = (uint32_t)input_integer(args[0], (size_t)index, 4294967296.0, 0);
        const uint64_t message = input_word(args[1], (size_t)index);
        if (rm_finitefieldscodes_extended_hamming_encode(r, message, &out, detail) != 0) {
            mxDestroyArray(result);
            return mxCreateDoubleMatrix(0, 0, mxREAL);
        }
        memcpy((char *)mxGetData(result) + (size_t)index * sizeof(out), &out, sizeof(out));
    }
    return result;
}
static mxArray *call_extended_hamming_decode(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    const mwSize count = element_count(args[0]);
    const char *fields[] = {"codeword", "message", "errors"};
    mxArray *result = mxCreateStructArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), 3, fields);
    for (mwIndex index = 0; index < count; ++index) {
        RmFinitefieldscodesBinaryDecoded out;
        const uint32_t r = (uint32_t)input_integer(args[0], (size_t)index, 4294967296.0, 0);
        const uint64_t word = input_word(args[1], (size_t)index);
        if (rm_finitefieldscodes_extended_hamming_decode(r, word, &out, detail) != 0) {
            mxDestroyArray(result);
            return mxCreateDoubleMatrix(0, 0, mxREAL);
        }
        mxSetFieldByNumber(result, index, 0, scalar(&out.codeword, mxUINT64_CLASS));
        mxSetFieldByNumber(result, index, 1, scalar(&out.message, mxUINT64_CLASS));
        mxSetFieldByNumber(result, index, 2, scalar(&out.errors, mxUINT32_CLASS));
    }
    return result;
}
static mxArray *call_is_irreducible(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    check_scalar(args[0]);
    const uint32_t field = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    const size_t f_len = (size_t)element_count(args[1]);
    uint32_t *f = mxCalloc(f_len + 1, sizeof(*f));
    for (size_t i = 0; i < f_len; ++i) {
        f[i] = (uint32_t)input_integer(args[1], i, 4294967296.0, 0);
    }
    int32_t out = {0};
    const int32_t status = rm_finitefieldscodes_is_irreducible(field, f, f_len, &out, detail);
    mxFree(f);
    if (status != 0) {
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    return scalar(&out, mxINT32_CLASS);
}
static mxArray *call_order_of_x(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    check_scalar(args[0]);
    const uint32_t field = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    const size_t f_len = (size_t)element_count(args[1]);
    uint32_t *f = mxCalloc(f_len + 1, sizeof(*f));
    for (size_t i = 0; i < f_len; ++i) {
        f[i] = (uint32_t)input_integer(args[1], i, 4294967296.0, 0);
    }
    uint64_t out = {0};
    const int32_t status = rm_finitefieldscodes_order_of_x(field, f, f_len, &out, detail);
    mxFree(f);
    if (status != 0) {
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    return scalar(&out, mxUINT64_CLASS);
}
static mxArray *call_is_primitive(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    check_scalar(args[0]);
    const uint32_t field = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    const size_t f_len = (size_t)element_count(args[1]);
    uint32_t *f = mxCalloc(f_len + 1, sizeof(*f));
    for (size_t i = 0; i < f_len; ++i) {
        f[i] = (uint32_t)input_integer(args[1], i, 4294967296.0, 0);
    }
    int32_t out = {0};
    const int32_t status = rm_finitefieldscodes_is_primitive(field, f, f_len, &out, detail);
    mxFree(f);
    if (status != 0) {
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    return scalar(&out, mxINT32_CLASS);
}
static mxArray *call_first_irreducible(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    check_scalar(args[0]);
    const uint32_t field = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    check_scalar(args[1]);
    const size_t m = (size_t)input_integer(args[1], 0, ((double)SIZE_MAX + 1.0), 0);
    uint32_t out[65] = {0};
    size_t out_len = {0};
    const int32_t status = rm_finitefieldscodes_first_irreducible(field, m, out, 65, &out_len, detail);
    if (status != 0) {
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    return column(out, out_len, mxUINT32_CLASS, sizeof(*out));
}
static mxArray *call_first_primitive(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    check_scalar(args[0]);
    const uint32_t field = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    check_scalar(args[1]);
    const size_t m = (size_t)input_integer(args[1], 0, ((double)SIZE_MAX + 1.0), 0);
    uint32_t out[65] = {0};
    size_t out_len = {0};
    const int32_t status = rm_finitefieldscodes_first_primitive(field, m, out, 65, &out_len, detail);
    if (status != 0) {
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    return column(out, out_len, mxUINT32_CLASS, sizeof(*out));
}
static mxArray *call_count_irreducible(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    const mwSize count = element_count(args[0]);
    const char *fields[] = {"lo", "hi"};
    mxArray *result = mxCreateStructArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), 2, fields);
    for (mwIndex index = 0; index < count; ++index) {
        RmFinitefieldscodesU128 out;
        const uint32_t field = (uint32_t)input_integer(args[0], (size_t)index, 4294967296.0, 0);
        const size_t m = (size_t)input_integer(args[1], (size_t)index, ((double)SIZE_MAX + 1.0), 0);
        if (rm_finitefieldscodes_count_irreducible(field, m, &out, detail) != 0) {
            mxDestroyArray(result);
            return mxCreateDoubleMatrix(0, 0, mxREAL);
        }
        mxSetFieldByNumber(result, index, 0, scalar(&out.lo, mxUINT64_CLASS));
        mxSetFieldByNumber(result, index, 1, scalar(&out.hi, mxUINT64_CLASS));
    }
    return result;
}
static mxArray *call_count_primitive(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    const mwSize count = element_count(args[0]);
    mxArray *result = mxCreateNumericArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), mxUINT64_CLASS, mxREAL);
    for (mwIndex index = 0; index < count; ++index) {
        uint64_t out;
        const uint32_t field = (uint32_t)input_integer(args[0], (size_t)index, 4294967296.0, 0);
        const size_t m = (size_t)input_integer(args[1], (size_t)index, ((double)SIZE_MAX + 1.0), 0);
        if (rm_finitefieldscodes_count_primitive(field, m, &out, detail) != 0) {
            mxDestroyArray(result);
            return mxCreateDoubleMatrix(0, 0, mxREAL);
        }
        memcpy((char *)mxGetData(result) + (size_t)index * sizeof(out), &out, sizeof(out));
    }
    return result;
}
static mxArray *call_rm_dimension(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    const mwSize count = element_count(args[0]);
    mxArray *result = mxCreateNumericArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), mxUINT32_CLASS, mxREAL);
    for (mwIndex index = 0; index < count; ++index) {
        uint32_t out;
        const uint32_t r = (uint32_t)input_integer(args[0], (size_t)index, 4294967296.0, 0);
        const uint32_t m = (uint32_t)input_integer(args[1], (size_t)index, 4294967296.0, 0);
        if (rm_finitefieldscodes_rm_dimension(r, m, &out, detail) != 0) {
            mxDestroyArray(result);
            return mxCreateDoubleMatrix(0, 0, mxREAL);
        }
        memcpy((char *)mxGetData(result) + (size_t)index * sizeof(out), &out, sizeof(out));
    }
    return result;
}
static mxArray *call_rm_generator(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    check_scalar(args[0]);
    const uint32_t r = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    check_scalar(args[1]);
    const uint32_t m = (uint32_t)input_integer(args[1], 0, 4294967296.0, 0);
    uint64_t rows[65] = {0};
    size_t rows_len = {0};
    const int32_t status = rm_finitefieldscodes_rm_generator(r, m, rows, 65, &rows_len, detail);
    if (status != 0) {
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    return column(rows, rows_len, mxUINT64_CLASS, sizeof(*rows));
}
static mxArray *call_rm_encode(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    const mwSize count = element_count(args[0]);
    mxArray *result = mxCreateNumericArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), mxUINT64_CLASS, mxREAL);
    for (mwIndex index = 0; index < count; ++index) {
        uint64_t out;
        const uint32_t r = (uint32_t)input_integer(args[0], (size_t)index, 4294967296.0, 0);
        const uint32_t m = (uint32_t)input_integer(args[1], (size_t)index, 4294967296.0, 0);
        const uint64_t message = input_word(args[2], (size_t)index);
        if (rm_finitefieldscodes_rm_encode(r, m, message, &out, detail) != 0) {
            mxDestroyArray(result);
            return mxCreateDoubleMatrix(0, 0, mxREAL);
        }
        memcpy((char *)mxGetData(result) + (size_t)index * sizeof(out), &out, sizeof(out));
    }
    return result;
}
static mxArray *call_rm_decode(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    const mwSize count = element_count(args[0]);
    const char *fields[] = {"codeword", "message", "errors"};
    mxArray *result = mxCreateStructArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), 3, fields);
    for (mwIndex index = 0; index < count; ++index) {
        RmFinitefieldscodesBinaryDecoded out;
        const uint32_t r = (uint32_t)input_integer(args[0], (size_t)index, 4294967296.0, 0);
        const uint32_t m = (uint32_t)input_integer(args[1], (size_t)index, 4294967296.0, 0);
        const uint64_t word = input_word(args[2], (size_t)index);
        if (rm_finitefieldscodes_rm_decode(r, m, word, &out, detail) != 0) {
            mxDestroyArray(result);
            return mxCreateDoubleMatrix(0, 0, mxREAL);
        }
        mxSetFieldByNumber(result, index, 0, scalar(&out.codeword, mxUINT64_CLASS));
        mxSetFieldByNumber(result, index, 1, scalar(&out.message, mxUINT64_CLASS));
        mxSetFieldByNumber(result, index, 2, scalar(&out.errors, mxUINT32_CLASS));
    }
    return result;
}
static mxArray *call_rm1_decode_ml(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    const mwSize count = element_count(args[0]);
    const char *fields[] = {"codeword", "message", "errors"};
    mxArray *result = mxCreateStructArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), 3, fields);
    for (mwIndex index = 0; index < count; ++index) {
        RmFinitefieldscodesBinaryDecoded out;
        const uint32_t m = (uint32_t)input_integer(args[0], (size_t)index, 4294967296.0, 0);
        const uint64_t word = input_word(args[1], (size_t)index);
        if (rm_finitefieldscodes_rm1_decode_ml(m, word, &out, detail) != 0) {
            mxDestroyArray(result);
            return mxCreateDoubleMatrix(0, 0, mxREAL);
        }
        mxSetFieldByNumber(result, index, 0, scalar(&out.codeword, mxUINT64_CLASS));
        mxSetFieldByNumber(result, index, 1, scalar(&out.message, mxUINT64_CLASS));
        mxSetFieldByNumber(result, index, 2, scalar(&out.errors, mxUINT32_CLASS));
    }
    return result;
}
static mxArray *call_rm1_decode_soft(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    check_scalar(args[0]);
    const uint32_t m = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    const size_t soft_len = (size_t)element_count(args[1]);
    int32_t *soft = mxCalloc(soft_len + 1, sizeof(*soft));
    for (size_t i = 0; i < soft_len; ++i) {
        soft[i] = (int32_t)input_integer(args[1], i, 2147483648.0, 1);
    }
    RmFinitefieldscodesBinaryDecoded out = {0};
    const int32_t status = rm_finitefieldscodes_rm1_decode_soft(m, soft, soft_len, &out, detail);
    mxFree(soft);
    if (status != 0) {
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    const char *fields[] = {"codeword", "message", "errors"};
    mxArray *result = mxCreateStructMatrix(1, 1, 3, fields);
    mxSetFieldByNumber(result, 0, 0, scalar(&out.codeword, mxUINT64_CLASS));
    mxSetFieldByNumber(result, 0, 1, scalar(&out.message, mxUINT64_CLASS));
    mxSetFieldByNumber(result, 0, 2, scalar(&out.errors, mxUINT32_CLASS));
    return result;
}
static mxArray *call_ntt(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    check_scalar(args[0]);
    const uint32_t field = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    const size_t data_len = (size_t)element_count(args[1]);
    uint32_t *data = mxCalloc(data_len + 1, sizeof(*data));
    for (size_t i = 0; i < data_len; ++i) {
        data[i] = (uint32_t)input_integer(args[1], i, 4294967296.0, 0);
    }
    check_scalar(args[2]);
    const uint32_t root = (uint32_t)input_integer(args[2], 0, 4294967296.0, 0);
    uint32_t out[65] = {0};
    size_t out_len = {0};
    const int32_t status = rm_finitefieldscodes_ntt(field, data, data_len, root, out, 65, &out_len, detail);
    mxFree(data);
    if (status != 0) {
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    return column(out, out_len, mxUINT32_CLASS, sizeof(*out));
}
static mxArray *call_intt(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    check_scalar(args[0]);
    const uint32_t field = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    const size_t data_len = (size_t)element_count(args[1]);
    uint32_t *data = mxCalloc(data_len + 1, sizeof(*data));
    for (size_t i = 0; i < data_len; ++i) {
        data[i] = (uint32_t)input_integer(args[1], i, 4294967296.0, 0);
    }
    check_scalar(args[2]);
    const uint32_t root = (uint32_t)input_integer(args[2], 0, 4294967296.0, 0);
    uint32_t out[65] = {0};
    size_t out_len = {0};
    const int32_t status = rm_finitefieldscodes_intt(field, data, data_len, root, out, 65, &out_len, detail);
    mxFree(data);
    if (status != 0) {
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    return column(out, out_len, mxUINT32_CLASS, sizeof(*out));
}
static mxArray *call_convolve_mod(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    check_scalar(args[0]);
    const uint32_t field = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    const size_t a_len = (size_t)element_count(args[1]);
    uint32_t *a = mxCalloc(a_len + 1, sizeof(*a));
    for (size_t i = 0; i < a_len; ++i) {
        a[i] = (uint32_t)input_integer(args[1], i, 4294967296.0, 0);
    }
    const size_t b_len = (size_t)element_count(args[2]);
    uint32_t *b = mxCalloc(b_len + 1, sizeof(*b));
    for (size_t i = 0; i < b_len; ++i) {
        b[i] = (uint32_t)input_integer(args[2], i, 4294967296.0, 0);
    }
    uint32_t out[65] = {0};
    uint32_t scratch[65] = {0};
    size_t out_len = {0};
    const int32_t status = rm_finitefieldscodes_convolve_mod(field, a, a_len, b, b_len, out, 65, scratch, 65, &out_len, detail);
    mxFree(a);
    mxFree(b);
    if (status != 0) {
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    return column(out, out_len, mxUINT32_CLASS, sizeof(*out));
}
static mxArray *call_ntt_root(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    const mwSize count = element_count(args[0]);
    mxArray *result = mxCreateNumericArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), mxUINT32_CLASS, mxREAL);
    for (mwIndex index = 0; index < count; ++index) {
        uint32_t out;
        const uint32_t field = (uint32_t)input_integer(args[0], (size_t)index, 4294967296.0, 0);
        const size_t n = (size_t)input_integer(args[1], (size_t)index, ((double)SIZE_MAX + 1.0), 0);
        if (rm_finitefieldscodes_ntt_root(field, n, &out, detail) != 0) {
            mxDestroyArray(result);
            return mxCreateDoubleMatrix(0, 0, mxREAL);
        }
        memcpy((char *)mxGetData(result) + (size_t)index * sizeof(out), &out, sizeof(out));
    }
    return result;
}
static mxArray *call_convolve_cyclic_mod(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    check_scalar(args[0]);
    const uint32_t field = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    const size_t a_len = (size_t)element_count(args[1]);
    uint32_t *a = mxCalloc(a_len + 1, sizeof(*a));
    for (size_t i = 0; i < a_len; ++i) {
        a[i] = (uint32_t)input_integer(args[1], i, 4294967296.0, 0);
    }
    const size_t b_len = (size_t)element_count(args[2]);
    uint32_t *b = mxCalloc(b_len + 1, sizeof(*b));
    for (size_t i = 0; i < b_len; ++i) {
        b[i] = (uint32_t)input_integer(args[2], i, 4294967296.0, 0);
    }
    uint32_t out[65] = {0};
    uint32_t scratch[65] = {0};
    size_t out_len = {0};
    const int32_t status = rm_finitefieldscodes_convolve_cyclic_mod(field, a, a_len, b, b_len, out, 65, scratch, 65, &out_len, detail);
    mxFree(a);
    mxFree(b);
    if (status != 0) {
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    return column(out, out_len, mxUINT32_CLASS, sizeof(*out));
}
static mxArray *call_gf2m_add(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    const mwSize count = element_count(args[0]);
    mxArray *result = mxCreateNumericArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), mxUINT16_CLASS, mxREAL);
    for (mwIndex index = 0; index < count; ++index) {
        uint16_t out;
        const size_t m = (size_t)input_integer(args[0], (size_t)index, ((double)SIZE_MAX + 1.0), 0);
        const uint32_t polynomial = (uint32_t)input_integer(args[1], (size_t)index, 4294967296.0, 0);
        const uint16_t a = (uint16_t)input_integer(args[2], (size_t)index, 65536.0, 0);
        const uint16_t b = (uint16_t)input_integer(args[3], (size_t)index, 65536.0, 0);
        if (rm_finitefieldscodes_gf2m_add(m, polynomial, a, b, &out, detail) != 0) {
            mxDestroyArray(result);
            return mxCreateDoubleMatrix(0, 0, mxREAL);
        }
        memcpy((char *)mxGetData(result) + (size_t)index * sizeof(out), &out, sizeof(out));
    }
    return result;
}
static mxArray *call_gf2m_mul(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    const mwSize count = element_count(args[0]);
    mxArray *result = mxCreateNumericArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), mxUINT16_CLASS, mxREAL);
    for (mwIndex index = 0; index < count; ++index) {
        uint16_t out;
        const size_t m = (size_t)input_integer(args[0], (size_t)index, ((double)SIZE_MAX + 1.0), 0);
        const uint32_t polynomial = (uint32_t)input_integer(args[1], (size_t)index, 4294967296.0, 0);
        const uint16_t a = (uint16_t)input_integer(args[2], (size_t)index, 65536.0, 0);
        const uint16_t b = (uint16_t)input_integer(args[3], (size_t)index, 65536.0, 0);
        if (rm_finitefieldscodes_gf2m_mul(m, polynomial, a, b, &out, detail) != 0) {
            mxDestroyArray(result);
            return mxCreateDoubleMatrix(0, 0, mxREAL);
        }
        memcpy((char *)mxGetData(result) + (size_t)index * sizeof(out), &out, sizeof(out));
    }
    return result;
}
static mxArray *call_gf2m_pow(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    const mwSize count = element_count(args[0]);
    mxArray *result = mxCreateNumericArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), mxUINT16_CLASS, mxREAL);
    for (mwIndex index = 0; index < count; ++index) {
        uint16_t out;
        const size_t m = (size_t)input_integer(args[0], (size_t)index, ((double)SIZE_MAX + 1.0), 0);
        const uint32_t polynomial = (uint32_t)input_integer(args[1], (size_t)index, 4294967296.0, 0);
        const uint16_t a = (uint16_t)input_integer(args[2], (size_t)index, 65536.0, 0);
        const uint64_t e = input_word(args[3], (size_t)index);
        if (rm_finitefieldscodes_gf2m_pow(m, polynomial, a, e, &out, detail) != 0) {
            mxDestroyArray(result);
            return mxCreateDoubleMatrix(0, 0, mxREAL);
        }
        memcpy((char *)mxGetData(result) + (size_t)index * sizeof(out), &out, sizeof(out));
    }
    return result;
}
static mxArray *call_gf2m_inv(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    const mwSize count = element_count(args[0]);
    mxArray *result = mxCreateNumericArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), mxUINT16_CLASS, mxREAL);
    for (mwIndex index = 0; index < count; ++index) {
        uint16_t out;
        const size_t m = (size_t)input_integer(args[0], (size_t)index, ((double)SIZE_MAX + 1.0), 0);
        const uint32_t polynomial = (uint32_t)input_integer(args[1], (size_t)index, 4294967296.0, 0);
        const uint16_t a = (uint16_t)input_integer(args[2], (size_t)index, 65536.0, 0);
        if (rm_finitefieldscodes_gf2m_inv(m, polynomial, a, &out, detail) != 0) {
            mxDestroyArray(result);
            return mxCreateDoubleMatrix(0, 0, mxREAL);
        }
        memcpy((char *)mxGetData(result) + (size_t)index * sizeof(out), &out, sizeof(out));
    }
    return result;
}
static mxArray *call_gf2m_fill_tables(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    check_scalar(args[0]);
    const size_t m = (size_t)input_integer(args[0], 0, ((double)SIZE_MAX + 1.0), 0);
    check_scalar(args[1]);
    const uint32_t polynomial = (uint32_t)input_integer(args[1], 0, 4294967296.0, 0);
    static uint16_t exp[65536];
    memset(exp, 0, sizeof(exp));
    static uint16_t log[65536];
    memset(log, 0, sizeof(log));
    const int32_t status = rm_finitefieldscodes_gf2m_fill_tables(m, polynomial, exp, 65536, log, 65536, detail);
    if (status != 0) {
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    const char *fields[] = {"exp", "log"};
    mxArray *result = mxCreateStructMatrix(1, 1, 2, fields);
    mxSetFieldByNumber(result, 0, 0, column(exp, ((size_t)1 << m), mxUINT16_CLASS, sizeof(*exp)));
    mxSetFieldByNumber(result, 0, 1, column(log, ((size_t)1 << m), mxUINT16_CLASS, sizeof(*log)));
    return result;
}
static mxArray *call_gf2m_mul_tables(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    check_scalar(args[0]);
    const size_t m = (size_t)input_integer(args[0], 0, ((double)SIZE_MAX + 1.0), 0);
    check_scalar(args[1]);
    const uint32_t polynomial = (uint32_t)input_integer(args[1], 0, 4294967296.0, 0);
    const size_t exp_len = (size_t)element_count(args[2]);
    uint16_t *exp = mxCalloc(exp_len + 1, sizeof(*exp));
    for (size_t i = 0; i < exp_len; ++i) {
        exp[i] = (uint16_t)input_integer(args[2], i, 65536.0, 0);
    }
    const size_t log_len = (size_t)element_count(args[3]);
    uint16_t *log = mxCalloc(log_len + 1, sizeof(*log));
    for (size_t i = 0; i < log_len; ++i) {
        log[i] = (uint16_t)input_integer(args[3], i, 65536.0, 0);
    }
    check_scalar(args[4]);
    const uint16_t a = (uint16_t)input_integer(args[4], 0, 65536.0, 0);
    check_scalar(args[5]);
    const uint16_t b = (uint16_t)input_integer(args[5], 0, 65536.0, 0);
    static uint16_t out[65536];
    memset(out, 0, sizeof(out));
    const int32_t status = rm_finitefieldscodes_gf2m_mul_tables(m, polynomial, exp, exp_len, log, log_len, a, b, &out, detail);
    mxFree(exp);
    mxFree(log);
    if (status != 0) {
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    return scalar(&out, mxUINT16_CLASS);
}
static mxArray *call_rs2m_generator(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    check_scalar(args[0]);
    const size_t m = (size_t)input_integer(args[0], 0, ((double)SIZE_MAX + 1.0), 0);
    check_scalar(args[1]);
    const uint32_t polynomial = (uint32_t)input_integer(args[1], 0, 4294967296.0, 0);
    check_scalar(args[2]);
    const size_t parity = (size_t)input_integer(args[2], 0, ((double)SIZE_MAX + 1.0), 0);
    check_scalar(args[3]);
    const size_t first_root = (size_t)input_integer(args[3], 0, ((double)SIZE_MAX + 1.0), 0);
    static uint16_t out[65536];
    memset(out, 0, sizeof(out));
    size_t out_len = {0};
    const int32_t status = rm_finitefieldscodes_rs2m_generator(m, polynomial, parity, first_root, out, 65536, &out_len, detail);
    if (status != 0) {
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    return column(out, out_len, mxUINT16_CLASS, sizeof(*out));
}
static mxArray *call_rs2m_encode(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    check_scalar(args[0]);
    const size_t m = (size_t)input_integer(args[0], 0, ((double)SIZE_MAX + 1.0), 0);
    check_scalar(args[1]);
    const uint32_t polynomial = (uint32_t)input_integer(args[1], 0, 4294967296.0, 0);
    check_scalar(args[2]);
    const size_t n = (size_t)input_integer(args[2], 0, ((double)SIZE_MAX + 1.0), 0);
    check_scalar(args[3]);
    const size_t k = (size_t)input_integer(args[3], 0, ((double)SIZE_MAX + 1.0), 0);
    check_scalar(args[4]);
    const size_t first_root = (size_t)input_integer(args[4], 0, ((double)SIZE_MAX + 1.0), 0);
    const size_t message_len = (size_t)element_count(args[5]);
    uint16_t *message = mxCalloc(message_len + 1, sizeof(*message));
    for (size_t i = 0; i < message_len; ++i) {
        message[i] = (uint16_t)input_integer(args[5], i, 65536.0, 0);
    }
    static uint16_t out[65536];
    memset(out, 0, sizeof(out));
    static uint16_t scratch[524296];
    memset(scratch, 0, sizeof(scratch));
    const int32_t status = rm_finitefieldscodes_rs2m_encode(m, polynomial, n, k, first_root, message, message_len, out, 65536, scratch, 524296, detail);
    mxFree(message);
    if (status != 0) {
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    return column(out, n, mxUINT16_CLASS, sizeof(*out));
}
static mxArray *call_rs2m_syndromes(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    check_scalar(args[0]);
    const size_t m = (size_t)input_integer(args[0], 0, ((double)SIZE_MAX + 1.0), 0);
    check_scalar(args[1]);
    const uint32_t polynomial = (uint32_t)input_integer(args[1], 0, 4294967296.0, 0);
    check_scalar(args[2]);
    const size_t n = (size_t)input_integer(args[2], 0, ((double)SIZE_MAX + 1.0), 0);
    check_scalar(args[3]);
    const size_t k = (size_t)input_integer(args[3], 0, ((double)SIZE_MAX + 1.0), 0);
    check_scalar(args[4]);
    const size_t first_root = (size_t)input_integer(args[4], 0, ((double)SIZE_MAX + 1.0), 0);
    const size_t word_len = (size_t)element_count(args[5]);
    uint16_t *word = mxCalloc(word_len + 1, sizeof(*word));
    for (size_t i = 0; i < word_len; ++i) {
        word[i] = (uint16_t)input_integer(args[5], i, 65536.0, 0);
    }
    static uint16_t out[65536];
    memset(out, 0, sizeof(out));
    const int32_t status = rm_finitefieldscodes_rs2m_syndromes(m, polynomial, n, k, first_root, word, word_len, out, 65536, detail);
    mxFree(word);
    if (status != 0) {
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    return column(out, n - k, mxUINT16_CLASS, sizeof(*out));
}
static mxArray *call_rs2m_decode(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    check_scalar(args[0]);
    const size_t m = (size_t)input_integer(args[0], 0, ((double)SIZE_MAX + 1.0), 0);
    check_scalar(args[1]);
    const uint32_t polynomial = (uint32_t)input_integer(args[1], 0, 4294967296.0, 0);
    check_scalar(args[2]);
    const size_t n = (size_t)input_integer(args[2], 0, ((double)SIZE_MAX + 1.0), 0);
    check_scalar(args[3]);
    const size_t k = (size_t)input_integer(args[3], 0, ((double)SIZE_MAX + 1.0), 0);
    check_scalar(args[4]);
    const size_t first_root = (size_t)input_integer(args[4], 0, ((double)SIZE_MAX + 1.0), 0);
    const size_t word_len = (size_t)element_count(args[5]);
    uint16_t *word = mxCalloc(word_len + 1, sizeof(*word));
    for (size_t i = 0; i < word_len; ++i) {
        word[i] = (uint16_t)input_integer(args[5], i, 65536.0, 0);
    }
    const size_t erasures_len = (size_t)element_count(args[6]);
    size_t *erasures = mxCalloc(erasures_len + 1, sizeof(*erasures));
    for (size_t i = 0; i < erasures_len; ++i) {
        erasures[i] = (size_t)input_integer(args[6], i, ((double)SIZE_MAX + 1.0), 0);
    }
    static uint16_t out[65536];
    memset(out, 0, sizeof(out));
    static uint16_t scratch[524296];
    memset(scratch, 0, sizeof(scratch));
    size_t out_errors = {0};
    const int32_t status = rm_finitefieldscodes_rs2m_decode(m, polynomial, n, k, first_root, word, word_len, erasures, erasures_len, out, 65536, scratch, 524296, &out_errors, detail);
    mxFree(word);
    mxFree(erasures);
    if (status != 0) {
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    const char *fields[] = {"out", "errors"};
    mxArray *result = mxCreateStructMatrix(1, 1, 2, fields);
    mxSetFieldByNumber(result, 0, 0, column(out, n, mxUINT16_CLASS, sizeof(*out)));
    mxSetFieldByNumber(result, 0, 1, scalar(&out_errors, mxUINT64_CLASS));
    return result;
}
static mxArray *call_rs2m_encode_bytes(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    check_scalar(args[0]);
    const size_t m = (size_t)input_integer(args[0], 0, ((double)SIZE_MAX + 1.0), 0);
    check_scalar(args[1]);
    const uint32_t polynomial = (uint32_t)input_integer(args[1], 0, 4294967296.0, 0);
    check_scalar(args[2]);
    const size_t n = (size_t)input_integer(args[2], 0, ((double)SIZE_MAX + 1.0), 0);
    check_scalar(args[3]);
    const size_t k = (size_t)input_integer(args[3], 0, ((double)SIZE_MAX + 1.0), 0);
    check_scalar(args[4]);
    const size_t first_root = (size_t)input_integer(args[4], 0, ((double)SIZE_MAX + 1.0), 0);
    const size_t message_len = (size_t)element_count(args[5]);
    uint8_t *message = mxCalloc(message_len + 1, sizeof(*message));
    for (size_t i = 0; i < message_len; ++i) {
        message[i] = (uint8_t)input_integer(args[5], i, 256.0, 0);
    }
    static uint8_t out[65536];
    memset(out, 0, sizeof(out));
    static uint16_t scratch[524296];
    memset(scratch, 0, sizeof(scratch));
    const int32_t status = rm_finitefieldscodes_rs2m_encode_bytes(m, polynomial, n, k, first_root, message, message_len, out, 65536, scratch, 524296, detail);
    mxFree(message);
    if (status != 0) {
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    return column(out, n, mxUINT8_CLASS, sizeof(*out));
}
static mxArray *call_rs2m_syndromes_bytes(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    check_scalar(args[0]);
    const size_t m = (size_t)input_integer(args[0], 0, ((double)SIZE_MAX + 1.0), 0);
    check_scalar(args[1]);
    const uint32_t polynomial = (uint32_t)input_integer(args[1], 0, 4294967296.0, 0);
    check_scalar(args[2]);
    const size_t n = (size_t)input_integer(args[2], 0, ((double)SIZE_MAX + 1.0), 0);
    check_scalar(args[3]);
    const size_t k = (size_t)input_integer(args[3], 0, ((double)SIZE_MAX + 1.0), 0);
    check_scalar(args[4]);
    const size_t first_root = (size_t)input_integer(args[4], 0, ((double)SIZE_MAX + 1.0), 0);
    const size_t word_len = (size_t)element_count(args[5]);
    uint8_t *word = mxCalloc(word_len + 1, sizeof(*word));
    for (size_t i = 0; i < word_len; ++i) {
        word[i] = (uint8_t)input_integer(args[5], i, 256.0, 0);
    }
    static uint16_t out[65536];
    memset(out, 0, sizeof(out));
    const int32_t status = rm_finitefieldscodes_rs2m_syndromes_bytes(m, polynomial, n, k, first_root, word, word_len, out, 65536, detail);
    mxFree(word);
    if (status != 0) {
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    return column(out, n - k, mxUINT16_CLASS, sizeof(*out));
}
static mxArray *call_rs2m_decode_bytes(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    check_scalar(args[0]);
    const size_t m = (size_t)input_integer(args[0], 0, ((double)SIZE_MAX + 1.0), 0);
    check_scalar(args[1]);
    const uint32_t polynomial = (uint32_t)input_integer(args[1], 0, 4294967296.0, 0);
    check_scalar(args[2]);
    const size_t n = (size_t)input_integer(args[2], 0, ((double)SIZE_MAX + 1.0), 0);
    check_scalar(args[3]);
    const size_t k = (size_t)input_integer(args[3], 0, ((double)SIZE_MAX + 1.0), 0);
    check_scalar(args[4]);
    const size_t first_root = (size_t)input_integer(args[4], 0, ((double)SIZE_MAX + 1.0), 0);
    const size_t word_len = (size_t)element_count(args[5]);
    uint8_t *word = mxCalloc(word_len + 1, sizeof(*word));
    for (size_t i = 0; i < word_len; ++i) {
        word[i] = (uint8_t)input_integer(args[5], i, 256.0, 0);
    }
    const size_t erasures_len = (size_t)element_count(args[6]);
    size_t *erasures = mxCalloc(erasures_len + 1, sizeof(*erasures));
    for (size_t i = 0; i < erasures_len; ++i) {
        erasures[i] = (size_t)input_integer(args[6], i, ((double)SIZE_MAX + 1.0), 0);
    }
    static uint8_t out[65536];
    memset(out, 0, sizeof(out));
    static uint16_t scratch[524296];
    memset(scratch, 0, sizeof(scratch));
    size_t out_errors = {0};
    const int32_t status = rm_finitefieldscodes_rs2m_decode_bytes(m, polynomial, n, k, first_root, word, word_len, erasures, erasures_len, out, 65536, scratch, 524296, &out_errors, detail);
    mxFree(word);
    mxFree(erasures);
    if (status != 0) {
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    const char *fields[] = {"out", "errors"};
    mxArray *result = mxCreateStructMatrix(1, 1, 2, fields);
    mxSetFieldByNumber(result, 0, 0, column(out, n, mxUINT8_CLASS, sizeof(*out)));
    mxSetFieldByNumber(result, 0, 1, scalar(&out_errors, mxUINT64_CLASS));
    return result;
}
static mxArray *call_poly_add(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    check_scalar(args[0]);
    const uint32_t field = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    const size_t a_len = (size_t)element_count(args[1]);
    uint32_t *a = mxCalloc(a_len + 1, sizeof(*a));
    for (size_t i = 0; i < a_len; ++i) {
        a[i] = (uint32_t)input_integer(args[1], i, 4294967296.0, 0);
    }
    const size_t b_len = (size_t)element_count(args[2]);
    uint32_t *b = mxCalloc(b_len + 1, sizeof(*b));
    for (size_t i = 0; i < b_len; ++i) {
        b[i] = (uint32_t)input_integer(args[2], i, 4294967296.0, 0);
    }
    uint32_t out[65] = {0};
    size_t out_len = {0};
    const int32_t status = rm_finitefieldscodes_poly_add(field, a, a_len, b, b_len, out, 65, &out_len, detail);
    mxFree(a);
    mxFree(b);
    if (status != 0) {
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    return column(out, out_len, mxUINT32_CLASS, sizeof(*out));
}
static mxArray *call_poly_sub(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    check_scalar(args[0]);
    const uint32_t field = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    const size_t a_len = (size_t)element_count(args[1]);
    uint32_t *a = mxCalloc(a_len + 1, sizeof(*a));
    for (size_t i = 0; i < a_len; ++i) {
        a[i] = (uint32_t)input_integer(args[1], i, 4294967296.0, 0);
    }
    const size_t b_len = (size_t)element_count(args[2]);
    uint32_t *b = mxCalloc(b_len + 1, sizeof(*b));
    for (size_t i = 0; i < b_len; ++i) {
        b[i] = (uint32_t)input_integer(args[2], i, 4294967296.0, 0);
    }
    uint32_t out[65] = {0};
    size_t out_len = {0};
    const int32_t status = rm_finitefieldscodes_poly_sub(field, a, a_len, b, b_len, out, 65, &out_len, detail);
    mxFree(a);
    mxFree(b);
    if (status != 0) {
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    return column(out, out_len, mxUINT32_CLASS, sizeof(*out));
}
static mxArray *call_poly_mul(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    check_scalar(args[0]);
    const uint32_t field = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    const size_t a_len = (size_t)element_count(args[1]);
    uint32_t *a = mxCalloc(a_len + 1, sizeof(*a));
    for (size_t i = 0; i < a_len; ++i) {
        a[i] = (uint32_t)input_integer(args[1], i, 4294967296.0, 0);
    }
    const size_t b_len = (size_t)element_count(args[2]);
    uint32_t *b = mxCalloc(b_len + 1, sizeof(*b));
    for (size_t i = 0; i < b_len; ++i) {
        b[i] = (uint32_t)input_integer(args[2], i, 4294967296.0, 0);
    }
    uint32_t out[129] = {0};
    size_t out_len = {0};
    const int32_t status = rm_finitefieldscodes_poly_mul(field, a, a_len, b, b_len, out, 129, &out_len, detail);
    mxFree(a);
    mxFree(b);
    if (status != 0) {
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    return column(out, out_len, mxUINT32_CLASS, sizeof(*out));
}
static mxArray *call_poly_rem(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    check_scalar(args[0]);
    const uint32_t field = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    const size_t a_len = (size_t)element_count(args[1]);
    uint32_t *a = mxCalloc(a_len + 1, sizeof(*a));
    for (size_t i = 0; i < a_len; ++i) {
        a[i] = (uint32_t)input_integer(args[1], i, 4294967296.0, 0);
    }
    const size_t b_len = (size_t)element_count(args[2]);
    uint32_t *b = mxCalloc(b_len + 1, sizeof(*b));
    for (size_t i = 0; i < b_len; ++i) {
        b[i] = (uint32_t)input_integer(args[2], i, 4294967296.0, 0);
    }
    uint32_t out[65] = {0};
    size_t out_len = {0};
    const int32_t status = rm_finitefieldscodes_poly_rem(field, a, a_len, b, b_len, out, 65, &out_len, detail);
    mxFree(a);
    mxFree(b);
    if (status != 0) {
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    return column(out, out_len, mxUINT32_CLASS, sizeof(*out));
}
static mxArray *call_poly_gcd(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    check_scalar(args[0]);
    const uint32_t field = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    const size_t a_len = (size_t)element_count(args[1]);
    uint32_t *a = mxCalloc(a_len + 1, sizeof(*a));
    for (size_t i = 0; i < a_len; ++i) {
        a[i] = (uint32_t)input_integer(args[1], i, 4294967296.0, 0);
    }
    const size_t b_len = (size_t)element_count(args[2]);
    uint32_t *b = mxCalloc(b_len + 1, sizeof(*b));
    for (size_t i = 0; i < b_len; ++i) {
        b[i] = (uint32_t)input_integer(args[2], i, 4294967296.0, 0);
    }
    uint32_t out[65] = {0};
    size_t out_len = {0};
    const int32_t status = rm_finitefieldscodes_poly_gcd(field, a, a_len, b, b_len, out, 65, &out_len, detail);
    mxFree(a);
    mxFree(b);
    if (status != 0) {
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    return column(out, out_len, mxUINT32_CLASS, sizeof(*out));
}
static mxArray *call_poly_monic(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    check_scalar(args[0]);
    const uint32_t field = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    const size_t a_len = (size_t)element_count(args[1]);
    uint32_t *a = mxCalloc(a_len + 1, sizeof(*a));
    for (size_t i = 0; i < a_len; ++i) {
        a[i] = (uint32_t)input_integer(args[1], i, 4294967296.0, 0);
    }
    uint32_t out[65] = {0};
    size_t out_len = {0};
    const int32_t status = rm_finitefieldscodes_poly_monic(field, a, a_len, out, 65, &out_len, detail);
    mxFree(a);
    if (status != 0) {
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    return column(out, out_len, mxUINT32_CLASS, sizeof(*out));
}
static mxArray *call_poly_derivative(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    check_scalar(args[0]);
    const uint32_t field = (uint32_t)input_integer(args[0], 0, 4294967296.0, 0);
    const size_t a_len = (size_t)element_count(args[1]);
    uint32_t *a = mxCalloc(a_len + 1, sizeof(*a));
    for (size_t i = 0; i < a_len; ++i) {
        a[i] = (uint32_t)input_integer(args[1], i, 4294967296.0, 0);
    }
    uint32_t out[65] = {0};
    size_t out_len = {0};
    const int32_t status = rm_finitefieldscodes_poly_derivative(field, a, a_len, out, 65, &out_len, detail);
    mxFree(a);
    if (status != 0) {
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    return column(out, out_len, mxUINT32_CLASS, sizeof(*out));
}
static mxArray *call_singleton_bound(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    const mwSize count = element_count(args[0]);
    const char *fields[] = {"lo", "hi"};
    mxArray *result = mxCreateStructArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), 2, fields);
    for (mwIndex index = 0; index < count; ++index) {
        RmFinitefieldscodesU128 out;
        const uint32_t q = (uint32_t)input_integer(args[0], (size_t)index, 4294967296.0, 0);
        const uint32_t n = (uint32_t)input_integer(args[1], (size_t)index, 4294967296.0, 0);
        const uint32_t d = (uint32_t)input_integer(args[2], (size_t)index, 4294967296.0, 0);
        if (rm_finitefieldscodes_singleton_bound(q, n, d, &out, detail) != 0) {
            mxDestroyArray(result);
            return mxCreateDoubleMatrix(0, 0, mxREAL);
        }
        mxSetFieldByNumber(result, index, 0, scalar(&out.lo, mxUINT64_CLASS));
        mxSetFieldByNumber(result, index, 1, scalar(&out.hi, mxUINT64_CLASS));
    }
    return result;
}
static mxArray *call_hamming_bound(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    const mwSize count = element_count(args[0]);
    const char *fields[] = {"lo", "hi"};
    mxArray *result = mxCreateStructArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), 2, fields);
    for (mwIndex index = 0; index < count; ++index) {
        RmFinitefieldscodesU128 out;
        const uint32_t q = (uint32_t)input_integer(args[0], (size_t)index, 4294967296.0, 0);
        const uint32_t n = (uint32_t)input_integer(args[1], (size_t)index, 4294967296.0, 0);
        const uint32_t d = (uint32_t)input_integer(args[2], (size_t)index, 4294967296.0, 0);
        if (rm_finitefieldscodes_hamming_bound(q, n, d, &out, detail) != 0) {
            mxDestroyArray(result);
            return mxCreateDoubleMatrix(0, 0, mxREAL);
        }
        mxSetFieldByNumber(result, index, 0, scalar(&out.lo, mxUINT64_CLASS));
        mxSetFieldByNumber(result, index, 1, scalar(&out.hi, mxUINT64_CLASS));
    }
    return result;
}
static mxArray *call_gilbert_varshamov_bound(const mxArray **args, RmFinitefieldscodesErrorDetail *detail) {
    const mwSize count = element_count(args[0]);
    const char *fields[] = {"lo", "hi"};
    mxArray *result = mxCreateStructArray(mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0]), 2, fields);
    for (mwIndex index = 0; index < count; ++index) {
        RmFinitefieldscodesU128 out;
        const uint32_t q = (uint32_t)input_integer(args[0], (size_t)index, 4294967296.0, 0);
        const uint32_t n = (uint32_t)input_integer(args[1], (size_t)index, 4294967296.0, 0);
        const uint32_t d = (uint32_t)input_integer(args[2], (size_t)index, 4294967296.0, 0);
        if (rm_finitefieldscodes_gilbert_varshamov_bound(q, n, d, &out, detail) != 0) {
            mxDestroyArray(result);
            return mxCreateDoubleMatrix(0, 0, mxREAL);
        }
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
    {"ntt", 3, 1, call_ntt},
    {"intt", 3, 1, call_intt},
    {"convolve_mod", 3, 1, call_convolve_mod},
    {"ntt_root", 2, 0, call_ntt_root},
    {"convolve_cyclic_mod", 3, 1, call_convolve_cyclic_mod},
    {"gf2m_add", 4, 0, call_gf2m_add},
    {"gf2m_mul", 4, 0, call_gf2m_mul},
    {"gf2m_pow", 4, 0, call_gf2m_pow},
    {"gf2m_inv", 3, 0, call_gf2m_inv},
    {"gf2m_fill_tables", 2, 1, call_gf2m_fill_tables},
    {"gf2m_mul_tables", 6, 1, call_gf2m_mul_tables},
    {"rs2m_generator", 4, 1, call_rs2m_generator},
    {"rs2m_encode", 6, 1, call_rs2m_encode},
    {"rs2m_syndromes", 6, 1, call_rs2m_syndromes},
    {"rs2m_decode", 7, 1, call_rs2m_decode},
    {"rs2m_encode_bytes", 6, 1, call_rs2m_encode_bytes},
    {"rs2m_syndromes_bytes", 6, 1, call_rs2m_syndromes_bytes},
    {"rs2m_decode_bytes", 7, 1, call_rs2m_decode_bytes},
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
