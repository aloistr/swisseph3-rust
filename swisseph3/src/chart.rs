// The methods of Context that an ordinary chart needs; shown first on
// the page of Context (rustdoc orders the impl blocks by module).
use crate::houses::make_houses;
use crate::util::*;
use crate::{sys, Calc, Context, Houses, Result, SplitDeg};
use std::os::raw::{c_char, c_int};
use std::ptr::NonNull;

/// # Calculating a chart
///
/// The methods an ordinary chart needs; see the example on the
/// [start page](crate#calculating-a-chart). All other methods follow
/// below, grouped by subject as on the page [Other functions](crate::other).
impl Context {
    /// Creates a new context (`swe_ctx_new`) with default settings and the
    /// default ephemeris path (`swe_ctx_set_ephe_path(ctx, NULL)`, manual
    /// 20.1: set the path first). Use [`Context::set_ephe_path`] for another
    /// directory.
    pub fn new() -> Result<Context> {
        let p = unsafe { sys::swe_ctx_new() };
        match NonNull::new(p) {
            Some(ptr) => {
                unsafe { sys::swe_ctx_set_ephe_path(ptr.as_ptr(), std::ptr::null()) };
                Ok(Context { ptr })
            }
            None => Err(error(-1, "swe_ctx_new failed (out of memory)")),
        }
    }

    /// Directory (or list of directories) of the ephemeris files
    /// (`swe_ctx_set_ephe_path`).
    pub fn set_ephe_path(&mut self, path: &str) -> Result<()> {
        let p = c_string(path, "path")?;
        unsafe { sys::swe_ctx_set_ephe_path(self.as_ptr(), p.as_ptr()) };
        Ok(())
    }

    /// Position of a body for a Julian day in Universal Time (`swe_ctx_calc_ut`).
    pub fn calc_ut(&mut self, jd_ut: f64, body: i32, flags: i32) -> Result<Calc> {
        self.calc_common(jd_ut, body, flags, true)
    }

    /// Name of a body (`swe_ctx_get_planet_name`).
    pub fn get_planet_name(&mut self, body: i32) -> String {
        let mut b = [0 as c_char; AS_MAXCH];
        unsafe { sys::swe_ctx_get_planet_name(self.as_ptr(), body, b.as_mut_ptr()) };
        buf_text(&b).unwrap_or_default()
    }

    /// Splits decimal degrees (`swe_ctx_split_deg`); `roundflag` SE_SPLIT_DEG_*
    /// bits (manual 18.6.8).
    pub fn split_deg(&mut self, ddeg: f64, roundflag: i32) -> SplitDeg {
        let mut s = SplitDeg { deg: 0, min: 0, sec: 0, secfr: 0.0, sign: 0 };
        unsafe { sys::swe_ctx_split_deg(self.as_ptr(), ddeg, roundflag, &mut s.deg, &mut s.min, &mut s.sec, &mut s.secfr, &mut s.sign) };
        s
    }

    /// House cusps and angles (`swe_ctx_houses`). `hsys` is the house
    /// system letter, e.g. 'P' Placidus, 'K' Koch, 'W' whole sign.
    pub fn houses(&mut self, jd_ut: f64, geolat: f64, geolon: f64, hsys: char) -> Houses {
        let (mut c, mut a) = (buf(), buf());
        let ret = unsafe { sys::swe_ctx_houses(self.as_ptr(), jd_ut, geolat, geolon, hsys as c_int, c.as_mut_ptr(), a.as_mut_ptr()) };
        make_houses(&c, &a, hsys, ret)
    }
}
