// The 28 functions without state (manual 20.2): plain functions.
use crate::time::DateTime;
use crate::util::*;
use crate::{sys, Result};
use std::os::raw::{c_char, c_int};

/// Version of the C library, e.g. "3.02.00" (`swe_version`).
pub fn version() -> String {
    let mut b = [0 as c_char; AS_MAXCH];
    unsafe { sys::swe_version(b.as_mut_ptr()) };
    buf_text(&b).unwrap_or_default()
}

/// Path of the library, or of the program if linked statically
/// (`swe_get_library_path`).
pub fn get_library_path() -> String {
    let mut b = [0 as c_char; AS_MAXCH];
    unsafe { sys::swe_get_library_path(b.as_mut_ptr()) };
    buf_text(&b).unwrap_or_default()
}

fn cal(gregorian: bool) -> c_int {
    if gregorian {
        sys::SE_GREG_CAL
    } else {
        sys::SE_JUL_CAL
    }
}

/// Julian day number from a calendar date (`swe_julday`); `hour` is the
/// decimal hour, `gregorian` selects the Gregorian (else Julian) calendar.
pub fn julday(year: i32, month: i32, day: i32, hour: f64, gregorian: bool) -> f64 {
    unsafe { sys::swe_julday(year, month, day, hour, cal(gregorian)) }
}

/// Calendar date from a Julian day number (`swe_revjul`): (year, month,
/// day, decimal hour).
pub fn revjul(jd: f64, gregorian: bool) -> (i32, i32, i32, f64) {
    let (mut y, mut m, mut d, mut h) = (0 as c_int, 0 as c_int, 0 as c_int, 0.0f64);
    unsafe { sys::swe_revjul(jd, cal(gregorian), &mut y, &mut m, &mut d, &mut h) };
    (y, m, d, h)
}

/// Julian day of a date, with a check that the date is legal
/// (`swe_date_conversion`).
pub fn date_conversion(year: i32, month: i32, day: i32, hour: f64, gregorian: bool) -> Result<f64> {
    let c = if gregorian { b'g' } else { b'j' };
    let mut jd = 0.0f64;
    let ret = unsafe { sys::swe_date_conversion(year, month, day, hour, c as c_char, &mut jd) };
    if ret < 0 {
        return Err(error(ret, "illegal date"));
    }
    Ok(jd)
}

/// Local civil time to UTC with `timezone` hours east of Greenwich, or
/// UTC to local time with `-timezone` (`swe_utc_time_zone`).
pub fn utc_time_zone(t: DateTime, timezone: f64) -> DateTime {
    let mut d = DateTime { year: 0, month: 0, day: 0, hour: 0, minute: 0, second: 0.0 };
    unsafe {
        sys::swe_utc_time_zone(t.year, t.month, t.day, t.hour, t.minute, t.second, timezone, &mut d.year, &mut d.month, &mut d.day, &mut d.hour, &mut d.minute, &mut d.second)
    };
    d
}

/// Day of week of a Julian day, 0 = Monday ... 6 = Sunday (`swe_day_of_week`).
pub fn day_of_week(jd: f64) -> i32 {
    unsafe { sys::swe_day_of_week(jd) }
}

/// Angle normalized to 0 <= x < 360 degrees (`swe_degnorm`).
pub fn degnorm(x: f64) -> f64 {
    unsafe { sys::swe_degnorm(x) }
}

/// Angle normalized to 0 <= x < 2 pi (`swe_radnorm`).
pub fn radnorm(x: f64) -> f64 {
    unsafe { sys::swe_radnorm(x) }
}

/// Midpoint of two angles in degrees (`swe_deg_midp`).
pub fn deg_midp(x1: f64, x0: f64) -> f64 {
    unsafe { sys::swe_deg_midp(x1, x0) }
}

/// Midpoint of two angles in radians (`swe_rad_midp`).
pub fn rad_midp(x1: f64, x0: f64) -> f64 {
    unsafe { sys::swe_rad_midp(x1, x0) }
}

/// Distance p1 - p2 in degrees normalized to 0..360 (`swe_difdegn`).
pub fn difdegn(p1: f64, p2: f64) -> f64 {
    unsafe { sys::swe_difdegn(p1, p2) }
}

/// Distance p1 - p2 in degrees normalized to -180..180 (`swe_difdeg2n`).
pub fn difdeg2n(p1: f64, p2: f64) -> f64 {
    unsafe { sys::swe_difdeg2n(p1, p2) }
}

/// Distance p1 - p2 in radians normalized to -pi..pi (`swe_difrad2n`).
pub fn difrad2n(p1: f64, p2: f64) -> f64 {
    unsafe { sys::swe_difrad2n(p1, p2) }
}

/// Centiseconds normalized to 0..360 degrees (`swe_csnorm`).
pub fn csnorm(p: i32) -> i32 {
    unsafe { sys::swe_csnorm(p) }
}

/// Distance in centiseconds normalized to 0..360 degrees (`swe_difcsn`).
pub fn difcsn(p1: i32, p2: i32) -> i32 {
    unsafe { sys::swe_difcsn(p1, p2) }
}

/// Distance in centiseconds normalized to -180..180 degrees (`swe_difcs2n`).
pub fn difcs2n(p1: i32, p2: i32) -> i32 {
    unsafe { sys::swe_difcs2n(p1, p2) }
}

/// Centiseconds rounded to seconds, but not over a sign limit (`swe_csroundsec`).
pub fn csroundsec(x: i32) -> i32 {
    unsafe { sys::swe_csroundsec(x) }
}

/// Double rounded to int32 (`swe_d2l`).
pub fn d2l(x: f64) -> i32 {
    unsafe { sys::swe_d2l(x) }
}

/// Centiseconds as time string, e.g. "12:34:56" (`swe_cs2timestr`).
pub fn cs2timestr(t: i32, sep: char, suppress_zero: bool) -> String {
    let mut b = [0 as c_char; AS_MAXCH];
    unsafe { sys::swe_cs2timestr(t, sep as c_int, suppress_zero as sys::AS_BOOL, b.as_mut_ptr()) };
    buf_text(&b).unwrap_or_default()
}

/// Centiseconds as longitude or latitude string with the characters for
/// plus and minus, e.g. 'E' and 'W' (`swe_cs2lonlatstr`).
pub fn cs2lonlatstr(t: i32, pchar: char, mchar: char) -> String {
    let mut b = [0 as c_char; AS_MAXCH];
    unsafe { sys::swe_cs2lonlatstr(t, pchar as u8 as c_char, mchar as u8 as c_char, b.as_mut_ptr()) };
    buf_text(&b).unwrap_or_default()
}

/// Centiseconds as degree string (`swe_cs2degstr`).
pub fn cs2degstr(t: i32) -> String {
    let mut b = [0 as c_char; AS_MAXCH];
    unsafe { sys::swe_cs2degstr(t, b.as_mut_ptr()) };
    buf_text(&b).unwrap_or_default()
}

/// Coordinate transformation ecliptic <-> equator (`swe_cotrans`):
/// `xpo` = [lon, lat, dist]; `eps` obliquity, positive for ecliptic to
/// equator, negative for equator to ecliptic.
pub fn cotrans(xpo: [f64; 3], eps: f64) -> [f64; 3] {
    let mut i = pad(&xpo);
    let mut o = buf();
    unsafe { sys::swe_cotrans(i.as_mut_ptr(), o.as_mut_ptr(), eps) };
    head(&o)
}

/// Coordinate transformation of position and speed (`swe_cotrans_sp`).
pub fn cotrans_sp(xpo: [f64; 6], eps: f64) -> [f64; 6] {
    let mut i = pad(&xpo);
    let mut o = buf();
    unsafe { sys::swe_cotrans_sp(i.as_mut_ptr(), o.as_mut_ptr(), eps) };
    head(&o)
}

/// Refraction (`swe_refrac`): `calc_flag` SE_TRUE_TO_APP or SE_APP_TO_TRUE.
pub fn refrac(inalt: f64, atpress: f64, attemp: f64, calc_flag: i32) -> f64 {
    unsafe { sys::swe_refrac(inalt, atpress, attemp, calc_flag) }
}

/// Refraction for an observer above sea level (`swe_refrac_extended`):
/// returns the converted altitude and dret = [true altitude, apparent
/// altitude, refraction, dip of the horizon] (manual 8.16).
pub fn refrac_extended(inalt: f64, geoalt: f64, atpress: f64, attemp: f64, lapse_rate: f64, calc_flag: i32) -> (f64, [f64; 4]) {
    let mut d = buf();
    let v = unsafe { sys::swe_refrac_extended(inalt, geoalt, atpress, attemp, lapse_rate, calc_flag, d.as_mut_ptr()) };
    (v, head(&d))
}

/// Name of a house system, e.g. 'P' -> "Placidus" (`swe_house_name`).
pub fn house_name(hsys: char) -> String {
    ptr_text(unsafe { sys::swe_house_name(hsys as c_int) }).unwrap_or_default()
}

/// Name of a sidereal mode, e.g. SE_SIDM_LAHIRI -> "Lahiri"
/// (`swe_get_ayanamsa_name`); None if unknown.
pub fn get_ayanamsa_name(sid_mode: i32) -> Option<String> {
    ptr_text(unsafe { sys::swe_get_ayanamsa_name(sid_mode) })
}
