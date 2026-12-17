# swisseph3-sys

Raw FFI bindings to the Swiss Ephemeris 3 (SE3) C library, maintained by Astrodienst AG.
This version contains Swiss Ephemeris 3.02.00.

Most programs should use the crate [swisseph3](https://crates.io/crates/swisseph3), which builds a safe API on top of this crate.

## About

- The build script compiles the C sources of SE 3.02.00, which are part of this crate, into a static library; no installed Swiss Ephemeris library is used. Building needs a C compiler.
- All functions of the C header `swephexp.h` are declared: the classic functions `swe_*()` and the context functions `swe_ctx_*()`. All constants of the header (`SE_*`, `SEFLG_*`, ...) are available with their C names.
- All functions are `unsafe`. Array sizes, string buffers and return codes are as described in the Swiss Ephemeris manual: https://www.astro.com/swisseph/swephprg3.htm
- Contexts (`swe_ctx_new()`, `swe_ctx_free()`): each context is an independent state of the library. A context may be moved to another thread but must not be used by two threads at the same time (manual, chapter 20).
- The environment variable `SWISSEPH3_SRC` can point the build script to another directory with the SE3 C sources.

## License

swisseph3-sys is released under the same dual license as Swiss Ephemeris: the GNU Affero General Public License (AGPL), or the Swiss Ephemeris Professional License of Astrodienst. See the file LICENSE.

## Credits

Author: Alois Treindl, Astrodienst AG.
