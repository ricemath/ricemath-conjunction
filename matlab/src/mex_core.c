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
/* One draw sequence yields one result, with integer count fields. */
static mxArray *monte_result(uint64_t hits, uint64_t samples, double pc, double lo, double hi,
                             bool single)
{
    const char *names[] = {"hits", "samples", "pc", "lo", "hi"};
    const double probabilities[] = {pc, lo, hi};
    mxArray *result = mxCreateStructMatrix(1, 1, 5, names);
    mxSetField(result, 0, "hits", integer_detail(hits));
    mxSetField(result, 0, "samples", integer_detail(samples));
    for (int i = 0; i < 3; ++i) {
        mxArray *field = mxCreateNumericMatrix(1, 1, single ? mxSINGLE_CLASS : mxDOUBLE_CLASS, mxREAL);
        store(field, 0, probabilities[i]);
        mxSetFieldByNumber(result, 0, i + 2, field);
    }
    return result;
}
static mxArray *monte_call(int nrhs, const mxArray *args[], mxArray **error)
{
    if (nrhs != 6) { invalid("Expected relative, covariance, r, normals and alpha"); }
    const size_t counts[] = {6, 36, 1, mxGetNumberOfElements(args[4]), 1};
    for (int i = 1; i < 6; ++i) {
        if ((!mxIsDouble(args[i]) && !mxIsSingle(args[i])) || mxIsComplex(args[i]) ||
            mxIsSparse(args[i]) || mxGetClassID(args[i]) != mxGetClassID(args[1]) ||
            mxGetNumberOfElements(args[i]) != counts[i - 1]) { invalid("Wrong Monte Carlo input shape"); }
    }
    const uint64_t n = (uint64_t)counts[3];
    rm_conjunction_error_detail detail = {0};
    int32_t code;
    mxArray *result;
    if (mxIsSingle(args[1])) {
        const float *state = (const float *)mxGetData(args[1]);
        const float dummy = 0;
        rm_conjunction_state_f32 relative = {{state[0], state[1], state[2]}, {state[3], state[4], state[5]}};
        rm_conjunction_monte_carlo_f32 out = {0};
        code = rm_conjunction_pc_monte_carlo_f32(&relative, (const float *)mxGetData(args[2]),
            (float)mxGetScalar(args[3]), n == 0 ? &dummy : (const float *)mxGetData(args[4]), n,
            (float)mxGetScalar(args[5]), &out, &detail);
        result = monte_result(out.hits, out.samples, (double)out.pc, (double)out.lo, (double)out.hi, true);
    } else {
        const double *state = mxGetPr(args[1]);
        const double dummy = 0;
        rm_conjunction_state relative = {{state[0], state[1], state[2]}, {state[3], state[4], state[5]}};
        rm_conjunction_monte_carlo out = {0};
        code = rm_conjunction_pc_monte_carlo(&relative, mxGetPr(args[2]), mxGetScalar(args[3]),
            n == 0 ? &dummy : mxGetPr(args[4]), n, mxGetScalar(args[5]), &out, &detail);
        result = monte_result(out.hits, out.samples, out.pc, out.lo, out.hi, false);
    }
    if (code != 0) {
        mxDestroyArray(result);
        *error = error_detail(&detail);
        return mxCreateDoubleMatrix(0, 0, mxREAL);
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
    if (strcmp(name, "pc_monte_carlo") == 0) {
        mxArray *error = NULL;
        plhs[0] = monte_call(nrhs, prhs, &error);
        if (nlhs > 1) { plhs[1] = error != NULL ? error : mxCreateDoubleMatrix(0, 0, mxREAL); }
        else if (error != NULL) { mxDestroyArray(error); }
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
