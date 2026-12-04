/* Stateless MEX dispatch; generated adapters retain C argument order. */
#include <mex.h>
#include <stdbool.h>
#include <stdio.h>
#include <string.h>
#include "ricemath_conjunction.h"
typedef int32_t (*Adapter)(const double *, double *, rm_conjunction_error_detail *);
typedef struct {
    const char *name;
    size_t inputs;
    Adapter f64, f32;
    const char *names[9];
    mwSize lengths[9];
    int fields;
    bool structured;
} Binding;
#include "ricemath_conjunction_mex_table.h"
static void invalid(const char *reason)
{ mexErrMsgIdAndTxt("ricemath:conjunction:invalid_input", "%s", reason); }
static mxArray *new_field(const mxArray *input, mwSize length)
{
    const mwSize dimensions = mxGetNumberOfDimensions(input);
    const mwSize *shape = mxGetDimensions(input);
    mwSize *expanded = mxCalloc((size_t)dimensions + 1, sizeof(*expanded));
    expanded[0] = length;
    for (mwSize dim = 0; dim < dimensions; ++dim) { expanded[dim + 1] = shape[dim]; }
    mxArray *field = mxCreateNumericArray(dimensions + (length > 1 ? 1 : 0),
        length > 1 ? expanded : shape, mxGetClassID(input), mxREAL);
    mxFree(expanded);
    return field;
}
static void store(mxArray *field, size_t at, double value)
{
    if (mxIsSingle(field)) { ((float *)mxGetData(field))[at] = (float)value; }
    else { ((double *)mxGetData(field))[at] = value; }
}
static mxArray *evaluate(const Binding *binding, const mxArray *args[])
{
    const bool single = mxIsSingle(args[0]);
    const size_t count = mxGetNumberOfElements(args[0]);
    mxArray *fields[9] = {NULL};
    const char *names[9];
    for (int field = 0; field < binding->fields; ++field) { names[field] = binding->names[field]; }
    mxArray *result = binding->structured ?
        mxCreateStructMatrix(1, 1, binding->fields, names) : NULL;
    for (int field = 0; field < binding->fields; ++field) {
        fields[field] = new_field(args[0], binding->lengths[field]);
        if (binding->structured) { mxSetFieldByNumber(result, 0, field, fields[field]); }
    }
    for (size_t item = 0; item < count; ++item) {
        double input[32] = {0};
        double output[9] = {0};
        rm_conjunction_error_detail detail = {0};
        for (size_t arg = 0; arg < binding->inputs; ++arg) {
            input[arg] = single ? (double)((const float *)mxGetData(args[arg]))[item] :
                ((const double *)mxGetData(args[arg]))[item];
        }
        const int32_t code = (single ? binding->f32 : binding->f64)(input, output, &detail);
        if (code != 0) {
            char identifier[96];
            (void)snprintf(identifier, sizeof(identifier), "ricemath:conjunction:%s",
                           rm_conjunction_error_kind_name(code));
            mexErrMsgIdAndTxt(identifier, "%s: %s", detail.field, detail.reason);
        }
        size_t offset = 0;
        for (int field = 0; field < binding->fields; ++field) {
            for (mwSize part = 0; part < binding->lengths[field]; ++part) {
                const size_t at = item * (size_t)binding->lengths[field] + (size_t)part;
                store(fields[field], at, output[offset]);
                ++offset;
            }
        }
    }
    return binding->structured ? result : fields[0];
}
static void validate(const Binding *binding, int nrhs, const mxArray *prhs[])
{
    if ((size_t)nrhs != binding->inputs + 1) { invalid("Wrong input count"); }
    for (int arg = 1; arg < nrhs; ++arg) {
        if ((!mxIsDouble(prhs[arg]) && !mxIsSingle(prhs[arg])) || mxIsComplex(prhs[arg]) ||
            mxIsSparse(prhs[arg]) || mxGetClassID(prhs[arg]) != mxGetClassID(prhs[1]) ||
            mxGetNumberOfDimensions(prhs[arg]) != mxGetNumberOfDimensions(prhs[1]) ||
            memcmp(mxGetDimensions(prhs[arg]), mxGetDimensions(prhs[1]),
                   (size_t)mxGetNumberOfDimensions(prhs[1]) * sizeof(mwSize)) != 0) {
            invalid("Expected matching full real arrays");
        }
    }
}
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char name[96];
    if (nlhs > 1 || nrhs < 1 || !mxIsChar(prhs[0]) ||
        mxGetString(prhs[0], name, sizeof(name)) != 0) { invalid("Expected a function name"); }
    if (strcmp(name, "version") == 0 || strcmp(name, "functions") == 0) {
        if (nrhs != 1) { invalid("Command takes no arguments"); }
        if (strcmp(name, "version") == 0) { plhs[0] = mxCreateString(rm_conjunction_version()); }
        else {
            plhs[0] = mxCreateCellMatrix(sizeof(bindings) / sizeof(bindings[0]), 1);
            for (size_t i = 0; i < sizeof(bindings) / sizeof(bindings[0]); ++i) {
                mxSetCell(plhs[0], (mwIndex)i, mxCreateString(bindings[i].name));
            }
        }
        return;
    }
    for (size_t i = 0; i < sizeof(bindings) / sizeof(bindings[0]); ++i) {
        const Binding *binding = &bindings[i];
        if (strcmp(name, binding->name) != 0) { continue; }
        validate(binding, nrhs, prhs);
        plhs[0] = evaluate(binding, prhs + 1);
        return;
    }
    invalid("Unknown function name");
}
