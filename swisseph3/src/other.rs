//! Other functions: everything that an ordinary chart does not need.
//!
//! The methods are those of [`Context`]; the types and plain functions
//! they use are listed at the end of this page. Each method names the C
//! function it calls; its description in the manual
//! [swephprg3](https://www.astro.com/swisseph/swephprg3.htm) applies.
//!
//! # Numbered asteroids
//!
//! Besides the six asteroids of the planetary ephemeris (see the
//! [start page](crate#asteroids)), every numbered asteroid has a file of
//! its own, which must be downloaded and put into the ephemeris path
//! ([`Context::set_ephe_path`]). The body number is `sys::SE_AST_OFFSET`
//! plus the asteroid number, e.g. `sys::SE_AST_OFFSET + 433` for Eros; then
//! [`Context::calc_ut`] computes it as a planet. Which files exist, their
//! names, directories and time ranges: manual
//! [swisseph3](https://www.astro.com/swisseph/swisseph3.htm), 2.3 and
//! 2.3.1; body numbers: manual swephprg3, 3.2.1.
//!
//! # Sidereal zodiac
//!
//! [`Context::set_sid_mode`] chooses the ayanamsa (`sys::SE_SIDM_*`), the
//! flag `sys::SEFLG_SIDEREAL` in `calc_ut` gives sidereal positions.
//! [`Context::get_ayanamsa_ex_ut`], [`Context::get_ayanamsa_ex`],
//! [`Context::get_ayanamsa_ut`], [`Context::get_ayanamsa`],
//! [`get_ayanamsa_name`].
//!
//! # Other house functions
//!
//! [`Context::houses_ex`] (with flags, e.g. sidereal houses),
//! [`Context::houses_ex2`] (with the speeds of the cusps),
//! [`Context::houses_armc`], [`Context::houses_armc_ex2`] (from the ARMC),
//! [`Context::house_pos`] (house position of a body),
//! [`Context::gauquelin_sector`].
//!
//! # Time
//!
//! - UTC and Julian day: [`Context::utc_to_jd`], [`Context::jdet_to_utc`],
//!   [`Context::jdut1_to_utc`], [`date_conversion`] (with a check of the
//!   date), [`utc_time_zone`], [`day_of_week`].
//! - Delta T (TT - UT): [`Context::deltat`], [`Context::deltat_ex`],
//!   [`Context::get_tid_acc`], [`Context::set_tid_acc`],
//!   [`Context::set_delta_t_userdef`].
//! - Sidereal time and local time: [`Context::sidtime`],
//!   [`Context::sidtime0`], [`Context::time_equ`], [`Context::lmt_to_lat`],
//!   [`Context::lat_to_lmt`].
//!
//! # Angles and formatting
//!
//! [`degnorm`], [`radnorm`], [`deg_midp`], [`rad_midp`], [`difdegn`],
//! [`difdeg2n`], [`difrad2n`], [`csnorm`], [`difcsn`], [`difcs2n`],
//! [`csroundsec`], [`d2l`], [`cs2timestr`], [`cs2lonlatstr`],
//! [`cs2degstr`], [`cotrans`], [`cotrans_sp`].
//!
//! # Settings, files, raw C access
//!
//! [`Context::get_current_file_data`], [`Context::get_denum`],
//! [`Context::close`], [`Context::set_jpl_file`],
//! [`Context::set_interpolate_nut`], [`version`], [`get_library_path`].
//! [`Context::as_ptr`] and [`sys`](crate::sys) give access to the C
//! functions and to all constants of `swephexp.h`.
//!
//! # Astronomical functions
//!
//! Rarely needed in astrology programs.
//!
//! - Positions in Terrestrial Time and from other centers:
//!   [`Context::calc`] (TT), [`Context::calc_pctr`] (seen from another
//!   body); flags `sys::SEFLG_HELCTR` (heliocentric) and
//!   `sys::SEFLG_TOPOCTR` (topocentric, with [`Context::set_topo`]).
//! - Nodes, apsides, orbits, phenomena: [`Context::nod_aps_ut`],
//!   [`Context::nod_aps`], [`Context::get_orbital_elements`],
//!   [`Context::orbit_max_min_true_distance`], [`Context::pheno_ut`],
//!   [`Context::pheno`].
//! - Fixed stars: [`Context::fixstar2_ut`], [`Context::fixstar2`],
//!   [`Context::fixstar2_mag`], [`Context::fixstar_ut`],
//!   [`Context::fixstar`], [`Context::fixstar_mag`].
//! - Crossings of the Sun and Moon over a longitude or the node:
//!   [`Context::solcross_ut`], [`Context::solcross`],
//!   [`Context::mooncross_ut`], [`Context::mooncross`],
//!   [`Context::mooncross_node_ut`], [`Context::mooncross_node`],
//!   [`Context::helio_cross_ut`], [`Context::helio_cross`].
//! - Rising, setting, transits, horizon: [`Context::rise_trans`],
//!   [`Context::rise_trans_true_hor`], [`Context::azalt`],
//!   [`Context::azalt_rev`], [`Context::set_lapse_rate`], [`refrac`],
//!   [`refrac_extended`].
//! - Eclipses and occultations: [`Context::sol_eclipse_when_glob`],
//!   [`Context::sol_eclipse_when_loc`], [`Context::sol_eclipse_where`],
//!   [`Context::sol_eclipse_how`], [`Context::lun_eclipse_when`],
//!   [`Context::lun_eclipse_when_loc`], [`Context::lun_eclipse_how`],
//!   [`Context::lun_occult_when_glob`], [`Context::lun_occult_when_loc`],
//!   [`Context::lun_occult_where`].
//! - Heliacal events and visibility: [`Context::heliacal_ut`],
//!   [`Context::heliacal_pheno_ut`], [`Context::vis_limit_mag`].
#[allow(unused_imports)] // used by the documentation links
use crate::Context;

pub use crate::eclipses::{EclipseAttr, EclipseLocal, EclipseWhen, EclipseWhere};
pub use crate::heliacal::VisLimit;
pub use crate::houses::HousesSpeed;
pub use crate::positions::{FileData, NodAps, Star, StarMag};
pub use crate::stateless::{
    cotrans, cotrans_sp, cs2degstr, cs2lonlatstr, cs2timestr, csnorm, csroundsec, d2l, date_conversion,
    day_of_week, deg_midp, degnorm, difcs2n, difcsn, difdeg2n, difdegn, difrad2n, get_ayanamsa_name,
    get_library_path, rad_midp, radnorm, refrac, refrac_extended, utc_time_zone, version,
};
pub use crate::time::DateTime;
