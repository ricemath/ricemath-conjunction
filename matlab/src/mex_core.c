/* Stateless MEX dispatch; generated adapters retain C argument order. */
#include <mex.h>
#include <stdbool.h>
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
static mxArray *integer_detail(uint64_t value)
{
    mxArray *result = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
    *((uint64_t *)mxGetData(result)) = value;
    return result;
}
static mxArray *error_detail(const rm_conjunction_error_detail *detail)
{
    const char *names[] = {"status", "kind_name", "code", "set", "field", "reason"};
    mxArray *result = mxCreateStructMatrix(1, 1, 6, names);
    mxSetField(result, 0, "status", mxCreateDoubleScalar((double)detail->code));
    mxSetField(result, 0, "kind_name", mxCreateString(rm_conjunction_error_kind_name(detail->code)));
    mxSetField(result, 0, "code", mxCreateDoubleScalar((double)detail->code));
    mxSetField(result, 0, "set", mxCreateDoubleScalar((double)detail->set));
    mxSetField(result, 0, "field", mxCreateString(detail->field));
    mxSetField(result, 0, "reason", mxCreateString(detail->reason));
    const char *numeric[] = {"expected", "found", "index", "expected_value", "found_value"};
    const uint64_t integers[] = {detail->expected, detail->found, detail->index};
    const double values[] = {detail->expected_value, detail->found_value};
    for (uint32_t i = 0; i < 5; ++i) {
        if ((detail->set & (UINT32_C(1) << i)) == 0) { continue; }
        const int field = mxAddField(result, numeric[i]);
        mxSetFieldByNumber(result, 0, field, i < 3 ? integer_detail(integers[i]) :
                           mxCreateDoubleScalar(values[i - 3]));
    }
    return result;
}
static void store_output(const Binding *binding, mxArray *fields[], size_t item,
                         const double *output)
{
    size_t offset = 0;
    for (int field = 0; field < binding->fields; ++field) {
        for (mwSize part = 0; part < binding->lengths[field]; ++part) {
            const size_t at = item * (size_t)binding->lengths[field] + (size_t)part;
            store(fields[field], at, output[offset]);
            ++offset;
        }
    }
}
static mxArray *evaluate(const Binding *binding, const mxArray *args[], mxArray **error)
{
    const bool single = mxIsSingle(args[0]);
    const size_t count = mxGetNumberOfElements(args[0]);
    mxArray *fields[9] = {NULL};
    const char *names[9];
    (void)memcpy((void *)names, (const void *)binding->names, sizeof(names));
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
            *error = error_detail(&detail);
            if (binding->structured) { mxDestroyArray(result); }
            else { mxDestroyArray(fields[0]); }
            return mxCreateDoubleMatrix(0, 0, mxREAL);
        }
        store_output(binding, fields, item, output);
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
static mxArray *function_names(void)
{
    mxArray *result = mxCreateCellMatrix(sizeof(bindings) / sizeof(bindings[0]), 1);
    for (size_t i = 0; i < sizeof(bindings) / sizeof(bindings[0]); ++i) {
        mxSetCell(result, (mwIndex)i, mxCreateString(bindings[i].name));
    }
    return result;
}
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char name[96];
    if (nlhs > 2 || nrhs < 1 || !mxIsChar(prhs[0]) ||
        mxGetString(prhs[0], name, sizeof(name)) != 0) { invalid("Expected a function name"); }
    if (strcmp(name, "version") == 0 || strcmp(name, "functions") == 0) {
        if (nrhs != 1) { invalid("Command takes no arguments"); }
        if (strcmp(name, "version") == 0) { plhs[0] = mxCreateString(rm_conjunction_version()); }
        else { plhs[0] = function_names(); }
        return;
    }
    for (size_t i = 0; i < sizeof(bindings) / sizeof(bindings[0]); ++i) {
        const Binding *binding = &bindings[i];
        if (strcmp(name, binding->name) != 0) { continue; }
        validate(binding, nrhs, prhs);
        mxArray *error = NULL;
        plhs[0] = evaluate(binding, prhs + 1, &error);
        if (nlhs > 1) { plhs[1] = error != NULL ? error : mxCreateDoubleMatrix(0, 0, mxREAL); }
        else if (error != NULL) { mxDestroyArray(error); }
        return;
    }
    invalid("Unknown function name");
}
