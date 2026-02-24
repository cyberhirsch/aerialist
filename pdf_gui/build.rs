use std::env;
use std::path::PathBuf;

fn main() {
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").unwrap();
    let vendor_dir = PathBuf::from(manifest_dir).join("../vendor/mupdf");

    let is_debug = env::var("PROFILE").unwrap() == "debug";
    let msbuild_config = "Release"; // We aligned logic to 'Release' globally in pdf_core

    let lib_dir = vendor_dir.join(format!("platform/win32/x64/{}", msbuild_config));
    
    // Explicitly pass linker search paths to the gui project as well
    println!("cargo:rustc-link-search=native={}", lib_dir.display());
    println!("cargo:rustc-link-search=native={}", vendor_dir.join("platform/win32/x64/Release").display());

    println!("cargo:rustc-link-lib=static=libmupdf");
    println!("cargo:rustc-link-lib=static=libthirdparty");
    println!("cargo:rustc-link-lib=static=libpkcs7");
    println!("cargo:rustc-link-lib=static=libresources");
    println!("cargo:rustc-link-lib=static=libharfbuzz");
}
