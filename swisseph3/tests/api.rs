// Tests of the safe API against swetest of SE 3.02.00 (swetest built from tag v3.02.00),
// 16-dec-2026, date 1 Jan 2000 12h UT (JD 2451545.0):
//   swetest -b1.1.2000 -ut12 -p01 -fPlbsr -head
//     Sun 280.3689185 0.0002274 1.0194340 / Moon 223.3237512 5.1707405 12.0213246
//   swetest -b1.1.2000 -ut12 -p0 -house8.55,47.38,P -fPl -head
//     house 1 36.8082245, house 10 287.5388779, ARMC 289.0070724
//   swetest -b1.1.2000 -ut12 -house8.55,75,P -p -fPl -head
//     "House method Placidus failed, Porphyry calculated instead", house 1 332.1709553
//   swetest -b1.1.2000 -ut12 -p0 -sid1 -fPl -head      Sun 256.5156960
//   swetest -b1.1.2000 -ut12 -p0 -ay1 -head            Lahiri 23 51'11.6009"
//   swetest -b1.1.2000 -ut12 -pf -xfAldebaran -fPl -head   Aldebaran,alTau 69.7903173
use swisseph3::{sys, Context};

const TOL: f64 = 1e-6; // swetest prints 7 decimals
const JD: f64 = 2451545.0;

fn near(a: f64, b: f64) {
    assert!((a - b).abs() < TOL, "{a} != {b}");
}

#[test]
fn version_and_dates() {
    assert_eq!(swisseph3::version(), "3.02.00");
    assert_eq!(swisseph3::julday(2000, 1, 1, 12.0, true), JD);
    assert_eq!(swisseph3::revjul(JD, true), (2000, 1, 1, 12.0));
    // swephlib.c: monday = 0 ... sunday = 6; 1 Jan 2000 was a Saturday
    assert_eq!(swisseph3::day_of_week(JD), 5);
    near(swisseph3::degnorm(-10.0), 350.0);
    assert_eq!(swisseph3::house_name('P'), "Placidus");
}

#[test]
fn calc_ut_sun_moon() {
    let mut ctx = Context::new().unwrap();
    let f = sys::SEFLG_SWIEPH | sys::SEFLG_SPEED;
    let sun = ctx.calc_ut(JD, sys::SE_SUN, f).unwrap();
    near(sun.xx[0], 280.3689185);
    near(sun.xx[1], 0.0002274);
    near(sun.xx[3], 1.0194340);
    let moon = ctx.calc_ut(JD, sys::SE_MOON, f).unwrap();
    near(moon.xx[0], 223.3237512);
    near(moon.xx[1], 5.1707405);
    near(moon.xx[3], 12.0213246);
    assert_eq!(ctx.get_planet_name(sys::SE_MOON), "Moon");
}

#[test]
fn calc_error_for_bad_body() {
    let mut ctx = Context::new().unwrap();
    let e = ctx.calc_ut(JD, 99999999, 0).unwrap_err();
    assert!(e.code < 0);
    assert!(!e.message.is_empty());
}

#[test]
fn houses_placidus_and_polar_fallback() {
    let mut ctx = Context::new().unwrap();
    let h = ctx.houses_ex(JD, 0, 47.38, 8.55, 'P');
    assert_eq!(h.cusps.len(), 13);
    assert_eq!(h.cusps[0], 0.0);
    assert!(!h.porphyry_fallback);
    near(h.cusps[1], 36.8082245);
    near(h.cusps[10], 287.5388779);
    near(h.ascmc[0], 36.8082245);
    near(h.ascmc[1], 287.5388779);
    near(h.ascmc[2], 289.0070724);
    let polar = ctx.houses_ex(JD, 0, 75.0, 8.55, 'P');
    assert!(polar.porphyry_fallback);
    near(polar.cusps[1], 332.1709553);
    assert_eq!(ctx.houses_ex(JD, 0, 47.38, 8.55, 'G').cusps.len(), 37);
}

#[test]
fn sidereal_lahiri() {
    let mut ctx = Context::new().unwrap();
    ctx.set_sid_mode(sys::SE_SIDM_LAHIRI, 0.0, 0.0);
    let aya = ctx.get_ayanamsa_ex_ut(JD, sys::SEFLG_SWIEPH).unwrap();
    near(aya, 23.0 + 51.0 / 60.0 + 11.6009 / 3600.0);
    let sun = ctx.calc_ut(JD, sys::SE_SUN, sys::SEFLG_SWIEPH | sys::SEFLG_SIDEREAL).unwrap();
    near(sun.xx[0], 256.5156960);
}

#[test]
fn fixstar_aldebaran() {
    let mut ctx = Context::new().unwrap();
    let s = ctx.fixstar2_ut("Aldebaran", JD, sys::SEFLG_SWIEPH).unwrap();
    assert_eq!(s.name, "Aldebaran,alTau");
    near(s.calc.xx[0], 69.7903173);
}

#[test]
fn contexts_in_parallel_threads() {
    // reference values computed in this thread
    let f = sys::SEFLG_SWIEPH | sys::SEFLG_SPEED;
    let trop = Context::new().unwrap().calc_ut(JD, sys::SE_MOON, f).unwrap().xx[0];
    let mut c = Context::new().unwrap();
    c.set_sid_mode(sys::SE_SIDM_LAHIRI, 0.0, 0.0);
    let sid = c.calc_ut(JD, sys::SE_MOON, f | sys::SEFLG_SIDEREAL).unwrap().xx[0];
    // 4 threads, each with its own Context moved into it; even ones sidereal
    let handles: Vec<_> = (0..4)
        .map(|i| {
            let mut ctx = Context::new().unwrap();
            let sidereal = i % 2 == 0;
            if sidereal {
                ctx.set_sid_mode(sys::SE_SIDM_LAHIRI, 0.0, 0.0);
            }
            std::thread::spawn(move || {
                for k in 0..500 {
                    // vary the date so that the caches are really used
                    let jd = JD + (k % 7) as f64;
                    let fl = if sidereal { f | sys::SEFLG_SIDEREAL } else { f };
                    let x = ctx.calc_ut(jd, sys::SE_MOON, fl).unwrap().xx[0];
                    if k % 7 == 0 {
                        assert_eq!(x, if sidereal { sid } else { trop });
                    }
                }
            })
        })
        .collect();
    for h in handles {
        h.join().expect("thread panicked");
    }
}
