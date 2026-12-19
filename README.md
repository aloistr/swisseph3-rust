# swisseph3-rust

Official Rust binding for Swiss Ephemeris 3 (SE3), maintained by Astrodienst AG.
This version (swisseph3 3.2.1, swisseph3-sys 3.2.0) contains Swiss Ephemeris 3.02.00.

Documentation: https://www.astro.com/swisseph/bindings/rust/
It starts with a complete chart (planets, signs, houses) and the built-in asteroids; everything else is on one page, Other functions.

The repository holds two crates:

- [swisseph3](swisseph3/README.md): the safe API, built around `Context`, a thread-safe state of the library. Use this one.
- [swisseph3-sys](swisseph3-sys/README.md): raw FFI bindings; compiles the SE3 C library.

Build and test (needs Rust and a C compiler). The SE3 C sources are the git submodule `swisseph3-sys/libswe` (https://github.com/aloistr/swisseph3, tag v3.02.00), so clone with submodules:

```
git clone --recurse-submodules https://github.com/aloistr/swisseph3-rust.git
cd swisseph3-rust
cargo test --workspace --exclude gen-bindings
```

`tools/gen-bindings` regenerates `swisseph3-sys/src/bindings.rs` from the C header `swephexp.h` (needs libclang); it is a tool for the maintainers and is not published.

Questions and bug reports: Raise an issue in this repository, or report on the Swiss Ephemeris mailing list, https://groups.io/g/swisseph

License: the same dual license as Swiss Ephemeris, the GNU Affero General Public License (AGPL) or the Swiss Ephemeris Professional License of Astrodienst. See the file LICENSE.
