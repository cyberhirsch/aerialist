# Aerialist: Developer Onboarding Guide

## Prerequisites

To build Aerialist locally, you need the following tools:

### 1. Rust Toolchain
Install the latest stable Rust toolchain via [rustup.rs](https://rustup.rs/).

### 2. LLVM (Required for bindgen)
The `pdf_core` crate uses `bindgen` to automatically generate Rust FFI bindings for the MuPDF C library. `bindgen` requires Clang/LLVM to be installed on the system.

**Windows Users:**
You must install LLVM via `winget`. This is a one-time setup for developers; final users of the compiled `.exe` do not need this.

```powershell
winget install llvm
```

*(Note: Ensure LLVM is added to your system `PATH` after installation.)*

### 3. C/C++ Build Tools
Because we vendor and compile the MuPDF source code directly via `build.rs`, you need the appropriate C/C++ compiler:
- **Windows:** Install "Desktop development with C++" workload via the Visual Studio Installer (provides MSVC & nmake).
- **macOS:** Install Xcode Command Line Tools (`xcode-select --install`).
- **Linux:** Install `build-essential`, `pkg-config`, and `make`.

## Building the Project

1. **Clone the repository and submodules:**
   ```bash
   git clone --recursive <repository-url>
   cd Aerialist
   ```

2. **Build the workspace:**
   ```bash
   cargo build --release
   ```
   *(The first build will take several minutes as it compiles MuPDF and its dependencies.)*

## Architecture Overview
- `pdf_core`: Contains the FFI bindings to MuPDF.
- `pdf_gui`: The Iced-based UI application.
- `pdf_cli`: The command line and named-pipe daemon.

Refer to `docs/architecture_briefing.md` for more advanced design details.
