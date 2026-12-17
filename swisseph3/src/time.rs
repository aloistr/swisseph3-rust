// Time: UTC, Delta T, sidereal time, equation of time, settings of the
// time models, splitting degrees (manual chapters 9, 10, 18.6.8).
use crate::util::*;
use crate::{sys, Context, Result};

/// Calendar date and time.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DateTime {
    /// Year, astronomical numbering: 0 = 1 BCE, -1 = 2 BCE (as in the
    /// manual: "2959 BCE (astronomical year -2958)").
    pub year: i32,
    /// Month 1 .. 12.
    pub month: i32,
    /// Day of the month.
    pub day: i32,
    /// Hour 0 .. 23.
    pub hour: i32,
    /// Minute 0 .. 59.
    pub minute: i32,
    /// Seconds with decimals.
    pub second: f64,
}

/// Degrees split into sign, degrees, minutes, seconds (`swe_split_deg`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SplitDeg {
    /// Degrees (within the sign or nakshatra with SE_SPLIT_DEG_ZODIACAL or
    /// SE_SPLIT_DEG_NAKSHATRA).
    pub deg: i32,
    /// Arc minutes.
    pub min: i32,
    /// Arc seconds.
    pub sec: i32,
    /// Fraction of the second.
    pub secfr: f64,
    /// Zodiac sign or nakshatra number, or the sign +1/-1 (manual 18.6.8).
    pub sign: i32,
}

impl Context {
    /// Julian days in TT and UT1 from a UTC date (`swe_ctx_utc_to_jd`):
    /// (jd_tt, jd_ut1).
    #[allow(clippy::too_many_arguments)]
    pub fn utc_to_jd(&mut self, year: i32, month: i32, day: i32, hour: i32, minute: i32, second: f64, gregorian: bool) -> Result<(f64, f64)> {
        let cal = if gregorian { sys::SE_GREG_CAL } else { sys::SE_JUL_CAL };
        let mut dret = buf();
        let mut e = serr();
        let ret = unsafe { sys::swe_ctx_utc_to_jd(self.as_ptr(), year, month, day, hour, minute, second, cal, dret.as_mut_ptr(), e.as_mut_ptr()) };
        check(ret, &e)?;
        Ok((dret[0], dret[1]))
    }

    /// UTC date from a Julian day in TT (`swe_ctx_jdet_to_utc`).
    pub fn jdet_to_utc(&mut self, jd_et: f64, gregorian: bool) -> DateTime {
        let cal = if gregorian { sys::SE_GREG_CAL } else { sys::SE_JUL_CAL };
        let mut d = DateTime { year: 0, month: 0, day: 0, hour: 0, minute: 0, second: 0.0 };
        unsafe { sys::swe_ctx_jdet_to_utc(self.as_ptr(), jd_et, cal, &mut d.year, &mut d.month, &mut d.day, &mut d.hour, &mut d.minute, &mut d.second) };
        d
    }

    /// UTC date from a Julian day in UT1 (`swe_ctx_jdut1_to_utc`).
    pub fn jdut1_to_utc(&mut self, jd_ut: f64, gregorian: bool) -> DateTime {
        let cal = if gregorian { sys::SE_GREG_CAL } else { sys::SE_JUL_CAL };
        let mut d = DateTime { year: 0, month: 0, day: 0, hour: 0, minute: 0, second: 0.0 };
        unsafe { sys::swe_ctx_jdut1_to_utc(self.as_ptr(), jd_ut, cal, &mut d.year, &mut d.month, &mut d.day, &mut d.hour, &mut d.minute, &mut d.second) };
        d
    }

    /// Delta T in days (`swe_ctx_deltat`).
    pub fn deltat(&mut self, jd_ut: f64) -> f64 {
        unsafe { sys::swe_ctx_deltat(self.as_ptr(), jd_ut) }
    }

    /// Delta T in days for the ephemeris selected by `flags`
    /// (`swe_ctx_deltat_ex`); returns the value and a warning, if any.
    pub fn deltat_ex(&mut self, jd_ut: f64, flags: i32) -> (f64, Option<String>) {
        let mut e = serr();
        let v = unsafe { sys::swe_ctx_deltat_ex(self.as_ptr(), jd_ut, flags, e.as_mut_ptr()) };
        (v, buf_text(&e))
    }

    /// Equation of time LAT - LMT in days (`swe_ctx_time_equ`).
    pub fn time_equ(&mut self, jd_ut: f64) -> Result<f64> {
        let mut te = 0.0f64;
        let mut e = serr();
        let ret = unsafe { sys::swe_ctx_time_equ(self.as_ptr(), jd_ut, &mut te, e.as_mut_ptr()) };
        check(ret, &e)?;
        Ok(te)
    }

    /// Local apparent time from local mean time (`swe_ctx_lmt_to_lat`).
    pub fn lmt_to_lat(&mut self, jd_lmt: f64, geolon: f64) -> Result<f64> {
        let mut jd_lat = 0.0f64;
        let mut e = serr();
        let ret = unsafe { sys::swe_ctx_lmt_to_lat(self.as_ptr(), jd_lmt, geolon, &mut jd_lat, e.as_mut_ptr()) };
        check(ret, &e)?;
        Ok(jd_lat)
    }

    /// Local mean time from local apparent time (`swe_ctx_lat_to_lmt`).
    pub fn lat_to_lmt(&mut self, jd_lat: f64, geolon: f64) -> Result<f64> {
        let mut jd_lmt = 0.0f64;
        let mut e = serr();
        let ret = unsafe { sys::swe_ctx_lat_to_lmt(self.as_ptr(), jd_lat, geolon, &mut jd_lmt, e.as_mut_ptr()) };
        check(ret, &e)?;
        Ok(jd_lmt)
    }

    /// Sidereal time at Greenwich in hours (`swe_ctx_sidtime`).
    pub fn sidtime(&mut self, jd_ut: f64) -> f64 {
        unsafe { sys::swe_ctx_sidtime(self.as_ptr(), jd_ut) }
    }

    /// Sidereal time with given obliquity and nutation (`swe_ctx_sidtime0`).
    pub fn sidtime0(&mut self, jd_ut: f64, eps: f64, nut: f64) -> f64 {
        unsafe { sys::swe_ctx_sidtime0(self.as_ptr(), jd_ut, eps, nut) }
    }

    /// Tidal acceleration of the Moon used for Delta T (`swe_ctx_get_tid_acc`).
    pub fn get_tid_acc(&mut self) -> f64 {
        unsafe { sys::swe_ctx_get_tid_acc(self.as_ptr()) }
    }

    /// Sets the tidal acceleration (`swe_ctx_set_tid_acc`).
    pub fn set_tid_acc(&mut self, t_acc: f64) {
        unsafe { sys::swe_ctx_set_tid_acc(self.as_ptr(), t_acc) };
    }

    /// Sets a fixed Delta T in days (`swe_ctx_set_delta_t_userdef`);
    /// SE_DELTAT_AUTOMATIC returns to the computed value.
    pub fn set_delta_t_userdef(&mut self, dt: f64) {
        unsafe { sys::swe_ctx_set_delta_t_userdef(self.as_ptr(), dt) };
    }

    /// Interpolation of the nutation (`swe_ctx_set_interpolate_nut`).
    pub fn set_interpolate_nut(&mut self, interpolate: bool) {
        unsafe { sys::swe_ctx_set_interpolate_nut(self.as_ptr(), interpolate as sys::AS_BOOL) };
    }

    /// Splits decimal degrees (`swe_ctx_split_deg`); `roundflag` SE_SPLIT_DEG_*
    /// bits (manual 18.6.8).
    pub fn split_deg(&mut self, ddeg: f64, roundflag: i32) -> SplitDeg {
        let mut s = SplitDeg { deg: 0, min: 0, sec: 0, secfr: 0.0, sign: 0 };
        unsafe { sys::swe_ctx_split_deg(self.as_ptr(), ddeg, roundflag, &mut s.deg, &mut s.min, &mut s.sec, &mut s.secfr, &mut s.sign) };
        s
    }
}
