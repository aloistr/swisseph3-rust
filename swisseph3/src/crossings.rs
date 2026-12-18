// Crossings of Sun, Moon and planets over positions (manual chapter 4).
use crate::util::*;
use crate::{sys, Context, Result};

// result of solcross/mooncross: a time before the start time is an error
// (manual 4)
fn cross_result(jx: f64, jd: f64, e: &Serr) -> Result<f64> {
    if jx < jd {
        return Err(error(-1, &buf_text(e).unwrap_or_else(|| "crossing not found".to_string())));
    }
    Ok(jx)
}

/// # Crossings of the Sun and Moon
///
/// Rarely needed in astrology programs.
impl Context {
    /// Next crossing of the Sun over longitude `x2cross`, Julian day in TT
    /// (`swe_ctx_solcross`).
    pub fn solcross(&mut self, x2cross: f64, jd_et: f64, flags: i32) -> Result<f64> {
        let mut e = serr();
        let jx = unsafe { sys::swe_ctx_solcross(self.as_ptr(), x2cross, jd_et, flags, e.as_mut_ptr()) };
        cross_result(jx, jd_et, &e)
    }

    /// Next crossing of the Sun, Julian day in UT (`swe_ctx_solcross_ut`).
    pub fn solcross_ut(&mut self, x2cross: f64, jd_ut: f64, flags: i32) -> Result<f64> {
        let mut e = serr();
        let jx = unsafe { sys::swe_ctx_solcross_ut(self.as_ptr(), x2cross, jd_ut, flags, e.as_mut_ptr()) };
        cross_result(jx, jd_ut, &e)
    }

    /// Next crossing of the Moon over longitude `x2cross`, Julian day in TT
    /// (`swe_ctx_mooncross`).
    pub fn mooncross(&mut self, x2cross: f64, jd_et: f64, flags: i32) -> Result<f64> {
        let mut e = serr();
        let jx = unsafe { sys::swe_ctx_mooncross(self.as_ptr(), x2cross, jd_et, flags, e.as_mut_ptr()) };
        cross_result(jx, jd_et, &e)
    }

    /// Next crossing of the Moon, Julian day in UT (`swe_ctx_mooncross_ut`).
    pub fn mooncross_ut(&mut self, x2cross: f64, jd_ut: f64, flags: i32) -> Result<f64> {
        let mut e = serr();
        let jx = unsafe { sys::swe_ctx_mooncross_ut(self.as_ptr(), x2cross, jd_ut, flags, e.as_mut_ptr()) };
        cross_result(jx, jd_ut, &e)
    }

    /// Next crossing of the Moon over its true node, Julian day in TT
    /// (`swe_ctx_mooncross_node`): (time, longitude, latitude of the Moon).
    pub fn mooncross_node(&mut self, jd_et: f64, flags: i32) -> Result<(f64, f64, f64)> {
        let (mut lon, mut lat) = (0.0f64, 0.0f64);
        let mut e = serr();
        let jx = unsafe { sys::swe_ctx_mooncross_node(self.as_ptr(), jd_et, flags, &mut lon, &mut lat, e.as_mut_ptr()) };
        Ok((cross_result(jx, jd_et, &e)?, lon, lat))
    }

    /// Next crossing of the Moon over its node, Julian day in UT
    /// (`swe_ctx_mooncross_node_ut`).
    pub fn mooncross_node_ut(&mut self, jd_ut: f64, flags: i32) -> Result<(f64, f64, f64)> {
        let (mut lon, mut lat) = (0.0f64, 0.0f64);
        let mut e = serr();
        let jx = unsafe { sys::swe_ctx_mooncross_node_ut(self.as_ptr(), jd_ut, flags, &mut lon, &mut lat, e.as_mut_ptr()) };
        Ok((cross_result(jx, jd_ut, &e)?, lon, lat))
    }

    /// Heliocentric crossing of a body over longitude `x2cross`, Julian day
    /// in TT (`swe_ctx_helio_cross`); `dir` 1 forward, -1 backward.
    pub fn helio_cross(&mut self, body: i32, x2cross: f64, jd_et: f64, flags: i32, dir: i32) -> Result<f64> {
        let mut jx = 0.0f64;
        let mut e = serr();
        let ret = unsafe { sys::swe_ctx_helio_cross(self.as_ptr(), body, x2cross, jd_et, flags, dir, &mut jx, e.as_mut_ptr()) };
        check(ret, &e)?;
        Ok(jx)
    }

    /// Heliocentric crossing, Julian day in UT (`swe_ctx_helio_cross_ut`).
    pub fn helio_cross_ut(&mut self, body: i32, x2cross: f64, jd_ut: f64, flags: i32, dir: i32) -> Result<f64> {
        let mut jx = 0.0f64;
        let mut e = serr();
        let ret = unsafe { sys::swe_ctx_helio_cross_ut(self.as_ptr(), body, x2cross, jd_ut, flags, dir, &mut jx, e.as_mut_ptr()) };
        check(ret, &e)?;
        Ok(jx)
    }
}
