# Aerialist: Local Setup & Initialization TODO List

This guide provides step-by-step instructions to prepare your local Windows environment for compiling the custom MuPDF bindings in the `pdf_core` crate. Because we are vendoring and statically linking a massive C library, a few system-level dependencies are required.

---

## [x] Step 1: Install the Rust Toolchain (If not installed)

Aerialist is written in Rust (Edition 2021).

1. [X] Go to [rustup.rs](https://rustup.rs/).
2. [X] Download and run `rustup-init.exe`.
3. [X] Proceed with the default installation (Option 1).

## [x] Step 2: Install LLVM / Clang (Required by `bindgen`)

Our custom `build.rs` uses the `bindgen` crate to read `mupdf.h` and automatically generate unsafe Rust FFI bindings. `bindgen` relies on `libclang`.

1. [X] Open PowerShell **as Administrator**.
2. [X] Run the installation script (Completed via automated script!).
3. [ ] **CRITICAL:** Ensure LLVM is in your system's `PATH`.
    - [ ] Open your Start Menu and search for "Environment Variables".
    - [ ] Under "System variables", edit the `Path` variable.
    - [ ] Ensure `C:\LLVM\bin` is listed.

## [x] Step 3: Install Visual Studio C++ Build Tools (Required by `msbuild`)

MuPDF's Windows specific source code is compiled using MSVC (Microsoft Visual C++) and MSBuild.

1. [X] Download the Visual Studio Build Tools.
2. [X] Run the installer (Completed via automated script!).
3. [X] Check the box for **"Desktop development with C++"**.
4. [X] Wait for Installation to finish.

## [ ] Step 4: Add MSBuild to your PATH

Our `build.rs` script calls `msbuild` via the command line to compile the C solution (`.sln`).

1. [X] Open "Environment Variables" from your Start Menu.
2. [X] Edit the `Path` variable.
3. [X] Add the path to your MSBuild executable. For Visual Studio 2022 Build Tools, it is typically located here:
    `C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\MSBuild\Current\Bin`

## [ ] Step 5: Verify Your Environment

Open a **fresh, new PowerShell window** (to ensure the new `PATH` variables are loaded) and test your tools:

1. [X] `rustc --version` -> Should print the Rust version.
2. [X] `clang --version` -> Should print the LLVM/Clang version.
3. [X] `msbuild -version` -> Should print the MSBuild version.

## [ ] Step 6: Build the Core Engine

We need to verify that `build.rs` can successfully compile MuPDF from source and generate the Rust FFI bindings.

1. [X] Open PowerShell and navigate to the project directory:
    ```powershell
    cd "d:\Google Drive\Backup\Code\Aerialist"
    ```
2. [X] Run the initial cargo build targeting the core engine:
    ```powershell
    cargo build -p pdf_core
    ```

## [ ] Step 7: Notify the AI Assistant

1. [ ] Check off all previous steps.
2. [ ] Reply indicating that `cargo build -p pdf_core` was successful!
