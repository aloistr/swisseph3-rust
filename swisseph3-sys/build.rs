// Build script of swisseph3-sys: compiles the Swiss Ephemeris 3 C sources
// into a static library that is linked into the crate.
//
// Source directory: $SWISSEPH3_SRC if set, else libswe/ in this crate
// (git submodule of aloistr/swisseph3, pinned to the tag v3.02.00).
use std::env;
use std::path::PathBuf;

// SWEOBJ of the SE 3.02.00 release makefile (tag v3.02.00, makefile line 12)
const SWE_SOURCES: &[&str] = &[
    "swecl.c", "sweph.c", "swephlib.c", "swejpl.c", "swemmoon.c", "swemplan.c",
    "swedate.c", "swehouse.c", "swehel.c", "swecross.c", "swefixstar.c",
    "swesid.c", "swefile.c", "sweapp.c", "sepl_18.c", "sepl_12.c",
    "sefstars_dat.c", "seorbel_dat.c",
];

fn main() {
    println!("cargo:rerun-if-env-changed=SWISSEPH3_SRC");
    let src_dir = match env::var_os("SWISSEPH3_SRC") {
        Some(dir) => PathBuf::from(dir),
        None => PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("libswe"),
    };
    if !src_dir.join("swephexp.h").is_file() {
        panic!("swisseph3-sys: no swephexp.h in {}", src_dir.display());
    }
    let mut build = cc::Build::new();
    build.include(&src_dir);
    for f in SWE_SOURCES {
        let path = src_dir.join(f);
        println!("cargo:rerun-if-changed={}", path.display());
        build.file(path);
    }
    for h in ["swephexp.h", "sweodef.h", "sweph.h", "swephlib.h", "swejpl.h", "swehouse.h", "swenut2000a.h"] {
        println!("cargo:rerun-if-changed={}", src_dir.join(h).display());
    }
    // the C sources are Astrodienst's; their warnings are not ours to fix here
    build.warnings(false);
    build.compile("swe3");
    // the math functions of the C library
    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os != "windows" && target_os != "macos" {
        println!("cargo:rustc-link-lib=m");
    }
    // for dependent crates: DEP_SWISSEPH3_INCLUDE
    println!("cargo:include={}", src_dir.display());
}
