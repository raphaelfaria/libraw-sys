use std::path::{Path, PathBuf};

const LIBRAW: &str = "LibRaw";

fn main() {
    let out_dir = PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    build();
    bindings(&out_dir.join("bindings.rs"));
}

/// Every LibRaw source but the `_ph` placeholders, which only stand in for
/// optional demosaic packs.
fn sources(dir: &Path, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            sources(&path, found);
        } else if path.extension().is_some_and(|e| e == "cpp")
            && !path.file_stem().unwrap().to_string_lossy().ends_with("_ph")
        {
            found.push(path);
        }
    }
}

fn build() {
    let mut files = Vec::new();
    sources(&Path::new(LIBRAW).join("src"), &mut files);
    files.sort();

    let mut build = cc::Build::new();
    if build.get_compiler().is_like_msvc() {
        panic!("MSVC is not supported");
    }
    build
        .cpp(true)
        .include(LIBRAW)
        .files(&files)
        .warnings(false)
        .extra_warnings(false)
        .flag_if_supported("-Wno-format-truncation")
        .flag_if_supported("-Wno-unused-result")
        .flag_if_supported("-Wno-format-overflow")
        .flag("-pthread")
        .compile("raw");

    println!("cargo:rerun-if-changed={LIBRAW}");
}

/// LibRaw's C API and the types it uses.
fn bindings(path: &Path) {
    bindgen::Builder::default()
        .header(format!("{LIBRAW}/libraw/libraw.h"))
        .clang_arg(format!("-I{LIBRAW}"))
        .use_core()
        .ctypes_prefix("libc")
        .size_t_is_usize(true)
        .layout_tests(false)
        .allowlist_function("libraw_.*")
        .allowlist_type("libraw_.*")
        .allowlist_type("LibRaw_.*")
        .allowlist_var("LIBRAW_.*")
        .allowlist_var("LibRaw_.*")
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        .generate()
        .expect("Unable to generate the LibRaw bindings")
        .write_to_file(path)
        .expect("Unable to write the LibRaw bindings");
}
