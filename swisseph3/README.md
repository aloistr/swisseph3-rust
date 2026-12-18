# swisseph3

Official Rust binding for Swiss Ephemeris 3 (SE3), maintained by Astrodienst AG.
This version, swisseph3 3.2.1, contains Swiss Ephemeris 3.02.00.

Documentation: https://www.astro.com/swisseph/bindings/rust/

## About

swisseph3 gives Rust programs access to the Swiss Ephemeris 3 C library through a safe API.

- The SE3 C library is compiled into the crate (by the crate `swisseph3-sys`); no installed Swiss Ephemeris library is used. Building needs a C compiler.
- Ephemeris data for the years 1200 to 2400 is compiled into the library, so no ephemeris files need to be installed for that period. Outside it, the ephemeris files `sepl*.se3` are needed.
- The Moshier ephemeris of Swiss Ephemeris 2 has been removed in SE3.
- Thread-safe by design: all calculations go through a `Context`, which holds its own state of the library (settings, open files, cached positions). There is no global state and no lock.

## Usage

```toml
[dependencies]
swisseph3 = "3.2"
```

```rust
use swisseph3::{sys, Context};

fn main() -> swisseph3::Result<()> {
    let mut ctx = Context::new()?;
    let jd = swisseph3::julday(2000, 1, 1, 12.0, true);
    let sun = ctx.calc_ut(jd, sys::SE_SUN, sys::SEFLG_SPEED)?;
    println!("Sun {:.7}  speed {:.7}", sun.xx[0], sun.xx[3]);
    let houses = ctx.houses(jd, 47.38, 8.55, 'P');
    println!("Ascendant {:.7}", houses.ascmc[0]);
    Ok(())
}
```

- `Context::new()` creates a context with the default ephemeris path; `ctx.set_ephe_path(dir)` sets the directory of the ephemeris files.
- The methods of `Context` are the functions of the C library: `ctx.calc_ut()` calls `swe_ctx_calc_ut()`, `ctx.houses()` calls `swe_ctx_houses()`, and so on. Each method names its C function in its documentation; the Swiss Ephemeris manual of that function applies.
- The 28 functions of the C library that use no state are plain functions of the crate, e.g. `swisseph3::julday()`, `swisseph3::revjul()`, `swisseph3::degnorm()`, `swisseph3::version()`.
- Constants have the names of the C library, as in the Swiss Ephemeris manual, under `swisseph3::sys`: `sys::SE_SUN`, `sys::SEFLG_SPEED`, `sys::SE_SIDM_LAHIRI`, `sys::SE_CALC_RISE`.
- Errors of the C library come back as `Err(swisseph3::Error { code, message })` with the message the library wrote. Warnings that come with a valid result (e.g. an ephemeris file not found) are in the field `warning` of the result.
- House cusps are numbered as in the C library and in the other Swiss Ephemeris bindings of Astrodienst (pyswisseph3, npm swisseph3): `houses.cusps[1]` is house 1 ... `houses.cusps[12]` is house 12, and `houses.cusps[0]` is 0 (13 elements; with house system `'G'` 37 elements, sectors 1 ... 36 in `[1]` ... `[36]`). The same holds for `cusp_speed`.

## Example program

`examples/chart_example.rs` computes a natal chart: planets with sign positions, Placidus houses and aspects. It is the same program as `chart_example.py` of pyswisseph3 and `chart_example.js` of npm swisseph3, with the same output. Without arguments it shows the Swiss Ephemeris birth chart (30 Sept 1997, 14:00 UTC, Zollikon, Switzerland):

```sh
cargo run --example chart_example
cargo run --example chart_example -- 1997-09-30 14:00 47n20 8e35 "Zollikon, Switzerland"
```

## Threads

A `Context` can be moved to another thread (`Send`), but cannot be used by two threads at the same time (not `Sync`); the compiler enforces this. For parallel calculations, every thread uses its own `Context`:

```rust
use swisseph3::{sys, Context};

let handles: Vec<_> = [sys::SE_SIDM_FAGAN_BRADLEY, sys::SE_SIDM_LAHIRI]
    .into_iter()
    .map(|mode| {
        let mut ctx = Context::new().unwrap();
        ctx.set_sid_mode(mode, 0.0, 0.0);
        std::thread::spawn(move || {
            let jd = swisseph3::julday(2000, 1, 1, 12.0, true);
            ctx.calc_ut(jd, sys::SE_MOON, sys::SEFLG_SIDEREAL).unwrap().xx[0]
        })
    })
    .collect();
for h in handles {
    println!("{:.7}", h.join().unwrap());
}
```

Each context has its own settings (ephemeris path, observer, sidereal mode), its own open files and its own cached positions; one context never changes the results of another (Swiss Ephemeris manual, chapter 20).

## Coverage

`Context` wraps 77 of the 81 context functions `swe_ctx_*` of SE 3.02.00: positions of planets and fixed stars, ayanamsa, houses and house positions, Gauquelin sectors, crossings, solar and lunar eclipses and occultations, risings, settings and transits, horizontal coordinates, heliacal events, nodes and apsides, orbital elements, Delta T, UTC and sidereal time. Not wrapped are four functions marked as internal in `swephexp.h` (`swe_ctx_heliacal_angle`, `swe_ctx_topo_arcus_visionis`, `swe_ctx_set_astro_models`, `swe_ctx_get_astro_models`); they and every other C function can be called through `ctx.as_ptr()` and the raw API in `swisseph3::sys`.

## Documentation

- The documentation of the crate: https://www.astro.com/swisseph/bindings/rust/ and https://docs.rs/swisseph3 (locally: `cargo doc --open`). It starts with a complete chart (planets, signs, houses) and the built-in asteroids.
- The Swiss Ephemeris programming manual: https://www.astro.com/swisseph/swephprg3.htm

## Questions and bug reports

On the Swiss Ephemeris mailing list: https://groups.io/g/swisseph

## License

swisseph3 is released under the same dual license as Swiss Ephemeris: the GNU Affero General Public License (AGPL), or the Swiss Ephemeris Professional License of Astrodienst. See the file LICENSE.

## Credits

Author: Alois Treindl, Astrodienst AG.
