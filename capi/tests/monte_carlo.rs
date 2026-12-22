//! C replay of the Monte Carlo reference file, and one invalid input per precision.
use ricemath_conjunction_capi::{
    RM_CONJUNCTION_INVALID_INPUT, RM_CONJUNCTION_NULL_POINTER, RmConjunctionErrorDetail,
    RmConjunctionMonteCarlo, RmConjunctionState, rm_conjunction_pc_monte_carlo,
    rm_conjunction_pc_monte_carlo_f32,
};

fn blank() -> RmConjunctionErrorDetail {
    RmConjunctionErrorDetail {
        code: 0,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    }
}

macro_rules! suite {
    ($replay:ident, $invalid:ident, $t:ty, $call:ident) => {
        /// Given the reference file, when the C export runs each case, then counts are
        /// exact and the probabilities agree within 64 eps.
        #[test]
        fn $replay() {
            let mut checked = 0;
            for line in include_str!("../../tests/data/monte_carlo.tsv")
                .lines()
                .filter(|s| !s.starts_with('#') && !s.starts_with("function"))
            {
                let columns: Vec<&str> = line.split('\t').collect();
                let &[_, variant, args, _, o, ..] = columns.as_slice() else {
                    panic!("columns");
                };
                let a: Vec<$t> = args
                    .split_whitespace()
                    .map(|s| s.parse().unwrap())
                    .collect();
                let state = RmConjunctionState {
                    r: [a[0], a[1], a[2]],
                    v: [a[3], a[4], a[5]],
                };
                let mut out = RmConjunctionMonteCarlo {
                    hits: 0,
                    samples: 0,
                    pc: 0.0,
                    lo: 0.0,
                    hi: 0.0,
                };
                let mut detail = blank();
                let normals = &a[44..];
                // SAFETY: all pointers refer to live aligned objects of the stated sizes.
                let code = unsafe {
                    $call(
                        &state,
                        a[6..42].as_ptr(),
                        a[42],
                        normals.as_ptr(),
                        u64::try_from(normals.len()).unwrap(),
                        a[43],
                        &mut out,
                        &mut detail,
                    )
                };
                assert_eq!(code, 0);
                let expected: f64 = o.parse().unwrap();
                let got = match variant {
                    "hits" => {
                        assert_eq!(f64::from(u32::try_from(out.hits).unwrap()), expected);
                        assert_eq!(out.samples * 6, u64::try_from(normals.len()).unwrap());
                        checked += 1;
                        continue;
                    }
                    "pc" => out.pc,
                    "low" => out.lo,
                    "high" => out.hi,
                    other => panic!("variant {other}"),
                };
                assert!((f64::from(got) - expected).abs() <= 64.0 * f64::from(<$t>::EPSILON));
                checked += 1;
            }
            assert!(checked >= 40);
        }

        /// Given a zero radius, when the export runs, then it returns invalid input at
        /// argument position 3 with the core field name, and a null state is a null pointer.
        #[test]
        fn $invalid() {
            let state = RmConjunctionState {
                r: [0.0; 3],
                v: [0.0, 1.0, 0.0],
            };
            let mut cov: [$t; 36] = [0.0; 36];
            cov[0] = 1.0;
            cov[7] = 1.0;
            cov[14] = 1.0;
            let normals: [$t; 6] = [0.0; 6];
            let mut out = RmConjunctionMonteCarlo {
                hits: 7,
                samples: 7,
                pc: 7.0,
                lo: 7.0,
                hi: 7.0,
            };
            let mut detail = blank();
            // SAFETY: all pointers refer to live aligned objects of the stated sizes.
            let code = unsafe {
                $call(
                    &state,
                    cov.as_ptr(),
                    0.0,
                    normals.as_ptr(),
                    6,
                    0.05,
                    &mut out,
                    &mut detail,
                )
            };
            assert_eq!(code, RM_CONJUNCTION_INVALID_INPUT + 256 * 3);
            assert_eq!(detail.code, code);
            assert_eq!(&detail.field[..2], &[b'r'.try_into().unwrap(), 0]);
            assert_eq!(out.hits, 7);
            // SAFETY: the null state is rejected before any read.
            let code = unsafe {
                $call(
                    core::ptr::null(),
                    cov.as_ptr(),
                    1.0,
                    normals.as_ptr(),
                    6,
                    0.05,
                    &mut out,
                    &mut detail,
                )
            };
            assert_eq!(code, RM_CONJUNCTION_NULL_POINTER + 256);
        }
    };
}

suite!(replay_f64, invalid_f64, f64, rm_conjunction_pc_monte_carlo);
suite!(
    replay_f32,
    invalid_f32,
    f32,
    rm_conjunction_pc_monte_carlo_f32
);
