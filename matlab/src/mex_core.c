/* Scalar MEX boundary; generated functions call the C library without formulas. */
#include <math.h>
#include <stdio.h>
#include <string.h>
#include "mex.h"
#include "ricemath_finitefieldscodes.h"
typedef struct {
    const char *name;
    int count;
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
