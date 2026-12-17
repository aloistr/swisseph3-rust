// Tests of the wrapper groups: values against swetest of SE 3.02.00
// (swetest built from tag v3.02.00, checked 17-dec-2026), round trips, and a call of every
// wrapper (no crash, plausible result).
//   swetest -solecl -b1.1.2000 -head
//     partial solar 5.02.2000 12:49:23.0 UT ... 2451580.034294
//   swetest -lunecl -b1.1.2000 -head
//     total lunar eclipse 21.01.2000 04:43:30.7 ... 2451564.696883
//   swetest -rise -b1.1.2000 -p0 -geopos8.55,47.38,400 -head
//     rise 1.01.2000 07:13:11.5   set 1.01.2000 15:45:07.1
//     (swetest uses atpress 1013.25, attemp 15: swetest.c:886)
use swisseph3::{sys, Context, DateTime};

const JD: f64 = 2451545.0; // 1 Jan 2000 12h UT
const ZURICH: [f64; 3] = [8.55, 47.38, 400.0];
const SEC: f64 = 1.0 / 86400.0;

fn near(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() < tol, "{a} != {b} (tol {tol})");
}

fn jd_hms(day0: f64, h: f64, m: f64, s: f64) -> f64 {
    day0 + (h + m / 60.0 + s / 3600.0) / 24.0
}

#[test]
fn eclipses_against_swetest() {
    let mut c = Context::new().unwrap();
    let sol = c.sol_eclipse_when_glob(JD, sys::SEFLG_SWIEPH, 0, false).unwrap();
    assert!(sol.flags & sys::SE_ECL_PARTIAL != 0);
    near(sol.tret[0], 2451580.034294, 2.0 * SEC);
    let lun = c.lun_eclipse_when(JD, sys::SEFLG_SWIEPH, 0, false).unwrap();
    assert!(lun.flags & sys::SE_ECL_TOTAL != 0);
    near(lun.tret[0], 2451564.696883, 2.0 * SEC);
    // the other eclipse functions at these times: no error, same type
    let w = c.sol_eclipse_where(sol.tret[0], sys::SEFLG_SWIEPH).unwrap();
    assert!(w.flags & sys::SE_ECL_PARTIAL != 0);
    let how = c.lun_eclipse_how(lun.tret[0], sys::SEFLG_SWIEPH, ZURICH).unwrap();
    assert!(how.flags & sys::SE_ECL_TOTAL != 0);
    near(how.attr[0], 1.3249, 0.0001); // umbral magnitude, swetest 1.3249
    c.sol_eclipse_how(sol.tret[0], sys::SEFLG_SWIEPH, ZURICH).unwrap();
    c.sol_eclipse_when_loc(JD, sys::SEFLG_SWIEPH, ZURICH, false).unwrap();
    c.lun_eclipse_when_loc(JD, sys::SEFLG_SWIEPH, ZURICH, false).unwrap();
    // occultation of Regulus by the Moon, global search and where
    let occ = c.lun_occult_when_glob(JD, 0, Some("Regulus"), sys::SEFLG_SWIEPH, 0, false, false).unwrap();
    assert!(occ.tret[0] > JD);
    c.lun_occult_where(occ.tret[0], 0, Some("Regulus"), sys::SEFLG_SWIEPH).unwrap();
    c.lun_occult_when_loc(JD, sys::SE_VENUS, None, sys::SEFLG_SWIEPH, ZURICH, false, false).unwrap();
}

#[test]
fn rise_set_against_swetest() {
    let mut c = Context::new().unwrap();
    let day0 = 2451544.5;
    let rise = c.rise_trans(day0, sys::SE_SUN, None, sys::SEFLG_SWIEPH, sys::SE_CALC_RISE, ZURICH, 1013.25, 15.0).unwrap().unwrap();
    near(rise, jd_hms(day0, 7.0, 13.0, 11.5), 1.0 * SEC);
    let set = c.rise_trans(day0, sys::SE_SUN, None, sys::SEFLG_SWIEPH, sys::SE_CALC_SET, ZURICH, 1013.25, 15.0).unwrap().unwrap();
    near(set, jd_hms(day0, 15.0, 45.0, 7.1), 1.0 * SEC);
    let hor = c.rise_trans_true_hor(day0, sys::SE_SUN, None, sys::SEFLG_SWIEPH, sys::SE_CALC_RISE, ZURICH, 1013.25, 15.0, 2.0).unwrap().unwrap();
    assert!(hor > rise, "a 2 deg horizon makes the rise later");
    // circumpolar: Sun at 80 N in December does not rise -> None
    let polar = c.rise_trans(day0 - 10.0, sys::SE_SUN, None, sys::SEFLG_SWIEPH, sys::SE_CALC_RISE, [0.0, 80.0, 0.0], 0.0, 0.0).unwrap();
    assert_eq!(polar, None);
}

#[test]
fn azalt_round_trip() {
    let mut c = Context::new().unwrap();
    let sun = c.calc_ut(JD, sys::SE_SUN, sys::SEFLG_SWIEPH).unwrap();
    let xaz = c.azalt(JD, sys::SE_ECL2HOR, ZURICH, 1013.25, 15.0, [sun.xx[0], sun.xx[1], sun.xx[2]]);
    assert!(xaz[1] > 0.0, "Sun above horizon at noon");
    let back = c.azalt_rev(JD, sys::SE_HOR2ECL, ZURICH, [xaz[0], xaz[1]]);
    near(swisseph3::difdeg2n(back[0], sun.xx[0]), 0.0, 1e-6);
    c.set_lapse_rate(0.0065);
}

#[test]
fn crossings() {
    let mut c = Context::new().unwrap();
    let f = sys::SEFLG_SWIEPH;
    // Sun at 0 Aries after 1 Jan 2000
    let t = c.solcross_ut(0.0, JD, f).unwrap();
    near(swisseph3::difdeg2n(c.calc_ut(t, sys::SE_SUN, f).unwrap().xx[0], 0.0), 0.0, 1e-6);
    let te = c.solcross(0.0, JD, f).unwrap();
    near(te - t, c.deltat(t), 1e-6);
    let m = c.mooncross_ut(100.0, JD, f).unwrap();
    near(swisseph3::difdeg2n(c.calc_ut(m, sys::SE_MOON, f).unwrap().xx[0], 100.0), 0.0, 1e-6);
    c.mooncross(100.0, JD, f).unwrap();
    let (tn, _lon, lat) = c.mooncross_node_ut(JD, f).unwrap();
    assert!(tn > JD && lat.abs() < 1e-5);
    c.mooncross_node(JD, f).unwrap();
    let h = c.helio_cross_ut(sys::SE_MARS, 0.0, JD, f, 1).unwrap();
    assert!(h > JD);
    c.helio_cross(sys::SE_MARS, 0.0, JD, f, -1).unwrap();
}

#[test]
fn houses_group() {
    let mut c = Context::new().unwrap();
    let h = c.houses(JD, 47.38, 8.55, 'P');
    let h1 = c.houses_ex(JD, 0, 47.38, 8.55, 'P');
    let h2 = c.houses_ex2(JD, 0, 47.38, 8.55, 'P');
    assert_eq!(h, h1);
    assert_eq!(h1, h2.houses);
    assert_eq!(h2.cusp_speed.len(), 13);
    assert!(h2.ascmc_speed[0] > 0.0, "Ascendant moves forward");
    let eps = c.calc_ut(JD, sys::SE_ECL_NUT, 0).unwrap().xx[0];
    let ha = c.houses_armc(h.ascmc[2], 47.38, eps, 'P');
    near(ha.cusps[1], h.cusps[1], 1e-6);
    let ha2 = c.houses_armc_ex2(h.ascmc[2], 47.38, eps, 'P');
    near(ha2.houses.cusps[1], h.cusps[1], 1e-6);
    // a point at the Ascendant is at the start of house 1
    let (pos, _) = c.house_pos(h.ascmc[2], 47.38, eps, 'P', [h.cusps[1], 0.0]);
    near(pos, 1.0, 1e-6);
    let g = c.gauquelin_sector(JD, sys::SE_SUN, None, sys::SEFLG_SWIEPH, 0, ZURICH, 0.0, 0.0).unwrap();
    assert!((1.0..37.0).contains(&g));
}

#[test]
fn positions_group() {
    let mut c = Context::new().unwrap();
    let f = sys::SEFLG_SWIEPH;
    let mars = c.calc_pctr(JD, sys::SE_MARS, sys::SE_JUPITER, f).unwrap();
    assert!(mars.xx[2] > 0.0);
    let a = c.fixstar("Aldebaran", JD, f).unwrap();
    let b = c.fixstar_ut("Aldebaran", JD, f).unwrap();
    let d = c.fixstar2("Aldebaran", JD, f).unwrap();
    assert_eq!(a.name, "Aldebaran,alTau");
    near(a.calc.xx[0], d.calc.xx[0], 1e-9);
    near(b.calc.xx[0], 69.7903173, 1e-6);
    let m1 = c.fixstar_mag("Aldebaran").unwrap();
    let m2 = c.fixstar2_mag("Aldebaran").unwrap();
    near(m1.mag, m2.mag, 1e-9);
    assert!(m1.mag > 0.5 && m1.mag < 1.2);
    c.set_sid_mode(sys::SE_SIDM_LAHIRI, 0.0, 0.0);
    let dt = c.deltat(JD);
    let aya_et = c.get_ayanamsa_ex(JD, f).unwrap();
    near(aya_et, c.get_ayanamsa_ex_ut(JD - dt, f).unwrap(), 1e-9);
    assert!(c.get_ayanamsa_ut(JD) > 23.0 && c.get_ayanamsa(JD) > 23.0);
    let ph = c.pheno_ut(JD, sys::SE_MOON, f).unwrap();
    assert!(ph[1] > 0.0 && ph[1] < 1.0, "Moon phase");
    c.pheno(JD, sys::SE_VENUS, f).unwrap();
    // swetest -b1.1.2000 -ut12 -p4 -fPn -head: Mars 7.6738665 248.8810670
    // swetest -b1.1.2000 -ut12 -p4 -fPN -head: Mars 7.6768111 248.8828732
    let n = c.nod_aps_ut(JD, sys::SE_MARS, f, sys::SE_NODBIT_MEAN).unwrap();
    near(n.asc[0], 7.6738665, 1e-6);
    near(n.dsc[0], 248.8810670, 1e-6);
    let o = c.nod_aps_ut(JD, sys::SE_MARS, f, sys::SE_NODBIT_OSCU).unwrap();
    near(o.asc[0], 7.6768111, 1e-6);
    near(o.dsc[0], 248.8828732, 1e-6);
    c.nod_aps(JD, sys::SE_MARS, f, sys::SE_NODBIT_OSCU).unwrap();
    let el = c.get_orbital_elements(JD, sys::SE_MARS, f).unwrap();
    near(el[0], 1.5237, 0.001); // semimajor axis of Mars in AU
    let (dmax, dmin, dtrue) = c.orbit_max_min_true_distance(JD, sys::SE_MARS, f).unwrap();
    assert!(dmin < dtrue && dtrue < dmax);
    c.calc_ut(JD, sys::SE_SUN, f).unwrap();
    let fd = c.get_current_file_data(0).expect("file data after calc");
    assert!(!fd.path.is_empty());
    assert!(c.get_denum() > 400);
}

#[test]
fn heliacal_group() {
    let mut c = Context::new().unwrap();
    let dgeo = ZURICH;
    let datm = [1013.25, 15.0, 40.0, 0.0];
    let dobs = [36.0, 1.0, 0.0, 0.0, 0.0, 0.0];
    let r = c.heliacal_ut(JD, dgeo, datm, dobs, "Venus", sys::SE_HELIACAL_RISING, sys::SEFLG_SWIEPH).unwrap();
    assert!(r[0] > JD);
    let p = c.heliacal_pheno_ut(r[0], dgeo, datm, dobs, "Venus", sys::SE_HELIACAL_RISING, sys::SEFLG_SWIEPH).unwrap();
    assert!(p.iter().any(|v| *v != 0.0));
    let v = c.vis_limit_mag(JD, dgeo, datm, dobs, "Sirius", sys::SEFLG_SWIEPH).unwrap();
    assert!(v.code >= -2);
}

#[test]
fn time_group() {
    let mut c = Context::new().unwrap();
    let (tt, ut1) = c.utc_to_jd(2000, 1, 1, 12, 0, 0.0, true).unwrap();
    assert!(tt > ut1);
    let d = c.jdut1_to_utc(ut1, true);
    assert_eq!((d.year, d.month, d.day, d.hour, d.minute), (2000, 1, 1, 12, 0));
    near(d.second, 0.0, 1e-3);
    let e = c.jdet_to_utc(tt, true);
    assert_eq!((e.year, e.month, e.day, e.hour), (2000, 1, 1, 12));
    let (dt, _) = c.deltat_ex(JD, sys::SEFLG_SWIEPH);
    near(dt * 86400.0, 63.8, 0.2); // swetest: dt=63.8 .. 63.9 s in 2000
    let te = c.time_equ(JD).unwrap();
    assert!(te.abs() < 20.0 / 1440.0);
    let lat = c.lmt_to_lat(JD, 8.55).unwrap();
    near(c.lat_to_lmt(lat, 8.55).unwrap(), JD, 1e-6);
    let st = c.sidtime(JD);
    assert!((0.0..24.0).contains(&st));
    c.sidtime0(JD, 23.44, 0.0);
    let acc = c.get_tid_acc();
    c.set_tid_acc(acc);
    c.set_delta_t_userdef(sys::SE_DELTAT_AUTOMATIC);
    c.set_interpolate_nut(false);
    let s = c.split_deg(123.456, sys::SE_SPLIT_DEG_ZODIACAL);
    // 123.456 = 4 * 30 + 3 deg 27' 21.6"
    assert_eq!((s.sign, s.deg, s.min, s.sec), (4, 3, 27, 21));
}

#[test]
fn stateless_group() {
    assert!(!swisseph3::get_library_path().is_empty());
    assert_eq!(swisseph3::date_conversion(2000, 1, 1, 12.0, true).unwrap(), JD);
    assert!(swisseph3::date_conversion(2000, 2, 30, 0.0, true).is_err());
    let t = DateTime { year: 2000, month: 1, day: 1, hour: 13, minute: 0, second: 0.0 };
    let u = swisseph3::utc_time_zone(t, 1.0);
    assert_eq!((u.hour, u.minute), (12, 0));
    near(swisseph3::radnorm(-1.0), 2.0 * std::f64::consts::PI - 1.0, 1e-12);
    near(swisseph3::deg_midp(350.0, 10.0), 0.0, 1e-9);
    near(swisseph3::rad_midp(0.5, 0.1), 0.3, 1e-9);
    near(swisseph3::difdegn(10.0, 350.0), 20.0, 1e-9);
    near(swisseph3::difdeg2n(10.0, 350.0), 20.0, 1e-9);
    near(swisseph3::difrad2n(0.1, 0.3), -0.2, 1e-9);
    assert_eq!(swisseph3::csnorm(-100), 360 * 360000 - 100);
    assert_eq!(swisseph3::difcsn(100, 200), 360 * 360000 - 100);
    assert_eq!(swisseph3::difcs2n(100, 200), -100);
    assert_eq!(swisseph3::d2l(2.6), 3);
    swisseph3::csroundsec(12345);
    assert!(!swisseph3::cs2timestr(12 * 360000, ':', false).is_empty());
    assert!(!swisseph3::cs2lonlatstr(8 * 360000, 'E', 'W').is_empty());
    assert!(!swisseph3::cs2degstr(8 * 360000).is_empty());
    let eq = swisseph3::cotrans([90.0, 0.0, 1.0], -23.44);
    near(eq[1], 23.44, 1e-9); // 90 deg ecliptic longitude -> declination = eps
    let eq6 = swisseph3::cotrans_sp([90.0, 0.0, 1.0, 1.0, 0.0, 0.0], -23.44);
    near(eq6[1], 23.44, 1e-9);
    let app = swisseph3::refrac(0.0, 1013.25, 15.0, sys::SE_TRUE_TO_APP);
    assert!(app > 0.0);
    let (_, d) = swisseph3::refrac_extended(10.0, 0.0, 1013.25, 15.0, 0.0065, sys::SE_TRUE_TO_APP);
    assert!(d[1] > d[0]);
    assert_eq!(swisseph3::get_ayanamsa_name(sys::SE_SIDM_LAHIRI).as_deref(), Some("Lahiri"));
}
