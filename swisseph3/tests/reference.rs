// Reference tests for heliacal events and occultations against swetest
// built from tag v3.02.00 (17-dec-2026). Start date 1 Jan 2000 0h UT
// (swetest -b1.1.2000 without -ut), Zurich 8.55 E, 47.38 N, 400 m.
//
// Heliacal (swetest.c:3826): helflag 0 (swetest.c:780), datm 1013.25, 15,
// 40, 0 (swetest.c:886), dobs all 0 (swetest.c:887-888).
//   swetest -hev1 -p3 -b1.1.2000 -geopos8.55,47.38,400 -head
//     Venus heliacal rising : 2001/04/03 04:23:30.8 UT (2452002.68300),
//     opt 04:31:35.8, end 04:40:44.8
//   swetest -hev3 -p3 -b1.1.2000 -geopos8.55,47.38,400 -head
//     Venus evening first : 2000/08/31 18:30:07.9 UT (2451788.27093),
//     opt 18:32:11.9, end 18:33:07.9
//   swetest -hev1 -pf -xfSirius -b1.1.2000 -geopos8.55,47.38,400 -head
//     Sirius heliacal rising : 2000/08/22 03:45:08.3 UT (2451778.65635),
//     opt 03:54:35.3, end 04:04:47.3
//
// Occultations (swetest.c:3666 global, :3582 local): ephemeris flag only,
// eclipse type 0, backward = SE_ECL_ONE_TRY in a loop over conjunctions.
//   swetest -occult -pf -xfRegulus -b1.1.2000 -head
//     total non-central 7.01.2007 06:21:05.7 -3473.379910 km 1.000000
//     2454107.764650; place of maximum (lun_occult_where) 64 deg 8',
//     62 deg 14' (rounded to arcmin, swetest.c:3726)
//   swetest -occult -local -p3 -b1.1.2000 -geopos8.55,47.38,400 -head
//     total(daytime) 21.05.2004 11:50:22.3 17.153498 2453146.993314
//     contacts 11:08:43.9 11:10:59.3 12:31:03.7 12:33:28.4
//
// Phenomena (swetest.c:1697: swe_pheno with the flags of the position),
// 1 Jan 2000 12h UT; format + phase angle, - phase, * elongation,
// / apparent diameter, = magnitude:
//   swetest -b1.1.2000 -ut12 -p13 '-fP+-*/=' -head
//     Moon  122 deg 40'18.4524"  0.230087017  57 deg 11'46.2125"  0 deg 29'41.1699"  -8.565m
//     Venus  58 deg 55'26.0511"  0.758088030  38 deg 50'57.9375"  0 deg  0'14.6701"  -4.066m
//
// Gauquelin sectors (swetest.c:1934: swe_gauquelin_sector with method
// 2..5, atpress 0, attemp 0; method 0 is swe_house_pos with 'G'),
// Sun, 1 Jan 2000 12h UT, Zurich:
//   swetest -b1.1.2000 -ut12 -p0 -hsyG<m> -geopos8.55,47.38,400 -fPj -head
//     -hsyG2 11.1104980  -hsyG3 11.0921876  -hsyG4 11.1018634
//     -hsyG5 11.0839093  -hsyG (house_pos) 11.1132383
//
// vis_limit_mag and heliacal_pheno_ut: swetest does not call them (no
// reference values). Checked instead against independent calculations
// at the heliacal rising of Sirius: altitudes and azimuths against
// calc_ut/fixstar2_ut (equatorial) + azalt, magnitude against
// fixstar2_mag, and the two functions against each other.
use swisseph3::{sys, Context};

const JD0: f64 = 2451544.5; // 1 Jan 2000 0h UT
const ZURICH: [f64; 3] = [8.55, 47.38, 400.0];
const DATM: [f64; 4] = [1013.25, 15.0, 40.0, 0.0];
const DOBS: [f64; 6] = [0.0; 6];
const SEC: f64 = 1.0 / 86400.0;

fn near(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() < tol, "{a} != {b} (tol {tol})");
}

// Julian day of a UT date and time of day
fn jd(y: i32, m: i32, d: i32, h: f64, mi: f64, s: f64) -> f64 {
    swisseph3::julday(y, m, d, h + mi / 60.0 + s / 3600.0, true)
}

// swetest prints times to 0.1 s; allow 0.2 s
const TOL_T: f64 = 0.2 * SEC;

#[test]
fn heliacal_venus_rising() {
    let mut c = Context::new().unwrap();
    let r = c.heliacal_ut(JD0, ZURICH, DATM, DOBS, "venus", sys::SE_HELIACAL_RISING, 0).unwrap();
    near(r[0], jd(2001, 4, 3, 4.0, 23.0, 30.8), TOL_T);
    near(r[1], jd(2001, 4, 3, 4.0, 31.0, 35.8), TOL_T);
    near(r[2], jd(2001, 4, 3, 4.0, 40.0, 44.8), TOL_T);
}

#[test]
fn heliacal_venus_evening_first() {
    let mut c = Context::new().unwrap();
    let r = c.heliacal_ut(JD0, ZURICH, DATM, DOBS, "venus", sys::SE_EVENING_FIRST, 0).unwrap();
    near(r[0], jd(2000, 8, 31, 18.0, 30.0, 7.9), TOL_T);
    near(r[1], jd(2000, 8, 31, 18.0, 32.0, 11.9), TOL_T);
    near(r[2], jd(2000, 8, 31, 18.0, 33.0, 7.9), TOL_T);
}

#[test]
fn heliacal_sirius_rising() {
    let mut c = Context::new().unwrap();
    let r = c.heliacal_ut(JD0, ZURICH, DATM, DOBS, "Sirius", sys::SE_HELIACAL_RISING, 0).unwrap();
    near(r[0], jd(2000, 8, 22, 3.0, 45.0, 8.3), TOL_T);
    near(r[1], jd(2000, 8, 22, 3.0, 54.0, 35.3), TOL_T);
    near(r[2], jd(2000, 8, 22, 4.0, 4.0, 47.3), TOL_T);
    // details of the event: the call works and returns data
    let p = c.heliacal_pheno_ut(r[0], ZURICH, DATM, DOBS, "Sirius", sys::SE_HELIACAL_RISING, 0).unwrap();
    assert!(p.iter().any(|v| *v != 0.0));
}

#[test]
fn occultation_regulus_global() {
    let mut c = Context::new().unwrap();
    let f = sys::SEFLG_SWIEPH;
    // as swetest: one conjunction per call (SE_ECL_ONE_TRY), next one if
    // there was no occultation (swetest.c:3666-3672)
    let mut t = JD0;
    let occ = loop {
        let o = c.lun_occult_when_glob(t, 0, Some("Regulus"), f, 0, false, true).unwrap();
        if o.flags != 0 {
            break o;
        }
        t = o.tret[0] + 1.0;
    };
    assert!(occ.flags & sys::SE_ECL_TOTAL != 0);
    assert!(occ.flags & sys::SE_ECL_NONCENTRAL != 0);
    near(occ.tret[0], 2454107.764650, 1e-6);
    near(occ.tret[0], jd(2007, 1, 7, 6.0, 21.0, 5.7), TOL_T);
    // the search without SE_ECL_ONE_TRY finds the same event
    let direct = c.lun_occult_when_glob(JD0, 0, Some("Regulus"), f, 0, false, false).unwrap();
    near(direct.tret[0], occ.tret[0], 1e-9);
    // place and attributes of the maximum
    let w = c.lun_occult_where(occ.tret[0], 0, Some("Regulus"), f).unwrap();
    near(w.geopos[0], 64.0 + 8.0 / 60.0, 0.5 / 60.0);
    near(w.geopos[1], 62.0 + 14.0 / 60.0, 0.5 / 60.0);
    near(w.attr[3], -3473.379910, 1e-5);
    near(w.attr[0], 1.0, 1e-6);
}

#[test]
fn occultation_venus_local() {
    let mut c = Context::new().unwrap();
    let f = sys::SEFLG_SWIEPH;
    let mut t = JD0;
    let occ = loop {
        let o = c.lun_occult_when_loc(t, sys::SE_VENUS, None, f, ZURICH, false, true).unwrap();
        if o.flags != 0 {
            break o;
        }
        t = o.tret[0] + 1.0;
    };
    assert!(occ.flags & sys::SE_ECL_TOTAL != 0);
    near(occ.tret[0], 2453146.993314, 1e-6);
    near(occ.tret[0], jd(2004, 5, 21, 11.0, 50.0, 22.3), TOL_T);
    // first to fourth contact
    near(occ.tret[1], jd(2004, 5, 21, 11.0, 8.0, 43.9), TOL_T);
    near(occ.tret[2], jd(2004, 5, 21, 11.0, 10.0, 59.3), TOL_T);
    near(occ.tret[3], jd(2004, 5, 21, 12.0, 31.0, 3.7), TOL_T);
    near(occ.tret[4], jd(2004, 5, 21, 12.0, 33.0, 28.4), TOL_T);
    // without SE_ECL_ONE_TRY: the same event
    let direct = c.lun_occult_when_loc(JD0, sys::SE_VENUS, None, f, ZURICH, false, false).unwrap();
    near(direct.tret[0], occ.tret[0], 1e-9);
}

// degrees, minutes, seconds -> decimal degrees
fn dms(d: f64, m: f64, s: f64) -> f64 {
    d + m / 60.0 + s / 3600.0
}

// swetest prints angles to 0.0001 arcsec, phase to 1e-9, magnitude to 0.001
const TOL_DEG: f64 = 1e-6;

#[test]
fn pheno_moon_venus() {
    let mut c = Context::new().unwrap();
    let jd = JD0 + 0.5; // 1 Jan 2000 12h UT
    let f = sys::SEFLG_SWIEPH | sys::SEFLG_SPEED;
    let m = c.pheno_ut(jd, sys::SE_MOON, f).unwrap();
    near(m[0], dms(122.0, 40.0, 18.4524), TOL_DEG);
    near(m[1], 0.230087017, 1e-8);
    near(m[2], dms(57.0, 11.0, 46.2125), TOL_DEG);
    near(m[3], dms(0.0, 29.0, 41.1699), TOL_DEG);
    near(m[4], -8.565, 0.0006);
    let v = c.pheno_ut(jd, sys::SE_VENUS, f).unwrap();
    near(v[0], dms(58.0, 55.0, 26.0511), TOL_DEG);
    near(v[1], 0.758088030, 1e-8);
    near(v[2], dms(38.0, 50.0, 57.9375), TOL_DEG);
    near(v[3], dms(0.0, 0.0, 14.6701), TOL_DEG);
    near(v[4], -4.066, 0.0006);
    // pheno with TT gives the same as pheno_ut with UT
    let dt = c.deltat(jd);
    let m_et = c.pheno(jd + dt, sys::SE_MOON, f).unwrap();
    near(m_et[1], m[1], 1e-12);
}

#[test]
fn gauquelin_sectors_sun() {
    let mut c = Context::new().unwrap();
    let jd = JD0 + 0.5;
    let f = sys::SEFLG_SWIEPH | sys::SEFLG_SPEED;
    let expected = [(2, 11.1104980), (3, 11.0921876), (4, 11.1018634), (5, 11.0839093)];
    for (imeth, sector) in expected {
        let g = c.gauquelin_sector(jd, sys::SE_SUN, None, f, imeth, ZURICH, 0.0, 0.0).unwrap();
        near(g, sector, 1e-6);
    }
    // method 0 (ecliptic longitude and latitude) = swe_house_pos with 'G'
    let g0 = c.gauquelin_sector(jd, sys::SE_SUN, None, f, 0, ZURICH, 0.0, 0.0).unwrap();
    near(g0, 11.1132383, 1e-6);
}

// azimuth and true altitude from equatorial coordinates (azalt: azimuth
// from south)
fn azalt_of(c: &mut Context, jd: f64, body: i32, star: Option<&str>) -> [f64; 3] {
    let f = sys::SEFLG_SWIEPH | sys::SEFLG_EQUATORIAL;
    let x = match star {
        Some(s) => c.fixstar2_ut(s, jd, f).unwrap().calc.xx,
        None => c.calc_ut(jd, body, f).unwrap().xx,
    };
    c.azalt(jd, sys::SE_EQU2HOR, ZURICH, DATM[0], DATM[1], [x[0], x[1], x[2]])
}

#[test]
fn heliacal_pheno_and_vis_limit_sirius() {
    let mut c = Context::new().unwrap();
    let t = c.heliacal_ut(JD0, ZURICH, DATM, DOBS, "Sirius", sys::SE_HELIACAL_RISING, 0).unwrap()[0];
    let p = c.heliacal_pheno_ut(t, ZURICH, DATM, DOBS, "Sirius", sys::SE_HELIACAL_RISING, 0).unwrap();
    let star = azalt_of(&mut c, t, 0, Some("Sirius"));
    let sun = azalt_of(&mut c, t, sys::SE_SUN, None);
    // darr[0] altitude, [3] azimuth of the object, [4] [5] of the Sun
    // (manual 8.19); the heliacal azimuth counts from north, azalt from
    // south. Differences measured 17-dec-2026: altitude 0.006 deg (Sirius)
    // and 0.011 deg (Sun), azimuth 0.004 deg; cause not investigated.
    let tol = 0.02;
    near(p[0], star[1], tol);
    near(swisseph3::degnorm(p[3] + 180.0), star[0], tol);
    near(p[4], sun[1], tol);
    near(swisseph3::degnorm(p[5] + 180.0), sun[0], tol);
    // darr[20] magnitude of the object (manual 8.19)
    let mag = c.fixstar2_mag("Sirius").unwrap().mag;
    near(p[20], mag, 1e-9);
    // vis_limit_mag: dret[1] [2] object, [3] [4] Sun, [7] magnitude of the
    // object (manual 8.18); equal to the values of heliacal_pheno_ut
    let v = c.vis_limit_mag(t, ZURICH, DATM, DOBS, "Sirius", 0).unwrap();
    assert!(v.code >= 0, "Sirius above the horizon at its heliacal rising");
    assert_eq!([v.dret[1], v.dret[2], v.dret[3], v.dret[4]], [p[0], p[3], p[4], p[5]]);
    near(v.dret[7], mag, 1e-9);
    // at the heliacal rising, Sirius is about at the limit of visibility
    assert!((v.dret[0] - mag).abs() < 1.0, "limiting magnitude {} vs {}", v.dret[0], mag);
}
