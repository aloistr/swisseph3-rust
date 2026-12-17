// Regenerates swisseph3-sys/src/bindings.rs from the SE3 header swephexp.h.
//
// Usage (from the workspace root):
//   LIBCLANG_PATH=/usr/lib64 cargo run -p gen-bindings -- [SRC_DIR] [OUT_FILE]
// Defaults: swisseph3-sys/libswe and swisseph3-sys/src/bindings.rs.
// The output is committed, so building swisseph3-sys needs no libclang.
use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();
    let src_dir = PathBuf::from(args.get(1).map(String::as_str).unwrap_or("swisseph3-sys/libswe"));
    let out_file = PathBuf::from(args.get(2).map(String::as_str).unwrap_or("swisseph3-sys/src/bindings.rs"));
    let header = src_dir.join("swephexp.h");
    // everything declared in swephexp.h (functions, SE_*/SEFLG_* constants,
    // the opaque swe_ctx) plus the types it needs from sweodef.h
    let result = bindgen::Builder::default()
        .header(header.to_string_lossy())
        .clang_arg(format!("-I{}", src_dir.display()))
        .allowlist_file(".*swephexp\\.h")
        .formatter(bindgen::Formatter::Prettyplease)
        // #define constants as i32 (the C API takes int32), not u32
        .default_macro_constant_type(bindgen::MacroTypeVariation::Signed)
        .layout_tests(false)
        .generate_comments(false)
        .generate();
    let bindings = match result {
        Ok(b) => b,
        Err(e) => {
            eprintln!("gen-bindings: bindgen failed: {e}");
            return ExitCode::FAILURE;
        }
    };
    if let Err(e) = bindings.write_to_file(&out_file) {
        eprintln!("gen-bindings: cannot write {}: {e}", out_file.display());
        return ExitCode::FAILURE;
    }
    println!("gen-bindings: wrote {}", out_file.display());
    ExitCode::SUCCESS
}
