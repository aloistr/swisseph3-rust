//! # Rust binding for Swiss Ephemeris 3
//!
//! Planet positions and houses for astrology, computed with the Swiss
//! Ephemeris of Astrodienst. An ordinary chart needs no data files: the
//! ephemeris of the years 1200 to 2400 is built into the library.
//!
//! ```
//! use swisseph3::{sys, Context};
//! let mut ctx = Context::new()?;
//! let jd_ut = swisseph3::julday(2000, 1, 1, 12.0, true);
//! let sun = ctx.calc_ut(jd_ut, sys::SE_SUN, sys::SEFLG_SPEED)?;
//! println!("Sun at {:.4} degrees", sun.xx[0]);
//! # Ok::<(), swisseph3::Error>(())
//! ```
//!
//! # Calculating a chart
//!
//! A chart needs the time of birth in Universal Time (UT), the geographic
//! latitude and longitude of the place, and a [`Context`]. The positions
//! are geocentric and tropical by default.
//!
//! ```
//! use swisseph3::{sys, Context};
//!
//! const SIGNS: [&str; 12] = ["Ari", "Tau", "Gem", "Cnc", "Leo", "Vir",
//!                            "Lib", "Sco", "Sgr", "Cap", "Aqr", "Psc"];
//!
//! // 30 Sep 1997, 16:00 local time = 14:00 UT, Zollikon (47n20, 8e35)
//! let jd_ut = swisseph3::julday(1997, 9, 30, 14.0, true);
//! let (lat, lon) = (47.0 + 20.0 / 60.0, 8.0 + 35.0 / 60.0);
//!
//! let mut ctx = Context::new()?;
//!
//! // Sun, Moon, Mercury ... Pluto, and the mean lunar node
//! let bodies = (sys::SE_SUN..=sys::SE_PLUTO).chain([sys::SE_MEAN_NODE]);
//! for body in bodies {
//!     let pos = ctx.calc_ut(jd_ut, body, sys::SEFLG_SPEED)?;
//!     let (longitude, speed) = (pos.xx[0], pos.xx[3]);
//!     // degrees, minutes, seconds within the sign
//!     let d = ctx.split_deg(longitude, sys::SE_SPLIT_DEG_ZODIACAL | sys::SE_SPLIT_DEG_ROUND_SEC);
//!     let retrograde = if speed < 0.0 { "R" } else { "" };
//!     println!("{:<10} {:2} {} {:02}'{:02}\" {}", ctx.get_planet_name(body),
//!              d.deg, SIGNS[d.sign as usize], d.min, d.sec, retrograde);
//! }
//!
//! // houses, Placidus ('P'); cusps[1] is house 1 ... cusps[12] is house 12
//! let h = ctx.houses(jd_ut, lat, lon, 'P');
//! println!("Ascendant {:.4}", h.ascmc[sys::SE_ASC as usize]);
//! println!("MC        {:.4}", h.ascmc[sys::SE_MC as usize]);
//! for house in 1..=12 {
//!     println!("house {:2}  {:.4}", house, h.cusps[house]);
//! }
//! # // same values as examples/chart_example.rs: Sun 7 Lib 26'31", house 1 20 Cap 26'09"
//! # let sun = ctx.calc_ut(jd_ut, sys::SE_SUN, sys::SEFLG_SPEED)?;
//! # let d = ctx.split_deg(sun.xx[0], sys::SE_SPLIT_DEG_ZODIACAL | sys::SE_SPLIT_DEG_ROUND_SEC);
//! # assert_eq!((d.deg, d.min, d.sec, SIGNS[d.sign as usize]), (7, 26, 31, "Lib"));
//! # assert!((h.cusps[1] - (270.0 + 20.0 + 26.0 / 60.0 + 9.0 / 3600.0)).abs() < 0.0002);
//! # Ok::<(), swisseph3::Error>(())
//! ```
//!
//! What a chart needs:
//!
//! - [`julday`]: date and time (UT) to a Julian day; [`revjul`] back.
//! - [`Context::new`]: a context, with the default ephemeris path.
//! - [`Context::calc_ut`]: position of a body; `xx[0]` is the ecliptic
//!   longitude, `xx[3]` its speed (negative = retrograde).
//! - [`Context::get_planet_name`]: name of a body.
//! - [`Context::split_deg`]: degrees, minutes, seconds and sign.
//! - [`Context::houses`]: house cusps, Ascendant and MC; [`house_name`]
//!   gives the name of a house system.
//!
//! The bodies are the constants of the C library in [`sys`]:
//! `SE_SUN`, `SE_MOON`, `SE_MERCURY`, `SE_VENUS`, `SE_MARS`, `SE_JUPITER`,
//! `SE_SATURN`, `SE_URANUS`, `SE_NEPTUNE`, `SE_PLUTO`, `SE_MEAN_NODE`,
//! `SE_TRUE_NODE`, `SE_MEAN_APOG` (Lilith). The example program
//! `examples/chart_example.rs` computes a complete chart with aspects.
//!
//! # Asteroids
//!
//! Six asteroids are part of the planetary ephemeris and need no extra
//! files (built in for 1200 to 2400, as the planets): Chiron, Pholus,
//! Ceres, Pallas, Juno and Vesta. They are computed like the planets:
//!
//! ```
//! use swisseph3::{sys, Context};
//! let mut ctx = Context::new()?;
//! let jd_ut = swisseph3::julday(1997, 9, 30, 14.0, true);
//! for body in [sys::SE_CHIRON, sys::SE_PHOLUS, sys::SE_CERES,
//!              sys::SE_PALLAS, sys::SE_JUNO, sys::SE_VESTA] {
//!     let pos = ctx.calc_ut(jd_ut, body, sys::SEFLG_SPEED)?;
//!     println!("{:<8} {:.4}", ctx.get_planet_name(body), pos.xx[0]);
//! }
//! # Ok::<(), swisseph3::Error>(())
//! ```
//!
//! Chiron can be computed only from 675 to 4650 CE, Pholus from 2959 BCE to
//! 7309 CE (manual swisseph3, 2.3.6). All other asteroids need a file of
//! their own: see [Other functions](other#numbered-asteroids).
//!
//! # More
//!
//! - **House cusps** are numbered as in the C library and in the other
//!   bindings of Astrodienst: `cusps[1]` is house 1 ... `cusps[12]` is
//!   house 12, `cusps[0]` is 0 (13 elements; 37 for the Gauquelin sectors,
//!   house system 'G'). The same holds for the cusp speeds.
//! - **Dates and times**: [`julday`] takes the Gregorian calendar with
//!   `true` (else Julian) and the hour as a decimal number in UT; convert
//!   local time to UT first. `calc_ut` takes UT; [`Context::calc`] takes
//!   Terrestrial Time (TT). The time zone is not handled by the library.
//! - **Ephemeris files** are needed only before 1200 or after 2400:
//!   install the files `sepl*.se3` and give their directory with
//!   [`Context::set_ephe_path`]. Which data was used is shown by
//!   [`Context::get_current_file_data`].
//! - **Threads**: a [`Context`] holds its own state (settings, open files,
//!   saved positions). It can be moved to another thread but not shared
//!   by two threads at the same time; the compiler checks this. For
//!   parallel calculations every thread creates its own `Context`. There
//!   is no global state and no lock (manual swephprg3, chapter 20).
//! - **Errors**: a failed calculation returns `Err(`[`Error`]`)` with the
//!   message of the library. A warning that comes with a valid result
//!   (e.g. a file not found and another ephemeris used) is in
//!   [`Calc::warning`].
//! - **Manuals**: every method names the C function it calls, e.g.
//!   `calc_ut` calls `swe_ctx_calc_ut`; the manual of that function applies:
//!   [swephprg3](https://www.astro.com/swisseph/swephprg3.htm) (programming)
//!   and [swisseph3](https://www.astro.com/swisseph/swisseph3.htm)
//!   (astronomy and ephemerides).
//!
//! # Other functions
//!
//! Everything else (numbered asteroids, sidereal zodiac, fixed stars,
//! topocentric and heliocentric positions, eclipses, rising and setting,
//! heliacal events, crossings, time and Delta T, settings) is on one page,
//! grouped by subject: [Other functions](other).
#![warn(missing_docs)]
use std::fmt;
use std::ptr::NonNull;

/// The raw C API (crate `swisseph3-sys`): constants and `unsafe` functions.
pub use swisseph3_sys as sys;

// The order of the modules is the order of the sections on the page of
// Context: chart first, astronomical functions last.
mod chart;
mod positions;
mod houses;
mod time;
mod settings;
mod crossings;
mod risetrans;
mod fixstars;
mod eclipses;
mod heliacal;
mod stateless;
mod util;

pub mod other;

// shown on the start page: what a chart needs
pub use houses::Houses;
pub use stateless::{house_name, julday, revjul};
pub use time::SplitDeg;

// also reachable at the top level (as in 3.2.0), documented in the module other
#[doc(hidden)]
pub use other::*;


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
///
/// For a chart only six methods are needed; they come first below:
/// [`new`](Context::new), [`set_ephe_path`](Context::set_ephe_path),
/// [`calc_ut`](Context::calc_ut), [`get_planet_name`](Context::get_planet_name),
/// [`split_deg`](Context::split_deg), [`houses`](Context::houses). The list
/// in the sidebar is alphabetical; the methods below are grouped by subject,
/// the astronomical ones last. Overview: [Other functions](crate::other).
pub struct Context {
    ptr: NonNull<sys::swe_ctx>,
}

// A context is independent of all other contexts and must not be used by
// two threads at the same time; it may be created in one thread and used in
// another (manual 20.3): Send, not Sync.
unsafe impl Send for Context {}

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
