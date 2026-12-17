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

impl Context {
    // common part of the calc functions
    fn calc_common(&mut self, jd: f64, body: i32, flags: i32, ut: bool) -> Result<Calc> {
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

    /// Position of a body for a Julian day in Universal Time (`swe_ctx_calc_ut`).
    pub fn calc_ut(&mut self, jd_ut: f64, body: i32, flags: i32) -> Result<Calc> {
        self.calc_common(jd_ut, body, flags, true)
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

    // common part of the four fixed star functions; kind: 1 = fixstar,
    // 2 = fixstar_ut, 3 = fixstar2, 4 = fixstar2_ut
    fn fixstar_common(&mut self, star: &str, jd: f64, flags: i32, kind: i32) -> Result<Star> {
        let mut s = star_buf(star)?;
        let mut xx = buf();
        let mut e = serr();
        let ctx = self.as_ptr();
        let (sp, xp, ep) = (s.as_mut_ptr(), xx.as_mut_ptr(), e.as_mut_ptr());
        let ret = unsafe {
            match kind {
                1 => sys::swe_ctx_fixstar(ctx, sp, jd, flags, xp, ep),
                2 => sys::swe_ctx_fixstar_ut(ctx, sp, jd, flags, xp, ep),
                3 => sys::swe_ctx_fixstar2(ctx, sp, jd, flags, xp, ep),
                _ => sys::swe_ctx_fixstar2_ut(ctx, sp, jd, flags, xp, ep),
            }
        };
        let warning = check(ret, &e)?;
        Ok(Star {
            name: buf_text(&s).unwrap_or_default(),
            calc: Calc { xx: head(&xx), retflag: ret, warning },
        })
    }

    /// Fixed star, Julian day in TT (`swe_ctx_fixstar`). `star` is a name,
    /// a nomenclature (",alTau") or a line number in the star file.
    pub fn fixstar(&mut self, star: &str, jd_et: f64, flags: i32) -> Result<Star> {
        self.fixstar_common(star, jd_et, flags, 1)
    }

    /// Fixed star, Julian day in UT (`swe_ctx_fixstar_ut`).
    pub fn fixstar_ut(&mut self, star: &str, jd_ut: f64, flags: i32) -> Result<Star> {
        self.fixstar_common(star, jd_ut, flags, 2)
    }

    /// Fixed star, Julian day in TT (`swe_ctx_fixstar2`, faster search).
    pub fn fixstar2(&mut self, star: &str, jd_et: f64, flags: i32) -> Result<Star> {
        self.fixstar_common(star, jd_et, flags, 3)
    }

    /// Fixed star, Julian day in UT (`swe_ctx_fixstar2_ut`, faster search).
    pub fn fixstar2_ut(&mut self, star: &str, jd_ut: f64, flags: i32) -> Result<Star> {
        self.fixstar_common(star, jd_ut, flags, 4)
    }

    // common part of fixstar_mag and fixstar2_mag
    fn fixstar_mag_common(&mut self, star: &str, two: bool) -> Result<StarMag> {
        let mut s = star_buf(star)?;
        let mut mag = 0.0f64;
        let mut e = serr();
        let ret = unsafe {
            if two {
                sys::swe_ctx_fixstar2_mag(self.as_ptr(), s.as_mut_ptr(), &mut mag, e.as_mut_ptr())
            } else {
                sys::swe_ctx_fixstar_mag(self.as_ptr(), s.as_mut_ptr(), &mut mag, e.as_mut_ptr())
            }
        };
        check(ret, &e)?;
        Ok(StarMag { name: buf_text(&s).unwrap_or_default(), mag })
    }

    /// Magnitude of a fixed star (`swe_ctx_fixstar_mag`).
    pub fn fixstar_mag(&mut self, star: &str) -> Result<StarMag> {
        self.fixstar_mag_common(star, false)
    }

    /// Magnitude of a fixed star (`swe_ctx_fixstar2_mag`).
    pub fn fixstar2_mag(&mut self, star: &str) -> Result<StarMag> {
        self.fixstar_mag_common(star, true)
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
