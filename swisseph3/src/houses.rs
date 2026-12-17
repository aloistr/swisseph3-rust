// Houses, house positions, Gauquelin sectors (manual chapters 15, 16).
use crate::util::*;
use crate::{sys, Context, Result};
use std::os::raw::c_int;

/// House cusps and angles.
#[derive(Debug, Clone, PartialEq)]
pub struct Houses {
    /// Cusps numbered as in the C library: `cusps\[1\]` is house 1 ...
    /// `cusps\[12\]` is house 12, `cusps\[0\]` is 0 (13 elements; with
    /// house system 'G' 37 elements, sectors 1 .. 36 in \[1\] .. \[36\]).
    pub cusps: Vec<f64>,
    /// ascmc\[0\] Ascendant, \[1\] MC, \[2\] ARMC, \[3\] Vertex, \[4\] equatorial
    /// ascendant, \[5\] co-ascendant Koch, \[6\] co-ascendant Munkasey,
    /// \[7\] polar ascendant Munkasey (manual, swe_houses).
    pub ascmc: [f64; 10],
    /// True if the library could not compute the system asked (e.g.
    /// Placidus or Koch beyond the polar circle) and returned Porphyry
    /// cusps instead (C return code ERR, manual, swe_houses).
    pub porphyry_fallback: bool,
}

/// House cusps and angles with their speeds (`swe_houses_ex2`).
#[derive(Debug, Clone, PartialEq)]
pub struct HousesSpeed {
    /// Cusps and angles as in [`Houses`].
    pub houses: Houses,
    /// Speeds of the cusps, numbered as `houses.cusps` (degrees per day).
    pub cusp_speed: Vec<f64>,
    /// Speeds of the angles, same order as `houses.ascmc`.
    pub ascmc_speed: [f64; 10],
    /// Message of the library, if any.
    pub message: Option<String>,
}

// number of cusps for a house system: 36 for Gauquelin sectors; the
// returned vectors have one more element, [0] = 0 as in the C array
fn ncusps(hsys: char) -> usize {
    if hsys == 'G' {
        36
    } else {
        12
    }
}

// cusps [0] .. [n] as in C, with [0] set to 0 (manual 15: cusps[0] = 0)
fn c_cusps(b: &Buf, hsys: char) -> Vec<f64> {
    let mut v = b[0..=ncusps(hsys)].to_vec();
    v[0] = 0.0;
    v
}

fn make_houses(cusps: &Buf, ascmc: &Buf, hsys: char, ret: c_int) -> Houses {
    Houses {
        cusps: c_cusps(cusps, hsys),
        ascmc: head(ascmc),
        porphyry_fallback: ret < 0,
    }
}

impl Context {
    /// House cusps and angles (`swe_ctx_houses`). `hsys` is the house
    /// system letter, e.g. 'P' Placidus, 'K' Koch, 'W' whole sign.
    pub fn houses(&mut self, jd_ut: f64, geolat: f64, geolon: f64, hsys: char) -> Houses {
        let (mut c, mut a) = (buf(), buf());
        let ret = unsafe { sys::swe_ctx_houses(self.as_ptr(), jd_ut, geolat, geolon, hsys as c_int, c.as_mut_ptr(), a.as_mut_ptr()) };
        make_houses(&c, &a, hsys, ret)
    }

    /// House cusps and angles with flags, e.g. SEFLG_SIDEREAL
    /// (`swe_ctx_houses_ex`).
    pub fn houses_ex(&mut self, jd_ut: f64, flags: i32, geolat: f64, geolon: f64, hsys: char) -> Houses {
        let (mut c, mut a) = (buf(), buf());
        let ret = unsafe { sys::swe_ctx_houses_ex(self.as_ptr(), jd_ut, flags, geolat, geolon, hsys as c_int, c.as_mut_ptr(), a.as_mut_ptr()) };
        make_houses(&c, &a, hsys, ret)
    }

    /// House cusps and angles with their speeds (`swe_ctx_houses_ex2`).
    pub fn houses_ex2(&mut self, jd_ut: f64, flags: i32, geolat: f64, geolon: f64, hsys: char) -> HousesSpeed {
        let (mut c, mut a, mut cs, mut as_) = (buf(), buf(), buf(), buf());
        let mut e = serr();
        let ret = unsafe {
            sys::swe_ctx_houses_ex2(self.as_ptr(), jd_ut, flags, geolat, geolon, hsys as c_int, c.as_mut_ptr(), a.as_mut_ptr(), cs.as_mut_ptr(), as_.as_mut_ptr(), e.as_mut_ptr())
        };
        HousesSpeed {
            houses: make_houses(&c, &a, hsys, ret),
            cusp_speed: c_cusps(&cs, hsys),
            ascmc_speed: head(&as_),
            message: buf_text(&e),
        }
    }

    /// House cusps from ARMC, latitude and obliquity `eps`
    /// (`swe_ctx_houses_armc`).
    pub fn houses_armc(&mut self, armc: f64, geolat: f64, eps: f64, hsys: char) -> Houses {
        let (mut c, mut a) = (buf(), buf());
        let ret = unsafe { sys::swe_ctx_houses_armc(self.as_ptr(), armc, geolat, eps, hsys as c_int, c.as_mut_ptr(), a.as_mut_ptr()) };
        make_houses(&c, &a, hsys, ret)
    }

    /// House cusps from ARMC with speeds (`swe_ctx_houses_armc_ex2`).
    pub fn houses_armc_ex2(&mut self, armc: f64, geolat: f64, eps: f64, hsys: char) -> HousesSpeed {
        let (mut c, mut a, mut cs, mut as_) = (buf(), buf(), buf(), buf());
        let mut e = serr();
        let ret = unsafe {
            sys::swe_ctx_houses_armc_ex2(self.as_ptr(), armc, geolat, eps, hsys as c_int, c.as_mut_ptr(), a.as_mut_ptr(), cs.as_mut_ptr(), as_.as_mut_ptr(), e.as_mut_ptr())
        };
        HousesSpeed {
            houses: make_houses(&c, &a, hsys, ret),
            cusp_speed: c_cusps(&cs, hsys),
            ascmc_speed: head(&as_),
            message: buf_text(&e),
        }
    }

    /// House position of a body with ecliptic longitude and latitude
    /// `xpin` (`swe_ctx_house_pos`): 1.0 .. 12.999 (1.0 .. 36.999 for 'G').
    /// Returns the value and the message of the library, if any; with Koch
    /// houses the value can be 0 if the position cannot be computed (manual 16).
    pub fn house_pos(&mut self, armc: f64, geolat: f64, eps: f64, hsys: char, xpin: [f64; 2]) -> (f64, Option<String>) {
        let mut x = pad(&xpin);
        let mut e = serr();
        let v = unsafe { sys::swe_ctx_house_pos(self.as_ptr(), armc, geolat, eps, hsys as c_int, x.as_mut_ptr(), e.as_mut_ptr()) };
        (v, buf_text(&e))
    }

    /// Gauquelin sector position of a body or star (`swe_ctx_gauquelin_sector`);
    /// `star` None uses `body`; `imeth` 0..5 (manual 16.1); `geopos` =
    /// [longitude, latitude, altitude in m].
    #[allow(clippy::too_many_arguments)]
    pub fn gauquelin_sector(&mut self, jd_ut: f64, body: i32, star: Option<&str>, flags: i32, imeth: i32, geopos: [f64; 3], atpress: f64, attemp: f64) -> Result<f64> {
        let mut s = opt_star_buf(star)?;
        let mut g = pad(&geopos);
        let mut dgsect = buf();
        let mut e = serr();
        let ret = unsafe {
            sys::swe_ctx_gauquelin_sector(self.as_ptr(), jd_ut, body, opt_ptr(&mut s), flags, imeth, g.as_mut_ptr(), atpress, attemp, dgsect.as_mut_ptr(), e.as_mut_ptr())
        };
        check(ret, &e)?;
        Ok(dgsect[0])
    }
}
