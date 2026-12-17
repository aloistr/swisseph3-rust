// Smoke tests of the raw bindings: the library links, the version is right,
// classic and context functions agree with swetest, and two contexts in two
// threads keep their own settings.
//
// Reference values: swetest built from tag v3.02.00 (checked 17-dec-2026):
//   swetest -b1.1.2000 -ut12 -p01 -fPlbsr -head
//   Sun  280.3689185  0.0002274  1.0194340
//   Moon 223.3237512  5.1707405 12.0213246
use std::ffi::CStr;
use std::os::raw::c_char;
use swisseph3_sys::*;

const SERR_LEN: usize = 256; // AS_MAXCH in sweodef.h
const TOL_DEG: f64 = 1e-6; // swetest prints 7 decimals

fn jd_2000() -> f64 {
    unsafe { swe_julday(2000, 1, 1, 12.0, SE_GREG_CAL) }
}

// lon, lat, speed in lon of planet ipl, classic function
fn calc_classic(ipl: i32, iflag: i32) -> [f64; 6] {
    let mut xx = [0.0f64; 6];
    let mut serr = [0 as c_char; SERR_LEN];
    let ret = unsafe { swe_calc_ut(jd_2000(), ipl, iflag, xx.as_mut_ptr(), serr.as_mut_ptr()) };
    assert!(ret >= 0, "swe_calc_ut: {}", unsafe { CStr::from_ptr(serr.as_ptr()) }.to_string_lossy());
    xx
}

// same with a context
fn calc_ctx(ctx: *mut swe_ctx, ipl: i32, iflag: i32) -> [f64; 6] {
    let mut xx = [0.0f64; 6];
    let mut serr = [0 as c_char; SERR_LEN];
    let ret = unsafe { swe_ctx_calc_ut(ctx, jd_2000(), ipl, iflag, xx.as_mut_ptr(), serr.as_mut_ptr()) };
    assert!(ret >= 0, "swe_ctx_calc_ut: {}", unsafe { CStr::from_ptr(serr.as_ptr()) }.to_string_lossy());
    xx
}

fn check_swetest(xx: &[f64; 6], lon: f64, lat: f64, speed: f64) {
    assert!((xx[0] - lon).abs() < TOL_DEG, "lon {} != {}", xx[0], lon);
    assert!((xx[1] - lat).abs() < TOL_DEG, "lat {} != {}", xx[1], lat);
    assert!((xx[3] - speed).abs() < TOL_DEG, "speed {} != {}", xx[3], speed);
}

#[test]
fn version_is_3_02_00() {
    let mut s = [0 as c_char; SERR_LEN];
    let v = unsafe { CStr::from_ptr(swe_version(s.as_mut_ptr())) };
    assert_eq!(v.to_str().unwrap(), "3.02.00");
}

#[test]
fn julday_j2000() {
    assert_eq!(jd_2000(), 2451545.0);
}

#[test]
fn classic_matches_swetest() {
    let iflag = SEFLG_SWIEPH | SEFLG_SPEED;
    check_swetest(&calc_classic(SE_SUN, iflag), 280.3689185, 0.0002274, 1.0194340);
    check_swetest(&calc_classic(SE_MOON, iflag), 223.3237512, 5.1707405, 12.0213246);
}

#[test]
fn context_matches_swetest() {
    let iflag = SEFLG_SWIEPH | SEFLG_SPEED;
    unsafe {
        let ctx = swe_ctx_new();
        assert!(!ctx.is_null());
        check_swetest(&calc_ctx(ctx, SE_SUN, iflag), 280.3689185, 0.0002274, 1.0194340);
        check_swetest(&calc_ctx(ctx, SE_MOON, iflag), 223.3237512, 5.1707405, 12.0213246);
        swe_ctx_free(ctx);
    }
}

// raw pointer wrapper to move a context into a thread (one thread at a time)
struct CtxPtr(*mut swe_ctx);
unsafe impl Send for CtxPtr {}

#[test]
fn two_contexts_two_threads() {
    let iflag = SEFLG_SWIEPH | SEFLG_SPEED;
    // single-threaded references: tropical and sidereal (Lahiri) Moon
    let (trop, sid) = unsafe {
        let c = swe_ctx_new();
        let t = calc_ctx(c, SE_MOON, iflag);
        swe_ctx_set_sid_mode(c, SE_SIDM_LAHIRI, 0.0, 0.0);
        let s = calc_ctx(c, SE_MOON, iflag | SEFLG_SIDEREAL);
        swe_ctx_free(c);
        (t, s)
    };
    assert!((trop[0] - sid[0]).abs() > 20.0, "ayanamsa not applied");
    // thread A: tropical context; thread B: sidereal context; run in parallel
    let a = CtxPtr(unsafe { swe_ctx_new() });
    let b = CtxPtr(unsafe { swe_ctx_new() });
    unsafe { swe_ctx_set_sid_mode(b.0, SE_SIDM_LAHIRI, 0.0, 0.0) };
    let ta = std::thread::spawn(move || {
        let a = a;
        for _ in 0..2000 {
            assert_eq!(calc_ctx(a.0, SE_MOON, iflag)[0], trop[0]);
        }
        a
    });
    let tb = std::thread::spawn(move || {
        let b = b;
        for _ in 0..2000 {
            assert_eq!(calc_ctx(b.0, SE_MOON, iflag | SEFLG_SIDEREAL)[0], sid[0]);
        }
        b
    });
    let a = ta.join().expect("thread A");
    let b = tb.join().expect("thread B");
    unsafe {
        swe_ctx_free(a.0);
        swe_ctx_free(b.0);
    }
}
