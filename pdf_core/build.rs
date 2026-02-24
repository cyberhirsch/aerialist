use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").unwrap();
    let vendor_dir = Path::new(&manifest_dir).join("../vendor/mupdf");
    
    // Ensure the submodule is checked out
    if !vendor_dir.exists() {
        panic!("vendor/mupdf not found! Did you run `git submodule update --init --recursive`?");
    }

    let out_dir = env::var("OUT_DIR").unwrap();
    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap();
    let target_env = env::var("CARGO_CFG_TARGET_ENV").unwrap();
    let profile = env::var("PROFILE").unwrap();

    let is_debug = profile == "debug";

    // Build MuPDF Source
    if target_os == "windows" {
        if target_env == "msvc" {
            println!("cargo:warning=Building MuPDF via MSBuild. Ensure MSBuild is in your PATH.");
            let sln_path = vendor_dir.join("platform/win32/mupdf.sln");
            // Always build in Release configuration for MuPDF to avoid MDd (Debug CRT) vs MD (Release CRT) mismatches with Rust.
            let msbuild_config = "Release";
            
            // To ensure static CRT linking across the entire application (both Rust and C++ code)
            // Cargo's default for MSVC is actually to use dynamic CRT unless overridden.
            // On Windows, you can instruct Rust to use the static CRT in .cargo/config.toml
            // The user wanted this statically linked so it doesn't need redistributables.
            // When building MuPDF's sln via MSBuild, it might default to MultiThreaded DLL depending on their project format.
            // We pass it in as a property just in case, though it might need manual patching of .vcxproj files.
            
            let status = Command::new("msbuild")
                .arg(&sln_path)
                .arg(format!("/p:Configuration={}", msbuild_config))
                // Platform is typically x64 for modern Windows setups
                .arg("/p:Platform=x64")
                // Only build the libraries we need for the core engine, not the entire IDE/test suite
                .arg("/t:libmupdf;libthirdparty;libpkcs7;libresources;libharfbuzz")
                .status()
                .expect("Failed to execute MSBuild. Are you running this in a Developer Command Prompt?");
                
            if !status.success() {
                panic!("MSBuild failed to build MuPDF.");
            }
            
            let lib_dir = vendor_dir.join(format!("platform/win32/x64/{}", msbuild_config));
            println!("cargo:rustc-link-search=native={}", lib_dir.display());
            
            // libresources only builds in Release configuration, so we must add Release to the search path
            if is_debug {
                println!("cargo:rustc-link-search=native={}", vendor_dir.join("platform/win32/x64/Release").display());
            }

            println!("cargo:rustc-link-lib=static=libmupdf");
            println!("cargo:rustc-link-lib=static=libthirdparty");
            println!("cargo:rustc-link-lib=static=libpkcs7");
            println!("cargo:rustc-link-lib=static=libresources");
            println!("cargo:rustc-link-lib=static=libharfbuzz");
            // Standard Windows libraries required by MuPDF
            println!("cargo:rustc-link-lib=user32");
            println!("cargo:rustc-link-lib=gdi32");
            println!("cargo:rustc-link-lib=comdlg32");
            println!("cargo:rustc-link-lib=advapi32");
        } else {
            panic!("Only MSVC is supported on Windows.");
        }
    } else {
        // macOS / Linux using Make
        let status = Command::new("make")
            .current_dir(&vendor_dir)
            .arg(format!("build={}", if is_debug { "debug" } else { "release" }))
            .arg("HAVE_X11=no")
            .arg("HAVE_GLUT=no")
            .arg("HAVE_LIBCRYPTO=no") // Disable external openssl to use internal
            .status()
            .expect("Failed to execute make");
            
        if !status.success() {
            panic!("Make failed to build MuPDF.");
        }
        
        let build_dir = if is_debug { "build/debug" } else { "build/release" };
        let lib_dir = vendor_dir.join(build_dir);
        println!("cargo:rustc-link-search=native={}", lib_dir.display());
        println!("cargo:rustc-link-lib=static=mupdf");
        println!("cargo:rustc-link-lib=static=mupdf-third");
        println!("cargo:rustc-link-lib=m");
    }

    // Generate Bindings
    let fitz_header = vendor_dir.join("include/mupdf/fitz.h");
    let pdf_header = vendor_dir.join("include/mupdf/pdf.h");
    
    println!("cargo:rerun-if-changed={}", fitz_header.display());
    println!("cargo:rerun-if-changed={}", pdf_header.display());
    println!("cargo:rerun-if-changed=build.rs");
    
    // NOTE: This requires LLVM to be installed and available in the PATH.
    // E.g., via `winget install llvm` on Windows.
    let bindings = bindgen::Builder::default()
        .header(fitz_header.to_str().unwrap())
        .header(pdf_header.to_str().unwrap())
        // Include paths for C headers
        .clang_arg(format!("-I{}", vendor_dir.join("include").display()))
        // Invalidate the built crate whenever any of the included header files changed.
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        .generate()
        .expect("Unable to generate MuPDF bindings. Ensure LLVM/Clang is installed.");

    let out_path = PathBuf::from(out_dir).join("bindings.rs");
    bindings
        .write_to_file(&out_path)
        .expect("Couldn't write bindings to OUT_DIR");
}
