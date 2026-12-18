// Heliacal events and visibility (manual 8.17 - 8.19).
// dgeo = [longitude, latitude, altitude in m]; datm = [pressure hPa,
// temperature C, relative humidity %, meteorological range or ktot];
// dobs = [age, Snellen ratio, binocular, magnification, aperture mm,
// transmission] (manual 8.17).
use crate::util::*;
use crate::{sys, Context, Result};

/// Limiting magnitude for visibility (`swe_vis_limit_mag`).
#[derive(Debug, Clone, PartialEq)]
pub struct VisLimit {
    /// C return code: -2 object below horizon, 0 photopic vision, bit 1
    /// scotopic, bit 2 near the limit photopic/scotopic (manual 8.18).
    pub code: i32,
    /// dret\[0\] limiting magnitude, \[1\] altitude and \[2\] azimuth of the
    /// object, \[3\] \[4\] of the Sun, \[5\] \[6\] of the Moon, \[7\] magnitude of
    /// the object (manual 8.18).
    pub dret: [f64; 8],
}

/// # Heliacal events and visibility
///
/// Rarely needed in astrology programs.
impl Context {
    /// Next heliacal event of a planet or star (`swe_ctx_heliacal_ut`);
    /// `event_type` SE_HELIACAL_RISING etc. Returns dret\[0\] start,
    /// \[1\] optimum, \[2\] end of visibility (manual 8.17).
    #[allow(clippy::too_many_arguments)]
    pub fn heliacal_ut(&mut self, jd_start: f64, dgeo: [f64; 3], datm: [f64; 4], dobs: [f64; 6], object: &str, event_type: i32, helflag: i32) -> Result<[f64; 3]> {
        let mut o = star_buf(object)?;
        let (mut g, mut a, mut ob) = (pad(&dgeo), pad(&datm), pad(&dobs));
        let mut dret = buf();
        let mut e = serr();
        let ret = unsafe {
            sys::swe_ctx_heliacal_ut(self.as_ptr(), jd_start, g.as_mut_ptr(), a.as_mut_ptr(), ob.as_mut_ptr(), o.as_mut_ptr(), event_type, helflag, dret.as_mut_ptr(), e.as_mut_ptr())
        };
        check(ret, &e)?;
        Ok(head(&dret))
    }

    /// Details of a heliacal event (`swe_ctx_heliacal_pheno_ut`), 50 values
    /// (manual 8.19).
    #[allow(clippy::too_many_arguments)]
    pub fn heliacal_pheno_ut(&mut self, jd_ut: f64, dgeo: [f64; 3], datm: [f64; 4], dobs: [f64; 6], object: &str, event_type: i32, helflag: i32) -> Result<[f64; 50]> {
        let mut o = star_buf(object)?;
        let (mut g, mut a, mut ob) = (pad(&dgeo), pad(&datm), pad(&dobs));
        let mut darr = buf();
        let mut e = serr();
        let ret = unsafe {
            sys::swe_ctx_heliacal_pheno_ut(self.as_ptr(), jd_ut, g.as_mut_ptr(), a.as_mut_ptr(), ob.as_mut_ptr(), o.as_mut_ptr(), event_type, helflag, darr.as_mut_ptr(), e.as_mut_ptr())
        };
        check(ret, &e)?;
        Ok(head(&darr))
    }

    /// Limiting visual magnitude (`swe_ctx_vis_limit_mag`). Err only for
    /// C return code -1; "below horizon" (-2) is returned in `code`.
    pub fn vis_limit_mag(&mut self, jd_ut: f64, dgeo: [f64; 3], datm: [f64; 4], dobs: [f64; 6], object: &str, helflag: i32) -> Result<VisLimit> {
        let mut o = star_buf(object)?;
        let (mut g, mut a, mut ob) = (pad(&dgeo), pad(&datm), pad(&dobs));
        let mut dret = buf();
        let mut e = serr();
        let ret = unsafe {
            sys::swe_ctx_vis_limit_mag(self.as_ptr(), jd_ut, g.as_mut_ptr(), a.as_mut_ptr(), ob.as_mut_ptr(), o.as_mut_ptr(), helflag, dret.as_mut_ptr(), e.as_mut_ptr())
        };
        if ret != -2 {
            check(ret, &e)?;
        }
        Ok(VisLimit { code: ret, dret: head(&dret) })
    }
}
