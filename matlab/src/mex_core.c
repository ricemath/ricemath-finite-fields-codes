/* MEX boundary; generated functions call the C library without formulas. */
#include <math.h>
#include <stdio.h>
#include <string.h>
#include "mex.h"
#include "ricemath_finitefieldscodes.h"
typedef struct {
    const char *name;
    int count;
    int slices;
    mxArray *(*call)(const mxArray **args);
} Entry;
static mwSize element_count(const mxArray *arg)
{
    const size_t count = mxGetNumberOfElements(arg);
    if (count > (size_t)PTRDIFF_MAX) {
        mexErrMsgIdAndTxt("ricemath:finitefieldscodes:invalid_input", "Array is too large");
    }
    return (mwSize)count;
}
static void check(int32_t code, const RmFinitefieldscodesErrorDetail *detail)
{
    if (code != 0) {
        char identifier[100];
        (void)snprintf(identifier, sizeof(identifier), "ricemath:finitefieldscodes:%s",
                       rm_finitefieldscodes_error_kind_name(code));
        mexErrMsgIdAndTxt(identifier, "%s: %s", detail->field, detail->reason);
    }
}
static double integer(const mxArray *arg, mwIndex index, double limit)
{
    const double value = mxGetPr(arg)[index];
    if (!isfinite(value) || value < 0.0 || value >= limit || floor(value) != value) {
        mexErrMsgIdAndTxt("ricemath:finitefieldscodes:invalid_input",
                          "Expected a finite nonnegative integer within the C argument range");
    }
    return value;
}
static mxArray *scalar(const void *value, mxClassID kind)
{
    mxArray *result = mxCreateNumericMatrix(1, 1, kind, mxREAL);
    memcpy(mxGetData(result), value, mxGetElementSize(result));
    return result;
}
static double input_integer(const mxArray *arg, size_t index, double limit, int signed_input)
{
    const double value = mxIsUint64(arg) ? (double)((const uint64_t *)mxGetData(arg))[index]
                                        : mxGetPr(arg)[index];
    if (!isfinite(value) || value < (signed_input ? -2147483648.0 : 0.0) ||
        value >= limit || floor(value) != value) {
        mexErrMsgIdAndTxt("ricemath:finitefieldscodes:invalid_input", "Integer out of range");
    }
    return value;
}
static void check_scalar(const mxArray *arg)
{
    if (element_count(arg) != 1) {
        mexErrMsgIdAndTxt("ricemath:finitefieldscodes:invalid_input", "Expected a scalar");
    }
}
static uint64_t input_word(const mxArray *arg, size_t index)
{
    if (mxIsUint64(arg)) {
        return ((const uint64_t *)mxGetData(arg))[index];
    }
    return (uint64_t)input_integer(arg, index, 18446744073709551616.0, 0);
}
static mxArray *column(const void *data, size_t count, mxClassID kind, size_t width)
{
    mxArray *result = mxCreateNumericMatrix((mwSize)count, 1, kind, mxREAL);
    if (count != 0) {
        memcpy(mxGetData(result), data, count * width);
    }
    return result;
}
static mxArray *factors(RmFinitefieldscodesFactor *data, size_t count)
{
    const char *fields[] = {"multiplicity", "len", "coeffs"};
    mxArray *result = mxCreateStructMatrix((mwSize)count, 1, 3, fields);
    for (size_t i = 0; i < count; ++i) {
        mxSetFieldByNumber(result, (mwIndex)i, 0, scalar(&data[i].multiplicity, mxUINT32_CLASS));
        mxSetFieldByNumber(result, (mwIndex)i, 1, scalar(&data[i].len, mxUINT64_CLASS));
        mxSetFieldByNumber(result, (mwIndex)i, 2,
                           column(data[i].coeffs, data[i].len, mxUINT32_CLASS, sizeof(uint32_t)));
    }
    mxFree(data);
    return result;
}
#include "ricemath_finitefieldscodes_mex_table.h"
static mxArray *functions(void)
{
    const size_t count = sizeof(entries) / sizeof(entries[0]);
    mxArray *result = mxCreateCellMatrix((mwSize)count + 1, 1);
    for (size_t index = 0; index < count; ++index) {
        mxSetCell(result, (mwIndex)index, mxCreateString(entries[index].name));
    }
    mxSetCell(result, (mwIndex)count, mxCreateString("version"));
    return result;
}
static void validate(const Entry *entry, int nrhs, const mxArray **prhs)
{
    if (nrhs != entry->count + 1) {
        mexErrMsgIdAndTxt("ricemath:finitefieldscodes:invalid_input", "Wrong argument count");
    }
    for (int index = 1; index < nrhs; ++index) {
        const mxArray *arg = prhs[index];
        if (entry->slices) {
            if ((!mxIsDouble(arg) && !mxIsUint64(arg)) || mxIsComplex(arg) || mxIsSparse(arg) ||
                mxGetNumberOfDimensions(arg) != 2 ||
                (mxGetM(arg) > 1 && mxGetN(arg) > 1)) {
                mexErrMsgIdAndTxt("ricemath:finitefieldscodes:invalid_input", "Expected a real vector");
            }
            continue;
        }
        if (!mxIsDouble(arg) || mxIsComplex(arg) || mxIsSparse(arg) ||
            mxGetNumberOfDimensions(arg) != mxGetNumberOfDimensions(prhs[1]) ||
            memcmp(mxGetDimensions(arg), mxGetDimensions(prhs[1]),
                   (size_t)mxGetNumberOfDimensions(arg) * sizeof(mwSize)) != 0) {
            mexErrMsgIdAndTxt("ricemath:finitefieldscodes:invalid_input",
                              "Expected full real double arrays with matching shapes");
        }
    }
}
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char name[128];
    if (nlhs > 1 || nrhs < 1 || !mxIsChar(prhs[0]) ||
        mxGetString(prhs[0], name, sizeof(name)) != 0) {
        mexErrMsgIdAndTxt("ricemath:finitefieldscodes:invalid_input", "Expected a function name");
    }
    if (nrhs == 1 && strcmp(name, "version") == 0) {
        plhs[0] = mxCreateString(rm_finitefieldscodes_version());
        return;
    }
    if (nrhs == 1 && strcmp(name, "functions") == 0) {
        plhs[0] = functions();
        return;
    }
    for (size_t index = 0; index < sizeof(entries) / sizeof(entries[0]); ++index) {
        if (strcmp(name, entries[index].name) == 0) {
            validate(&entries[index], nrhs, prhs);
            plhs[0] = entries[index].call(prhs + 1);
            return;
        }
    }
    mexErrMsgIdAndTxt("ricemath:finitefieldscodes:invalid_input", "Unknown function: %s", name);
}
