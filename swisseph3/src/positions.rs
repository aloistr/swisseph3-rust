// Positions: planets, fixed stars, ayanamsa, phenomena, nodes and apsides,
// orbital elements, ephemeris file data (manual chapters 2-3, 6-7, 8.13).
use crate::util::*;
use crate::{sys, Calc, Context, Result};
use std::os::raw::c_int;

/// Result of a fixed star calculation.
#[derive(Debug, Clone, PartialEq)]
pub struct Star {
    /// Star name as returned by the library ("traditional name,nomenclature").
    pub name: String,
    /// Position of the star.
    pub calc: Calc,
}

/// Magnitude of a fixed star.
#[derive(Debug, Clone, PartialEq)]
pub struct StarMag {
    /// Star name as returned by the library.
    pub name: String,
    /// Visual magnitude.
    pub mag: f64,
}

/// Nodes and apsides of a body (`swe_nod_aps`): four positions of 6 doubles
/// each, like `xx` of `swe_calc`.
#[derive(Debug, Clone, PartialEq)]
pub struct NodAps {
    /// Ascending node.
    pub asc: [f64; 6],
    /// Descending node.
    pub dsc: [f64; 6],
    /// Perihelion.
    pub peri: [f64; 6],
    /// Aphelion (or second focal point with SE_NODBIT_FOPOINT).
    pub aphe: [f64; 6],
    /// Warning text of the library, if any.
    pub warning: Option<String>,
}

/// Data of an ephemeris file used in the last calculation
/// (`swe_get_current_file_data`).
#[derive(Debug, Clone, PartialEq)]
pub struct FileData {
    /// Path of the file, or the name of the built-in ephemeris.
    pub path: String,
    /// Start date of the file (Julian day).
    pub tfstart: f64,
    /// End date of the file (Julian day).
    pub tfend: f64,
    /// JPL ephemeris number the file was derived from.
    pub denum: i32,
}

/// # Sidereal zodiac, other positions, nodes and apsides
///
/// Sidereal positions: [`Context::set_sid_mode`] and the flag
/// `SEFLG_SIDEREAL`. Topocentric positions: [`Context::set_topo`] and
/// `SEFLG_TOPOCTR`; heliocentric: `SEFLG_HELCTR`.
impl Context {
    /// Sidereal mode (ayanamsa) for SEFLG_SIDEREAL (`swe_ctx_set_sid_mode`);
    /// `t0` and `ayan_t0` are used only with SE_SIDM_USER.
    pub fn set_sid_mode(&mut self, sid_mode: i32, t0: f64, ayan_t0: f64) {
        unsafe { sys::swe_ctx_set_sid_mode(self.as_ptr(), sid_mode, t0, ayan_t0) };
    }

    /// Geographic position of the observer for SEFLG_TOPOCTR
    /// (`swe_ctx_set_topo`): longitude and latitude in degrees, altitude in m.
    pub fn set_topo(&mut self, geolon: f64, geolat: f64, geoalt: f64) {
        unsafe { sys::swe_ctx_set_topo(self.as_ptr(), geolon, geolat, geoalt) };
    }

    // common part of the calc functions
    pub(crate) fn calc_common(&mut self, jd: f64, body: i32, flags: i32, ut: bool) -> Result<Calc> {
        let mut xx = buf();
        let mut e = serr();
        let ret = unsafe {
            if ut {
                sys::swe_ctx_calc_ut(self.as_ptr(), jd, body, flags, xx.as_mut_ptr(), e.as_mut_ptr())
            } else {
                sys::swe_ctx_calc(self.as_ptr(), jd, body as c_int, flags, xx.as_mut_ptr(), e.as_mut_ptr())
            }
        };
        let warning = check(ret, &e)?;
        Ok(Calc { xx: head(&xx), retflag: ret, warning })
    }

    /// Position of a body for a Julian day in Terrestrial Time (`swe_ctx_calc`).
    pub fn calc(&mut self, jd_et: f64, body: i32, flags: i32) -> Result<Calc> {
        self.calc_common(jd_et, body, flags, false)
    }

    /// Planetocentric position of `body` as seen from `center`, Julian day
    /// in TT (`swe_ctx_calc_pctr`).
    pub fn calc_pctr(&mut self, jd_et: f64, body: i32, center: i32, flags: i32) -> Result<Calc> {
        let mut xx = buf();
        let mut e = serr();
        let ret = unsafe { sys::swe_ctx_calc_pctr(self.as_ptr(), jd_et, body, center, flags, xx.as_mut_ptr(), e.as_mut_ptr()) };
        let warning = check(ret, &e)?;
        Ok(Calc { xx: head(&xx), retflag: ret, warning })
    }

    /// Ayanamsa of the current sidereal mode, Julian day in UT
    /// (`swe_ctx_get_ayanamsa_ex_ut`); `flags` select the ephemeris and
    /// SEFLG_NONUT.
    pub fn get_ayanamsa_ex_ut(&mut self, jd_ut: f64, flags: i32) -> Result<f64> {
        let mut daya = 0.0f64;
        let mut e = serr();
        let ret = unsafe { sys::swe_ctx_get_ayanamsa_ex_ut(self.as_ptr(), jd_ut, flags, &mut daya, e.as_mut_ptr()) };
        check(ret, &e)?;
        Ok(daya)
    }

    /// Ayanamsa of the current sidereal mode, Julian day in TT
    /// (`swe_ctx_get_ayanamsa_ex`).
    pub fn get_ayanamsa_ex(&mut self, jd_et: f64, flags: i32) -> Result<f64> {
        let mut daya = 0.0f64;
        let mut e = serr();
        let ret = unsafe { sys::swe_ctx_get_ayanamsa_ex(self.as_ptr(), jd_et, flags, &mut daya, e.as_mut_ptr()) };
        check(ret, &e)?;
        Ok(daya)
    }

    /// Ayanamsa without nutation, Julian day in UT (`swe_ctx_get_ayanamsa_ut`).
    pub fn get_ayanamsa_ut(&mut self, jd_ut: f64) -> f64 {
        unsafe { sys::swe_ctx_get_ayanamsa_ut(self.as_ptr(), jd_ut) }
    }

    /// Ayanamsa without nutation, Julian day in TT (`swe_ctx_get_ayanamsa`).
    pub fn get_ayanamsa(&mut self, jd_et: f64) -> f64 {
        unsafe { sys::swe_ctx_get_ayanamsa(self.as_ptr(), jd_et) }
    }

    // common part of pheno and pheno_ut
    fn pheno_common(&mut self, jd: f64, body: i32, flags: i32, ut: bool) -> Result<[f64; 20]> {
        let mut attr = buf();
        let mut e = serr();
        let ret = unsafe {
            if ut {
                sys::swe_ctx_pheno_ut(self.as_ptr(), jd, body, flags, attr.as_mut_ptr(), e.as_mut_ptr())
            } else {
                sys::swe_ctx_pheno(self.as_ptr(), jd, body, flags, attr.as_mut_ptr(), e.as_mut_ptr())
            }
        };
        check(ret, &e)?;
        Ok(head(&attr))
    }

    /// Phenomena of a body, Julian day in UT (`swe_ctx_pheno_ut`): attr\[0\]
    /// phase angle, \[1\] phase, \[2\] elongation, \[3\] apparent diameter,
    /// \[4\] apparent magnitude (manual 8.13).
    pub fn pheno_ut(&mut self, jd_ut: f64, body: i32, flags: i32) -> Result<[f64; 20]> {
        self.pheno_common(jd_ut, body, flags, true)
    }

    /// Phenomena of a body, Julian day in TT (`swe_ctx_pheno`).
    pub fn pheno(&mut self, jd_et: f64, body: i32, flags: i32) -> Result<[f64; 20]> {
        self.pheno_common(jd_et, body, flags, false)
    }

    // common part of nod_aps and nod_aps_ut
    fn nod_aps_common(&mut self, jd: f64, body: i32, flags: i32, method: i32, ut: bool) -> Result<NodAps> {
        let (mut a, mut d, mut p, mut h) = (buf(), buf(), buf(), buf());
        let mut e = serr();
        let ret = unsafe {
            if ut {
                sys::swe_ctx_nod_aps_ut(self.as_ptr(), jd, body, flags, method, a.as_mut_ptr(), d.as_mut_ptr(), p.as_mut_ptr(), h.as_mut_ptr(), e.as_mut_ptr())
            } else {
                sys::swe_ctx_nod_aps(self.as_ptr(), jd, body, flags, method, a.as_mut_ptr(), d.as_mut_ptr(), p.as_mut_ptr(), h.as_mut_ptr(), e.as_mut_ptr())
            }
        };
        let warning = check(ret, &e)?;
        Ok(NodAps { asc: head(&a), dsc: head(&d), peri: head(&p), aphe: head(&h), warning })
    }

    /// Nodes and apsides, Julian day in UT (`swe_ctx_nod_aps_ut`);
    /// `method` is a combination of SE_NODBIT_* (manual 7.1).
    pub fn nod_aps_ut(&mut self, jd_ut: f64, body: i32, flags: i32, method: i32) -> Result<NodAps> {
        self.nod_aps_common(jd_ut, body, flags, method, true)
    }

    /// Nodes and apsides, Julian day in TT (`swe_ctx_nod_aps`).
    pub fn nod_aps(&mut self, jd_et: f64, body: i32, flags: i32, method: i32) -> Result<NodAps> {
        self.nod_aps_common(jd_et, body, flags, method, false)
    }

    /// Osculating orbital elements, Julian day in TT
    /// (`swe_ctx_get_orbital_elements`); dret\[0\] semimajor axis,
    /// \[1\] eccentricity, \[2\] inclination, ... \[16\] aphelion distance (manual 7.2).
    pub fn get_orbital_elements(&mut self, jd_et: f64, body: i32, flags: i32) -> Result<[f64; 50]> {
        let mut dret = buf();
        let mut e = serr();
        let ret = unsafe { sys::swe_ctx_get_orbital_elements(self.as_ptr(), jd_et, body, flags, dret.as_mut_ptr(), e.as_mut_ptr()) };
        check(ret, &e)?;
        Ok(head(&dret))
    }

    /// Maximum, minimum and current true distance of a body from the Earth,
    /// Julian day in TT (`swe_ctx_orbit_max_min_true_distance`):
    /// (dmax, dmin, dtrue).
    pub fn orbit_max_min_true_distance(&mut self, jd_et: f64, body: i32, flags: i32) -> Result<(f64, f64, f64)> {
        let (mut dmax, mut dmin, mut dtrue) = (0.0f64, 0.0f64, 0.0f64);
        let mut e = serr();
        let ret = unsafe { sys::swe_ctx_orbit_max_min_true_distance(self.as_ptr(), jd_et, body, flags, &mut dmax, &mut dmin, &mut dtrue, e.as_mut_ptr()) };
        check(ret, &e)?;
        Ok((dmax, dmin, dtrue))
    }

    /// Data of the ephemeris file used in the last calculation
    /// (`swe_ctx_get_current_file_data`); `ifno` 0 planet file, 3 asteroid
    /// file, 4 star file (manual 2.7). None if there are no data.
    pub fn get_current_file_data(&mut self, ifno: i32) -> Option<FileData> {
        let (mut tfstart, mut tfend, mut denum) = (0.0f64, 0.0f64, 0 as c_int);
        let p = unsafe { sys::swe_ctx_get_current_file_data(self.as_ptr(), ifno, &mut tfstart, &mut tfend, &mut denum) };
        let path = ptr_text(p)?;
        Some(FileData { path, tfstart, tfend, denum })
    }

    /// JPL ephemeris number of the ephemeris in use (`swe_ctx_get_denum`).
    pub fn get_denum(&mut self) -> i32 {
        unsafe { sys::swe_ctx_get_denum(self.as_ptr()) }
    }
}
