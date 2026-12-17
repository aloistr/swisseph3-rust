//! Swiss Ephemeris 3 (Astrodienst), safe Rust API.
//!
//! The central type is [`Context`]: one complete, independent state of the
//! library (ephemeris path, observer, sidereal mode, open files, cached
//! positions), wrapping the C context `swe_ctx` of SE 3.01.00 and later.
//! A `Context` is `Send` but not `Sync`: it can move to another thread, and
//! each thread that computes in parallel uses its own `Context`. No global
//! lock is involved. The classic C functions with a per-thread state are
//! deliberately not offered; only the functions without state (manual 20.2)
//! are plain functions of this crate.
//!
//! ```
//! use swisseph3::{sys, Context};
//! let mut ctx = Context::new().unwrap();
//! let jd = swisseph3::julday(2000, 1, 1, 12.0, true);
//! let sun = ctx.calc_ut(jd, sys::SE_SUN, sys::SEFLG_SPEED).unwrap();
//! println!("Sun {:.7}", sun.xx[0]);
//! ```
//!
//! Constants (bodies `SE_*`, flags `SEFLG_*`, sidereal modes `SE_SIDM_*`,
//! eclipse types `SE_ECL_*`, rise/set `SE_CALC_*`, ...) are those of the C
//! header `swephexp.h`, available as [`sys`]`::NAME`. Each method names the
//! C function it calls; the manual of that function applies:
//! <https://www.astro.com/swisseph/swephprg3.htm>
//!
//! Not wrapped (reachable through [`Context::as_ptr`] and [`sys`]): the
//! functions marked "secret" in swephexp.h (`swe_ctx_heliacal_angle`,
//! `swe_ctx_topo_arcus_visionis`, `swe_ctx_set_astro_models`,
//! `swe_ctx_get_astro_models`).
#![warn(missing_docs)]
use std::fmt;
use std::os::raw::c_char;
use std::ptr::NonNull;

/// The raw C API (crate `swisseph3-sys`): constants and `unsafe` functions.
pub use swisseph3_sys as sys;

mod crossings;
mod eclipses;
mod heliacal;
mod houses;
mod positions;
mod risetrans;
mod stateless;
mod time;
mod util;

pub use eclipses::{EclipseAttr, EclipseLocal, EclipseWhen, EclipseWhere};
pub use heliacal::VisLimit;
pub use houses::{Houses, HousesSpeed};
pub use positions::{FileData, NodAps, Star, StarMag};
pub use stateless::*;
pub use time::{DateTime, SplitDeg};

use util::*;

/// Error returned by the C library (return code < 0 and its message).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    /// C return code (ERR = -1 in most functions).
    pub code: i32,
    /// Text the C library wrote into `serr`, or a text of this crate.
    pub message: String,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "swisseph3 error {}: {}", self.code, self.message)
    }
}

impl std::error::Error for Error {}

/// Result type of this crate.
pub type Result<T> = std::result::Result<T, Error>;

/// Result of a position calculation (`swe_calc`, `swe_calc_ut`, fixed stars).
#[derive(Debug, Clone, PartialEq)]
pub struct Calc {
    /// The six values of `xx`: by default longitude, latitude, distance and
    /// their speeds; other meanings with SEFLG_EQUATORIAL, SEFLG_XYZ, SEFLG_RADIANS.
    pub xx: [f64; 6],
    /// Flags actually used by the library (may differ from the flags asked,
    /// e.g. when it fell back to another ephemeris).
    pub retflag: i32,
    /// Warning text of the library (e.g. ephemeris file not found), if any.
    pub warning: Option<String>,
}

/// One independent state of the Swiss Ephemeris (C `swe_ctx`).
///
/// Created with [`Context::new`], freed automatically (`swe_ctx_free`) when
/// dropped. Methods take `&mut self` because every computation may change
/// the state (open files, caches).
pub struct Context {
    ptr: NonNull<sys::swe_ctx>,
}

// A context is independent of all other contexts and must not be used by
// two threads at the same time; it may be created in one thread and used in
// another (manual 20.3): Send, not Sync.
unsafe impl Send for Context {}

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

    /// The raw C context, for calling functions of [`sys`] not wrapped here.
    /// The pointer stays owned by this `Context`; do not free it.
    pub fn as_ptr(&mut self) -> *mut sys::swe_ctx {
        self.ptr.as_ptr()
    }

    /// Closes the files of the context and frees its caches
    /// (`swe_ctx_close`); the context stays usable. As the manual (20.1)
    /// asks, the default ephemeris path is set again afterwards; call
    /// [`Context::set_ephe_path`] again for another directory.
    pub fn close(&mut self) {
        unsafe {
            sys::swe_ctx_close(self.as_ptr());
            sys::swe_ctx_set_ephe_path(self.as_ptr(), std::ptr::null());
        }
    }

    /// Directory (or list of directories) of the ephemeris files
    /// (`swe_ctx_set_ephe_path`).
    pub fn set_ephe_path(&mut self, path: &str) -> Result<()> {
        let p = c_string(path, "path")?;
        unsafe { sys::swe_ctx_set_ephe_path(self.as_ptr(), p.as_ptr()) };
        Ok(())
    }

    /// Name of the JPL ephemeris file for SEFLG_JPLEPH (`swe_ctx_set_jpl_file`).
    pub fn set_jpl_file(&mut self, fname: &str) -> Result<()> {
        let f = c_string(fname, "file name")?;
        unsafe { sys::swe_ctx_set_jpl_file(self.as_ptr(), f.as_ptr()) };
        Ok(())
    }

    /// Geographic position of the observer for SEFLG_TOPOCTR
    /// (`swe_ctx_set_topo`): longitude and latitude in degrees, altitude in m.
    pub fn set_topo(&mut self, geolon: f64, geolat: f64, geoalt: f64) {
        unsafe { sys::swe_ctx_set_topo(self.as_ptr(), geolon, geolat, geoalt) };
    }

    /// Sidereal mode (ayanamsa) for SEFLG_SIDEREAL (`swe_ctx_set_sid_mode`);
    /// `t0` and `ayan_t0` are used only with SE_SIDM_USER.
    pub fn set_sid_mode(&mut self, sid_mode: i32, t0: f64, ayan_t0: f64) {
        unsafe { sys::swe_ctx_set_sid_mode(self.as_ptr(), sid_mode, t0, ayan_t0) };
    }

    /// Name of a body (`swe_ctx_get_planet_name`).
    pub fn get_planet_name(&mut self, body: i32) -> String {
        let mut b = [0 as c_char; AS_MAXCH];
        unsafe { sys::swe_ctx_get_planet_name(self.as_ptr(), body, b.as_mut_ptr()) };
        buf_text(&b).unwrap_or_default()
    }
}

impl Drop for Context {
    fn drop(&mut self) {
        unsafe { sys::swe_ctx_free(self.ptr.as_ptr()) };
    }
}

impl fmt::Debug for Context {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Context({:p})", self.ptr.as_ptr())
    }
}

// the code examples of README.md are compiled and run by `cargo test`
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
