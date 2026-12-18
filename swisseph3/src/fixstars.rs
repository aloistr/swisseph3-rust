// Fixed stars (manual chapter 6).
use crate::util::*;
use crate::{sys, Calc, Context, Result, Star, StarMag};

/// # Fixed stars
///
/// Rarely needed in astrology programs.
impl Context {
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

}
