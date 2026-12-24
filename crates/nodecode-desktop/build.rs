use std::env;
use std::path::PathBuf;

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let build_dir = manifest_dir.join("../../build");
    let _ = std::fs::create_dir_all(&build_dir);
    let abs_dir = build_dir.canonicalize().unwrap_or(build_dir);
    println!("cargo:rustc-link-search=native={}", abs_dir.display());
    println!("cargo:rustc-link-lib=static=nodecode");
    println!("cargo:rerun-if-changed=../../build/libnodecode.a");
}
