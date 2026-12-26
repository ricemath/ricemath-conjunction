/* Included twice by conjunction.c: once for double and once for float.
 * The includer defines T (the number type), SUF (empty or _f32) and DISPATCH (the function name).
 * The input b holds the flat inputs; the result is written flat to o. Returns the C status. */
#define CAT_(a, b) a##b
#define CAT(a, b) CAT_(a, b)
#define FN(n) CAT(CAT(rm_conjunction_, n), SUF)
#define TY(n) CAT(CAT(rm_conjunction_, n), SUF)
#define ST TY(state)
#define CV TY(cov3)
#define EN TY(encounter)
#define AP TY(approach)
#define FR TY(frame)
#define PR TY(principal2)
#define PM TY(pc_max)
#define PA TY(pair)
#define V3 TY(vec3)
#define ERR rm_conjunction_error_detail *d

/* Copy the part of the flat input that starts at position p into a value x. */
#define LOAD(x, p) memcpy(&(x), b + (p), sizeof(x))
#define STORE(x) memcpy(o, &(x), sizeof(x))

/* Two states to a struct. */
#define CASE_SS(N, name, OT) \
  case N: { \
    ST s1, s2; OT out; \
    LOAD(s1, 0); LOAD(s2, 6); \
    st = FN(name)(&s1, &s2, &out, d); STORE(out); return st; }
#define CASE_E_SCALAR(N, name) \
  case N: { \
    EN e; T out = 0; \
    LOAD(e, 0); \
    st = FN(name)(&e, b[5], &out, d); o[0] = out; return st; }
#define CASE_E_STRUCT(N, name, OT) \
  case N: { \
    EN e; OT out; \
    LOAD(e, 0); \
    st = FN(name)(&e, b[5], &out, d); STORE(out); return st; }
#define CASE_S1(N, name) \
  case N: { \
    T out = 0; \
    st = FN(name)(b[0], &out, d); o[0] = out; return st; }
#define CASE_S2(N, name) \
  case N: { \
    T out = 0; \
    st = FN(name)(b[0], b[1], &out, d); o[0] = out; return st; }
#define CASE_ELL(N, name, OT) \
  case N: { \
    V3 dr, dv, ax; OT out; \
    LOAD(dr, 0); LOAD(dv, 3); LOAD(ax, 6); \
    st = FN(name)(&dr, &dv, &ax, &out, d); STORE(out); return st; }
#define CASE_PLANE(N, name) \
  case N: { \
    ST s1, s2; CV c1, c2; EN out; \
    LOAD(s1, 0); LOAD(s2, 6); LOAD(c1, 12); LOAD(c2, 18); \
    st = FN(name)(&s1, &s2, &c1, &c2, &out, d); STORE(out); return st; }
#define CASE_SC(N, name) \
  case N: { \
    ST s; CV c, out; \
    LOAD(s, 0); LOAD(c, 6); \
    st = FN(name)(&s, &c, &out, d); STORE(out); return st; }

static int32_t DISPATCH(int fn, const T *b, size_t n, T *o, ERR) {
  int32_t st;
  switch (fn) {
    CASE_SS(0, closest_approach, AP)
    CASE_SS(1, encounter_frame, FR)
    case 2: { ST s; FR out; LOAD(s, 0); st = FN(rtn_frame)(&s, &out, d); STORE(out); return st; }
    CASE_SC(3, cov_rtn_to_inertial)
    CASE_SC(4, cov_inertial_to_rtn)
    CASE_PLANE(5, encounter_plane)
    case 6: { PR out; st = FN(principal_2d)(b[0], b[1], b[2], &out, d); STORE(out); return st; }
    case 7: { EN e; T out = 0; LOAD(e, 0); st = FN(mahalanobis_2d)(&e, &out, d); o[0] = out; return st; }
    CASE_E_SCALAR(8, pc_small_radius)
    CASE_S2(9, normal_interval)
    CASE_S2(10, normal_centred)
    CASE_E_SCALAR(11, pc_foster)
    CASE_E_SCALAR(12, pc_chan)
    CASE_E_SCALAR(13, pc_equal_area_square)
    CASE_E_STRUCT(14, pc_max_small_radius, PM)
    case 15: { T out = 0; st = FN(apsis_gap)(b[0], b[1], b[2], b[3], &out, d); o[0] = out; return st; }
    case 16: { T out = 0; st = FN(encounter_duration)(b[0], b[1], b[2], &out, d); o[0] = out; return st; }
    CASE_E_STRUCT(17, pc_orientation_bounds, PA)
    CASE_E_STRUCT(18, pc_max_major_axis, PM)
    CASE_E_STRUCT(19, pc_max_orientation_scale, PM)
    case 20: { EN e; T out = 0; LOAD(e, 0); st = FN(pc_small_radius_scaled)(&e, b[5], b[6], &out, d); o[0] = out; return st; }
    case 21: { EN e; PA out; LOAD(e, 0); st = FN(pc_dilution_scales)(&e, b[5], b[6], &out, d); STORE(out); return st; }
    CASE_S1(22, normal_upper_tail)
    CASE_S1(23, normal_upper_quantile)
    CASE_S1(24, normal_quantile)
    CASE_ELL(25, ellipsoid_entry_exit, PA)
    case 26: {
      V3 dr, dv, ax; T out = 0;
      LOAD(dr, 0); LOAD(dv, 3); LOAD(ax, 6);
      st = FN(ellipsoid_duration)(&dr, &dv, &ax, &out, d); o[0] = out; return st; }
    CASE_PLANE(27, encounter_plane_rtn)
    CASE_SS(28, relative_state_rtn, ST)
    CASE_SS(29, miss_vector_rtn, V3)
    case 30: {
      ST relative; TY(monte_carlo) out = {0}; T dummy = 0;
      LOAD(relative, 0);
      st = FN(pc_monte_carlo)(&relative, b + 6, b[42], n > 44 ? b + 44 : &dummy,
          (uint64_t)(n - 44), b[43], &out, d);
      o[0] = (T)out.hits; o[1] = (T)out.samples; o[2] = out.pc; o[3] = out.lo; o[4] = out.hi;
      return st;
    }
    case 31: {
      V3 r1, r2; CV c1, c2; T out = 0;
      LOAD(r1, 0); LOAD(r2, 3); LOAD(c1, 6); LOAD(c2, 12);
      st = FN(mahalanobis_3d)(&r1, &r2, &c1, &c2, &out, d); o[0] = out; return st; }
    case 32: {
      V3 r; CV c; T out = 0;
      LOAD(r, 0); LOAD(c, 3);
      st = FN(mahalanobis_3d_combined)(&r, &c, &out, d); o[0] = out; return st; }
    CASE_S1(33, mahalanobis_3d_tail)
    default: return RM_CONJUNCTION_INVALID_INPUT;
  }
}

#undef CAT_
#undef CAT
#undef FN
#undef TY
#undef ST
#undef CV
#undef EN
#undef AP
#undef FR
#undef PR
#undef PM
#undef PA
#undef V3
#undef ERR
#undef LOAD
#undef STORE
#undef CASE_SS
#undef CASE_E_SCALAR
#undef CASE_E_STRUCT
#undef CASE_S1
#undef CASE_S2
#undef CASE_ELL
#undef CASE_PLANE
#undef CASE_SC
