// Rising, setting, meridian transits, horizontal coordinates
// (manual 8.12, 8.14, 8.15).
use crate::util::*;
use crate::{sys, Context, Result};

/// # Rising, setting, transits, horizon
///
/// Rarely needed in astrology programs.
impl Context {
    /// Next rising, setting or meridian transit after `jd_ut`
    /// (`swe_ctx_rise_trans`); `star` None uses `body`; `rsmi` SE_CALC_RISE,
    /// SE_CALC_SET, SE_CALC_MTRANSIT, SE_CALC_ITRANSIT with SE_BIT_* bits;
    /// `geopos` = [longitude, latitude, altitude in m]. Ok(None) if the body
    /// is circumpolar (C return code -2, manual 8.12).
    #[allow(clippy::too_many_arguments)]
    pub fn rise_trans(&mut self, jd_ut: f64, body: i32, star: Option<&str>, epheflag: i32, rsmi: i32, geopos: [f64; 3], atpress: f64, attemp: f64) -> Result<Option<f64>> {
        let mut s = opt_star_buf(star)?;
        let mut g = pad(&geopos);
        let mut t = buf();
        let mut e = serr();
        let ret = unsafe {
            sys::swe_ctx_rise_trans(self.as_ptr(), jd_ut, body, opt_ptr(&mut s), epheflag, rsmi, g.as_mut_ptr(), atpress, attemp, t.as_mut_ptr(), e.as_mut_ptr())
        };
        if ret == -2 {
            return Ok(None);
        }
        check(ret, &e)?;
        Ok(Some(t[0]))
    }

    /// As [`Context::rise_trans`] for a local horizon of height `horhgt`
    /// degrees (`swe_ctx_rise_trans_true_hor`).
    #[allow(clippy::too_many_arguments)]
    pub fn rise_trans_true_hor(&mut self, jd_ut: f64, body: i32, star: Option<&str>, epheflag: i32, rsmi: i32, geopos: [f64; 3], atpress: f64, attemp: f64, horhgt: f64) -> Result<Option<f64>> {
        let mut s = opt_star_buf(star)?;
        let mut g = pad(&geopos);
        let mut t = buf();
        let mut e = serr();
        let ret = unsafe {
            sys::swe_ctx_rise_trans_true_hor(self.as_ptr(), jd_ut, body, opt_ptr(&mut s), epheflag, rsmi, g.as_mut_ptr(), atpress, attemp, horhgt, t.as_mut_ptr(), e.as_mut_ptr())
        };
        if ret == -2 {
            return Ok(None);
        }
        check(ret, &e)?;
        Ok(Some(t[0]))
    }

    /// Horizontal coordinates (`swe_ctx_azalt`): `calc_flag` SE_ECL2HOR or
    /// SE_EQU2HOR, `xin` = [lon or RA, lat or decl, distance]; returns
    /// [azimuth from south, true altitude, apparent altitude] (manual 8.14).
    pub fn azalt(&mut self, jd_ut: f64, calc_flag: i32, geopos: [f64; 3], atpress: f64, attemp: f64, xin: [f64; 3]) -> [f64; 3] {
        let mut g = pad(&geopos);
        let mut x = pad(&xin);
        let mut xaz = buf();
        unsafe { sys::swe_ctx_azalt(self.as_ptr(), jd_ut, calc_flag, g.as_mut_ptr(), atpress, attemp, x.as_mut_ptr(), xaz.as_mut_ptr()) };
        head(&xaz)
    }

    /// Ecliptic or equatorial coordinates from azimuth and true altitude
    /// (`swe_ctx_azalt_rev`): `calc_flag` SE_HOR2ECL or SE_HOR2EQU.
    pub fn azalt_rev(&mut self, jd_ut: f64, calc_flag: i32, geopos: [f64; 3], xin: [f64; 2]) -> [f64; 2] {
        let mut g = pad(&geopos);
        let mut x = pad(&xin);
        let mut xout = buf();
        unsafe { sys::swe_ctx_azalt_rev(self.as_ptr(), jd_ut, calc_flag, g.as_mut_ptr(), x.as_mut_ptr(), xout.as_mut_ptr()) };
        head(&xout)
    }

    /// Temperature lapse rate dT/dh in K/m used by azalt (default 0.0065)
    /// (`swe_ctx_set_lapse_rate`).
    pub fn set_lapse_rate(&mut self, lapse_rate: f64) {
        unsafe { sys::swe_ctx_set_lapse_rate(self.as_ptr(), lapse_rate) };
    }
}
