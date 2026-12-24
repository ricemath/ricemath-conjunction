/* .Call wrappers of the ricemath conjunction C library (capi/include/ricemath_conjunction.h). */
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <string.h>
#include "ricemath_conjunction.h"
#include "ricemath_conjunction_uncertain.h"

#define N_FUNCTIONS 31

/* Flat input length and flat result length of each function, in the order of the R function names. */
static const int N_IN[N_FUNCTIONS] = {12, 12, 6, 12, 12, 24, 3, 5, 6, 2, 2, 6, 6, 6, 6,
                                      4, 3, 6, 6, 6, 7, 7, 1, 1, 1, 9, 9, 24, 12, 12, 44};
static const int N_OUT[N_FUNCTIONS] = {3, 9, 9, 6, 6, 5, 3, 1, 1, 1, 1, 1, 1, 1, 2,
                                       1, 1, 2, 2, 2, 1, 2, 1, 1, 1, 2, 1, 5, 6, 3, 5};

#define T double
#define SUF
#define DISPATCH dispatch_f64
#include "dispatch.inc"
#undef T
#undef SUF
#undef DISPATCH

#define T float
#define SUF _f32
#define DISPATCH dispatch_f32
#include "dispatch.inc"
#undef T
#undef SUF
#undef DISPATCH

#define N_U_FUNCTIONS 18
/* Flat measured input count and measured output count of each measured function. */
static const int N_U_IN[N_U_FUNCTIONS] = {3, 6, 6, 6, 6, 6, 7, 7, 6, 6, 6, 2, 2, 1, 1, 1, 4, 3};
static const int N_U_OUT[N_U_FUNCTIONS] = {3, 1, 2, 2, 2, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1};

#define T double
#define SUF
#define DISPATCH_U dispatch_u_f64
#include "uncertain.inc"
#undef T
#undef SUF
#undef DISPATCH_U

#define T float
#define SUF _f32
#define DISPATCH_U dispatch_u_f32
#include "uncertain.inc"
#undef T
#undef SUF
#undef DISPATCH_U

/* call_u_c(function, values, std_devs, single): the status, then value, std_dev and note of each
 * output, with the same list as call_c. The standard deviations are checked in the C library. */
static SEXP call_u_c(SEXP fn_s, SEXP val_s, SEXP sd_s, SEXP single_s) {
  if (TYPEOF(fn_s) != INTSXP || XLENGTH(fn_s) != 1 || TYPEOF(val_s) != REALSXP ||
      TYPEOF(sd_s) != REALSXP || TYPEOF(single_s) != LGLSXP || XLENGTH(single_s) != 1) {
    Rf_error("bad arguments");
  }
  const int fn = INTEGER(fn_s)[0];
  if (fn < 0 || fn >= N_U_FUNCTIONS) Rf_error("unknown function number %d", fn);
  if (XLENGTH(val_s) != N_U_IN[fn] || XLENGTH(sd_s) != N_U_IN[fn]) {
    Rf_error("expected %d numbers, got %d", N_U_IN[fn], (int)XLENGTH(val_s));
  }
  rm_conjunction_error_detail d;
  memset(&d, 0, sizeof d);
  double values[9];
  memset(values, 0, sizeof values);
  int32_t st;
  const int n = N_U_IN[fn];
  if (LOGICAL(single_s)[0] == 1) {
    rm_measured_f32 b[7];
    rm_measured_out_f32 o[3];
    memset(o, 0, sizeof o);
    for (int i = 0; i < n; i++) {
      b[i].value = (float)REAL(val_s)[i];
      b[i].std_dev = (float)REAL(sd_s)[i];
    }
    st = dispatch_u_f32(fn, b, o, &d);
    for (int i = 0; i < N_U_OUT[fn]; i++) {
      values[3 * i] = (double)o[i].value;
      values[3 * i + 1] = (double)o[i].std_dev;
      values[3 * i + 2] = (double)o[i].note;
    }
  } else {
    rm_measured b[7];
    rm_measured_out o[3];
    memset(o, 0, sizeof o);
    for (int i = 0; i < n; i++) {
      b[i].value = REAL(val_s)[i];
      b[i].std_dev = REAL(sd_s)[i];
    }
    st = dispatch_u_f64(fn, b, o, &d);
    for (int i = 0; i < N_U_OUT[fn]; i++) {
      values[3 * i] = o[i].value;
      values[3 * i + 1] = o[i].std_dev;
      values[3 * i + 2] = (double)o[i].note;
    }
  }
  const int ok = st == RM_CONJUNCTION_OK;
  SEXP res = PROTECT(Rf_allocVector(VECSXP, 5));
  SEXP names = PROTECT(Rf_allocVector(STRSXP, 5));
  const char *nm[5] = {"status", "values", "field", "reason", "kind"};
  for (int i = 0; i < 5; i++) SET_STRING_ELT(names, i, Rf_mkChar(nm[i]));
  Rf_setAttrib(res, R_NamesSymbol, names);
  SET_VECTOR_ELT(res, 0, Rf_ScalarInteger((int)st));
  const int count = 3 * N_U_OUT[fn];
  SEXP vals = PROTECT(Rf_allocVector(REALSXP, ok ? count : 0));
  for (int i = 0; ok && i < count; i++) REAL(vals)[i] = values[i];
  SET_VECTOR_ELT(res, 1, vals);
  char field[sizeof d.field + 1], reason[sizeof d.reason + 1];
  memcpy(field, d.field, sizeof d.field);
  field[sizeof d.field] = 0;
  memcpy(reason, d.reason, sizeof d.reason);
  reason[sizeof d.reason] = 0;
  SET_VECTOR_ELT(res, 2, Rf_mkString(field));
  SET_VECTOR_ELT(res, 3, Rf_mkString(reason));
  const char *kind = rm_conjunction_error_kind_name((int32_t)st);
  SET_VECTOR_ELT(res, 4, Rf_mkString(kind ? kind : ""));
  UNPROTECT(3);
  return res;
}

/* ricemath_call_c(function, inputs, single): the status, the values, the field and the reason. */
static SEXP call_c(SEXP fn_s, SEXP in_s, SEXP single_s) {
  if (TYPEOF(fn_s) != INTSXP || XLENGTH(fn_s) != 1 || TYPEOF(in_s) != REALSXP ||
      TYPEOF(single_s) != LGLSXP || XLENGTH(single_s) != 1) {
    Rf_error("bad arguments");
  }
  const int fn = INTEGER(fn_s)[0];
  if (fn < 0 || fn >= N_FUNCTIONS) {
    Rf_error("unknown function number %d", fn);
  }
  if (fn == 30 ? XLENGTH(in_s) < 44 : XLENGTH(in_s) != N_IN[fn]) {
    Rf_error("expected %d numbers, got %d", N_IN[fn], (int)XLENGTH(in_s));
  }
  const size_t length = (size_t)XLENGTH(in_s);
  const int single = LOGICAL(single_s)[0] == 1;
  const double *in = REAL(in_s);
  rm_conjunction_error_detail d;
  memset(&d, 0, sizeof d);
  double values[24];
  memset(values, 0, sizeof values);
  int32_t st;
  if (single) {
    float *b = (float *)R_alloc(length + 1, sizeof(float));
    float o[9];
    memset(o, 0, sizeof o);
    for (size_t i = 0; i < length; i++) b[i] = (float)in[i];
    st = dispatch_f32(fn, b, length, o, &d);
    for (int i = 0; i < N_OUT[fn]; i++) values[i] = (double)o[i];
  } else {
    const double *b = in;
    st = dispatch_f64(fn, b, length, values, &d);
  }
  const int ok = st == RM_CONJUNCTION_OK;
  SEXP res = PROTECT(Rf_allocVector(VECSXP, 5));
  SEXP names = PROTECT(Rf_allocVector(STRSXP, 5));
  const char *nm[5] = {"status", "values", "field", "reason", "kind"};
  for (int i = 0; i < 5; i++) SET_STRING_ELT(names, i, Rf_mkChar(nm[i]));
  Rf_setAttrib(res, R_NamesSymbol, names);
  SET_VECTOR_ELT(res, 0, Rf_ScalarInteger((int)st));
  SEXP vals = PROTECT(Rf_allocVector(REALSXP, ok ? N_OUT[fn] : 0));
  for (int i = 0; ok && i < N_OUT[fn]; i++) REAL(vals)[i] = values[i];
  SET_VECTOR_ELT(res, 1, vals);
  char field[sizeof d.field + 1], reason[sizeof d.reason + 1];
  memcpy(field, d.field, sizeof d.field);
  field[sizeof d.field] = 0;
  memcpy(reason, d.reason, sizeof d.reason);
  reason[sizeof d.reason] = 0;
  SET_VECTOR_ELT(res, 2, Rf_mkString(field));
  SET_VECTOR_ELT(res, 3, Rf_mkString(reason));
  const char *kind = rm_conjunction_error_kind_name((int32_t)st);
  SET_VECTOR_ELT(res, 4, Rf_mkString(kind ? kind : ""));
  UNPROTECT(3);
  return res;
}

static SEXP version_c(void) { return Rf_mkString(rm_conjunction_version()); }

static const R_CallMethodDef CALLS[] = {
    {"call_c", (DL_FUNC)&call_c, 3},
    {"call_u_c", (DL_FUNC)&call_u_c, 4},
    {"version_c", (DL_FUNC)&version_c, 0},
    {NULL, NULL, 0}};

void R_init_ricemathconjunction(DllInfo *dll) {
  R_registerRoutines(dll, NULL, CALLS, NULL, NULL);
  R_useDynamicSymbols(dll, FALSE);
}
