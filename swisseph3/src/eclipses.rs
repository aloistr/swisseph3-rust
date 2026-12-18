// Eclipses and occultations (manual chapter 8). All times in UT.
// Array sizes from the manual: tret 10, attr 20, geopos of *_where 10.
use crate::util::*;
use crate::{sys, Context, Result};

/// Time of an eclipse found by a global search.
#[derive(Debug, Clone, PartialEq)]
pub struct EclipseWhen {
    /// Eclipse type, SE_ECL_* bits (0 if nothing found, where the C
    /// function allows it).
    pub flags: i32,
    /// tret\[0\] time of maximum, then contacts etc. (manual 8).
    pub tret: [f64; 10],
}

/// Eclipse or occultation seen from one place.
#[derive(Debug, Clone, PartialEq)]
pub struct EclipseLocal {
    /// Eclipse type, SE_ECL_* bits.
    pub flags: i32,
    /// tret\[0\] time of maximum, \[1\] first contact ... (manual 8).
    pub tret: [f64; 10],
    /// Attributes: magnitude, obscuration, ... (manual 8).
    pub attr: [f64; 20],
}

/// Attributes of an eclipse at a given time.
#[derive(Debug, Clone, PartialEq)]
pub struct EclipseAttr {
    /// Eclipse type, SE_ECL_* bits (0 if no eclipse at that time).
    pub flags: i32,
    /// Attributes (manual 8).
    pub attr: [f64; 20],
}

/// Geographic position of the maximum of an eclipse.
#[derive(Debug, Clone, PartialEq)]
pub struct EclipseWhere {
    /// Eclipse type, SE_ECL_* bits.
    pub flags: i32,
    /// geopos\[0\] longitude, \[1\] latitude of the maximum, \[2..9\] limits of
    /// umbra and penumbra (manual 8).
    pub geopos: [f64; 10],
    /// Attributes (manual 8).
    pub attr: [f64; 20],
}

// C parameter `backward` of the occultation searches: 1 for backward, plus
// SE_ECL_ONE_TRY for one conjunction only (manual 8.6, swetest.c:3582)
fn occult_backward(backward: bool, one_try: bool) -> i32 {
    let mut b = backward as i32;
    if one_try {
        b |= sys::SE_ECL_ONE_TRY;
    }
    b
}

/// # Eclipses and occultations
///
/// Rarely needed in astrology programs.
impl Context {
    /// Next solar eclipse anywhere on Earth (`swe_ctx_sol_eclipse_when_glob`);
    /// `ecl_type` SE_ECL_* or 0 for any.
    pub fn sol_eclipse_when_glob(&mut self, jd_start: f64, flags: i32, ecl_type: i32, backward: bool) -> Result<EclipseWhen> {
        let mut t = buf();
        let mut e = serr();
        let ret = unsafe { sys::swe_ctx_sol_eclipse_when_glob(self.as_ptr(), jd_start, flags, ecl_type, t.as_mut_ptr(), backward as i32, e.as_mut_ptr()) };
        check(ret, &e)?;
        Ok(EclipseWhen { flags: ret, tret: head(&t) })
    }

    /// Next solar eclipse visible at `geopos` = [longitude, latitude,
    /// altitude in m] (`swe_ctx_sol_eclipse_when_loc`).
    pub fn sol_eclipse_when_loc(&mut self, jd_start: f64, flags: i32, geopos: [f64; 3], backward: bool) -> Result<EclipseLocal> {
        let mut g = pad(&geopos);
        let (mut t, mut a) = (buf(), buf());
        let mut e = serr();
        let ret = unsafe { sys::swe_ctx_sol_eclipse_when_loc(self.as_ptr(), jd_start, flags, g.as_mut_ptr(), t.as_mut_ptr(), a.as_mut_ptr(), backward as i32, e.as_mut_ptr()) };
        check(ret, &e)?;
        Ok(EclipseLocal { flags: ret, tret: head(&t), attr: head(&a) })
    }

    /// Where the solar eclipse at `jd_ut` is maximal (`swe_ctx_sol_eclipse_where`).
    pub fn sol_eclipse_where(&mut self, jd_ut: f64, flags: i32) -> Result<EclipseWhere> {
        let (mut g, mut a) = (buf(), buf());
        let mut e = serr();
        let ret = unsafe { sys::swe_ctx_sol_eclipse_where(self.as_ptr(), jd_ut, flags, g.as_mut_ptr(), a.as_mut_ptr(), e.as_mut_ptr()) };
        check(ret, &e)?;
        Ok(EclipseWhere { flags: ret, geopos: head(&g), attr: head(&a) })
    }

    /// Attributes of a solar eclipse at `jd_ut` and `geopos`
    /// (`swe_ctx_sol_eclipse_how`).
    pub fn sol_eclipse_how(&mut self, jd_ut: f64, flags: i32, geopos: [f64; 3]) -> Result<EclipseAttr> {
        let mut g = pad(&geopos);
        let mut a = buf();
        let mut e = serr();
        let ret = unsafe { sys::swe_ctx_sol_eclipse_how(self.as_ptr(), jd_ut, flags, g.as_mut_ptr(), a.as_mut_ptr(), e.as_mut_ptr()) };
        check(ret, &e)?;
        Ok(EclipseAttr { flags: ret, attr: head(&a) })
    }

    /// Next lunar eclipse (`swe_ctx_lun_eclipse_when`).
    pub fn lun_eclipse_when(&mut self, jd_start: f64, flags: i32, ecl_type: i32, backward: bool) -> Result<EclipseWhen> {
        let mut t = buf();
        let mut e = serr();
        let ret = unsafe { sys::swe_ctx_lun_eclipse_when(self.as_ptr(), jd_start, flags, ecl_type, t.as_mut_ptr(), backward as i32, e.as_mut_ptr()) };
        check(ret, &e)?;
        Ok(EclipseWhen { flags: ret, tret: head(&t) })
    }

    /// Next lunar eclipse visible at `geopos` (`swe_ctx_lun_eclipse_when_loc`).
    pub fn lun_eclipse_when_loc(&mut self, jd_start: f64, flags: i32, geopos: [f64; 3], backward: bool) -> Result<EclipseLocal> {
        let mut g = pad(&geopos);
        let (mut t, mut a) = (buf(), buf());
        let mut e = serr();
        let ret = unsafe { sys::swe_ctx_lun_eclipse_when_loc(self.as_ptr(), jd_start, flags, g.as_mut_ptr(), t.as_mut_ptr(), a.as_mut_ptr(), backward as i32, e.as_mut_ptr()) };
        check(ret, &e)?;
        Ok(EclipseLocal { flags: ret, tret: head(&t), attr: head(&a) })
    }

    /// Attributes of a lunar eclipse at `jd_ut` (`swe_ctx_lun_eclipse_how`).
    pub fn lun_eclipse_how(&mut self, jd_ut: f64, flags: i32, geopos: [f64; 3]) -> Result<EclipseAttr> {
        let mut g = pad(&geopos);
        let mut a = buf();
        let mut e = serr();
        let ret = unsafe { sys::swe_ctx_lun_eclipse_how(self.as_ptr(), jd_ut, flags, g.as_mut_ptr(), a.as_mut_ptr(), e.as_mut_ptr()) };
        check(ret, &e)?;
        Ok(EclipseAttr { flags: ret, attr: head(&a) })
    }

    /// Next occultation of a body or star (None: use `body`) by the Moon,
    /// anywhere on Earth (`swe_ctx_lun_occult_when_glob`).
    ///
    /// `one_try` adds SE_ECL_ONE_TRY to the C parameter `backward` (manual
    /// 8.6): only the next conjunction of the Moon with the object is
    /// tested; `flags` 0 in the result means no occultation there, and
    /// tret\[0\] is the time of that conjunction. Without it the search runs
    /// until it finds an occultation, for objects that are rarely or never
    /// occulted possibly to the end of the ephemeris; the manual asks for
    /// SE_ECL_ONE_TRY unless one is sure that events occur.
    #[allow(clippy::too_many_arguments)]
    pub fn lun_occult_when_glob(&mut self, jd_start: f64, body: i32, star: Option<&str>, flags: i32, ecl_type: i32, backward: bool, one_try: bool) -> Result<EclipseWhen> {
        let mut s = opt_star_buf(star)?;
        let mut t = buf();
        let mut e = serr();
        let back = occult_backward(backward, one_try);
        let ret = unsafe {
            sys::swe_ctx_lun_occult_when_glob(self.as_ptr(), jd_start, body, opt_ptr(&mut s), flags, ecl_type, t.as_mut_ptr(), back, e.as_mut_ptr())
        };
        check(ret, &e)?;
        Ok(EclipseWhen { flags: ret, tret: head(&t) })
    }

    /// Next occultation by the Moon visible at `geopos`
    /// (`swe_ctx_lun_occult_when_loc`); `one_try` as in
    /// [`Context::lun_occult_when_glob`]: `flags` 0 in the result means no
    /// occultation at the next conjunction, tret\[0\] is then the time of
    /// closest conjunction (manual 8.6).
    #[allow(clippy::too_many_arguments)]
    pub fn lun_occult_when_loc(&mut self, jd_start: f64, body: i32, star: Option<&str>, flags: i32, geopos: [f64; 3], backward: bool, one_try: bool) -> Result<EclipseLocal> {
        let mut s = opt_star_buf(star)?;
        let mut g = pad(&geopos);
        let (mut t, mut a) = (buf(), buf());
        let mut e = serr();
        let back = occult_backward(backward, one_try);
        let ret = unsafe {
            sys::swe_ctx_lun_occult_when_loc(self.as_ptr(), jd_start, body, opt_ptr(&mut s), flags, g.as_mut_ptr(), t.as_mut_ptr(), a.as_mut_ptr(), back, e.as_mut_ptr())
        };
        check(ret, &e)?;
        Ok(EclipseLocal { flags: ret, tret: head(&t), attr: head(&a) })
    }

    /// Where an occultation by the Moon at `jd_ut` is maximal
    /// (`swe_ctx_lun_occult_where`).
    pub fn lun_occult_where(&mut self, jd_ut: f64, body: i32, star: Option<&str>, flags: i32) -> Result<EclipseWhere> {
        let mut s = opt_star_buf(star)?;
        let (mut g, mut a) = (buf(), buf());
        let mut e = serr();
        let ret = unsafe { sys::swe_ctx_lun_occult_where(self.as_ptr(), jd_ut, body, opt_ptr(&mut s), flags, g.as_mut_ptr(), a.as_mut_ptr(), e.as_mut_ptr()) };
        check(ret, &e)?;
        Ok(EclipseWhere { flags: ret, geopos: head(&g), attr: head(&a) })
    }
}
