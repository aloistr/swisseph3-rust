//! Minimal natal chart calculation with swisseph3 (Rust binding of Swiss
//! Ephemeris 3). Port of chart_example.py of pyswisseph3 and
//! chart_example.js of npm swisseph3; the output is the same. It uses the
//! constant names of the C library (SE_SUN, SEFLG_SPEED, ...) and the
//! house cusps in C indexing (cusps[1] is house 1).
//!
//!   cargo run --example chart_example -- [date [time [lat [lon [place]]]]]
//!
//!   date  YYYY-MM-DD (Gregorian calendar)
//!   time  HH:MM or HH:MM:SS in UTC (no time zones)
//!   lat   geographic latitude, degrees and minutes: 47n20 (s for south)
//!   lon   geographic longitude, degrees and minutes: 8e35 (w for west)
//!         (decimal degrees also work, north and east positive: 47.3333)
//!   place name of the place, only for the output; in quotes if it has
//!         spaces (default: Zollikon, Switzerland with the default
//!         coordinates, else none)
//!
//! Missing arguments are taken from the built-in example, the Swiss
//! Ephemeris birth chart: 30 Sept 1997, 16:00 local time = 14:00 UTC,
//! Zollikon, Switzerland (47n20, 8e35),
//! https://www.astro.com/swisseph/swephchart_e.htm
//!   cargo run --example chart_example -- 1997-09-30 14:00 47n20 8e35 "Zollikon, Switzerland"
//!
//! When an astronomical telescope is built, the moment of 'first light' is
//! celebrated. For the Swiss Ephemeris, we use the 'first laser light', the
//! burning of the first CDROM for a licensed customer, as the appropriate
//! moment of birth.
//!
//! Swiss Ephemeris 3 has the planets of 1200-2400 compiled into the
//! library; for this period no ephemeris files are needed. The program
//! reports whether the compiled-in data or a file in EPHE_PATH was used.
use std::process::exit;
use swisseph3::{sys, Context};

/// Directory with sepl_*.se3 etc.; adjust.
const EPHE_PATH: &str = "/usr/share/sweph/ephe";

const SIGNS: [&str; 12] = ["Ari", "Tau", "Gem", "Cnc", "Leo", "Vir", "Lib", "Sco", "Sgr", "Cap", "Aqr", "Psc"];

const PLANETS: [i32; 12] = [
    sys::SE_SUN, sys::SE_MOON, sys::SE_MERCURY, sys::SE_VENUS, sys::SE_MARS, sys::SE_JUPITER,
    sys::SE_SATURN, sys::SE_URANUS, sys::SE_NEPTUNE, sys::SE_PLUTO, sys::SE_MEAN_NODE, sys::SE_CHIRON,
];

/// Aspect name, angle, orb.
const ASPECTS: [(&str, f64, f64); 5] = [
    ("Conjunction", 0.0, 8.0),
    ("Opposition", 180.0, 8.0),
    ("Trine", 120.0, 7.0),
    ("Square", 90.0, 7.0),
    ("Sextile", 60.0, 5.0),
];

/// Position of one planet.
struct Planet {
    name: String,
    lon: f64,
    speed: f64,
}

/// Input of the chart (command line or defaults).
struct Input {
    year: i32,
    month: i32,
    day: i32,
    hour: i32,
    minute: i32,
    second: i32,
    lat: f64,
    lon: f64,
    place: String,
    name: String,
}

/// Ecliptic longitude -> 15°23'07" Ari.
fn fmt_lon(lon: f64) -> String {
    let sign = (lon / 30.0).floor() as usize;
    let d = lon % 30.0;
    let mut deg = d as i32;
    let m = (d - deg as f64) * 60.0;
    let mut mi = m as i32;
    let mut sec = ((m - mi as f64) * 60.0).round() as i32;
    if sec == 60 {
        sec = 0;
        mi += 1;
    }
    if mi == 60 {
        mi = 0;
        deg += 1;
    }
    format!("{:2}°{:02}'{:02}\" {}", deg, mi, sec, SIGNS[sign % 12])
}

/// 47n20 or 8e35 (degrees, letter, minutes) or decimal -> degrees;
/// pos/neg are the letters of the positive and negative direction.
fn parse_coord(s: &str, pos: char, neg: char) -> Option<f64> {
    let s = s.to_lowercase();
    for (letter, sign) in [(pos, 1.0), (neg, -1.0)] {
        if let Some((deg, minute)) = s.split_once(letter) {
            let d: i32 = deg.parse().ok()?;
            let m: i32 = if minute.is_empty() { 0 } else { minute.parse().ok()? };
            return Some(sign * (d as f64 + m as f64 / 60.0));
        }
    }
    s.parse().ok()
}

/// Degrees -> 47n20 / 8e35 (rounded to the minute).
fn fmt_coord(x: f64, pos: char, neg: char) -> String {
    let m = (x.abs() * 60.0).round() as i64;
    let letter = if x >= 0.0 { pos } else { neg };
    format!("{}{}{:02}", m / 60, letter, m % 60)
}

/// Date and time in UTC -> Julian Day (UT).
fn julian_day_ut(i: &Input) -> f64 {
    let h = i.hour as f64 + i.minute as f64 / 60.0 + i.second as f64 / 3600.0;
    swisseph3::julday(i.year, i.month, i.day, h, true)
}

fn planet_positions(ctx: &mut Context, jd_ut: f64) -> Vec<Planet> {
    let flags = sys::SEFLG_SWIEPH | sys::SEFLG_SPEED;
    let mut result = Vec::new();
    for p in PLANETS {
        let name = ctx.get_planet_name(p);
        match ctx.calc_ut(jd_ut, p, flags) {
            Ok(c) => result.push(Planet { name, lon: c.xx[0], speed: c.xx[3] }),
            // e.g. outside 1200-2400 without sepl_*.se3
            Err(e) => println!("  skipped {}: {}", name, e.message),
        }
    }
    result
}

/// Aspects between all pairs of planets: (a, aspect, b, orb).
fn find_aspects(pos: &[Planet]) -> Vec<(String, &'static str, String, f64)> {
    let mut found = Vec::new();
    for i in 0..pos.len() {
        for j in i + 1..pos.len() {
            let mut diff = (pos[i].lon - pos[j].lon).abs() % 360.0;
            if diff > 180.0 {
                diff = 360.0 - diff;
            }
            for (asp, angle, orb) in ASPECTS {
                if (diff - angle).abs() <= orb {
                    found.push((pos[i].name.clone(), asp, pos[j].name.clone(), diff - angle));
                }
            }
        }
    }
    found
}

fn usage(msg: &str) -> ! {
    eprintln!("error: {msg}");
    eprintln!("usage: cargo run --example chart_example -- [date [time [lat [lon [place]]]]]");
    eprintln!("  date YYYY-MM-DD, time HH:MM[:SS] UTC, lat 47n20, lon 8e35, place name");
    exit(2);
}

/// Command line: date, time (UTC), latitude, longitude, place; missing
/// ones default to the Swiss Ephemeris birth chart (Zollikon, 47n20 8e35).
fn parse_args() -> Input {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = |i: usize, default: &str| args.get(i).cloned().unwrap_or_else(|| default.to_string());
    let (date, time, lat_s, lon_s) = (arg(0, "1997-09-30"), arg(1, "14:00"), arg(2, "47n20"), arg(3, "8e35"));
    let ymd: Vec<i32> = date.split('-').filter_map(|x| x.parse().ok()).collect();
    let hms: Vec<i32> = time.split(':').filter_map(|x| x.parse().ok()).collect();
    if ymd.len() != 3 || hms.len() < 2 || hms.len() > 3 {
        usage("date must be YYYY-MM-DD and time HH:MM or HH:MM:SS");
    }
    let (lat, lon) = match (parse_coord(&lat_s, 'n', 's'), parse_coord(&lon_s, 'e', 'w')) {
        (Some(a), Some(b)) => (a, b),
        _ => usage("latitude like 47n20, longitude like 8e35"),
    };
    let default = date == "1997-09-30" && time == "14:00" && lat_s == "47n20" && lon_s == "8e35";
    let name = if default { "Swiss Ephemeris birth chart".to_string() } else { String::new() };
    let place = match args.get(4) {
        Some(p) => p.clone(),
        None if lat_s == "47n20" && lon_s == "8e35" => "Zollikon, Switzerland".to_string(),
        None => String::new(),
    };
    Input {
        year: ymd[0],
        month: ymd[1],
        day: ymd[2],
        hour: hms[0],
        minute: hms[1],
        second: *hms.get(2).unwrap_or(&0),
        lat,
        lon,
        place,
        name,
    }
}

fn main() -> swisseph3::Result<()> {
    let inp = parse_args();
    if !inp.name.is_empty() {
        println!("{}", inp.name);
    }
    let mut ctx = Context::new()?;
    ctx.set_ephe_path(EPHE_PATH)?;
    let jd = julian_day_ut(&inp);
    println!(
        "Birth: {:04}-{:02}-{:02} {:02}:{:02}:{:02} UTC  JD(UT) = {:.6}",
        inp.year, inp.month, inp.day, inp.hour, inp.minute, inp.second, jd
    );
    let coord = format!("{} {}", fmt_coord(inp.lat, 'n', 's'), fmt_coord(inp.lon, 'e', 'w'));
    if inp.place.is_empty() {
        println!("Place: {coord}\n");
    } else {
        println!("Place: {}, {coord}\n", inp.place);
    }
    let pos = planet_positions(&mut ctx, jd);
    println!("Planets:");
    for p in &pos {
        let retro = if p.speed < 0.0 { " R" } else { "" };
        println!("  {:<12} {}{}", p.name, fmt_lon(p.lon), retro);
    }
    // SE3 has the planets of 1200-2400 compiled into the library. The file
    // name of the last calculation has no directory if the compiled-in data
    // were used, and the full path if a file was read.
    let eph = match ctx.calc_ut(jd, sys::SE_SUN, sys::SEFLG_SWIEPH) {
        // e.g. outside 1200-2400 without sepl_*.se3
        Err(e) => format!("none ({})", e.message),
        Ok(_) => {
            let path = ctx.get_current_file_data(0).map(|f| f.path).unwrap_or_default();
            if path.contains('/') || path.contains('\\') {
                format!("file {path}")
            } else {
                format!("compiled into the library ({path})")
            }
        }
    };
    println!("\n  ephemeris used: {eph}");
    let h = ctx.houses(jd, inp.lat, inp.lon, 'P');
    println!("\nHouses (Placidus):");
    println!("  ASC  {}", fmt_lon(h.ascmc[sys::SE_ASC as usize]));
    println!("  MC   {}", fmt_lon(h.ascmc[sys::SE_MC as usize]));
    // C numbering: cusps[1] is house 1 ... cusps[12] is house 12, cusps[0] is 0
    for (i, cusp) in h.cusps.iter().enumerate().skip(1) {
        println!("  {:2}   {}", i, fmt_lon(*cusp));
    }
    println!("\nAspects:");
    for (a, asp, b, orb) in find_aspects(&pos) {
        println!("  {:<12} {:<12} {:<12} orb {:+.2}°", a, asp, b, orb);
    }
    Ok(())
}
