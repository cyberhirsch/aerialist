# Aerialist

**Aerialist** is a high-performance, minimal, cross-platform PDF utility designed to provide professional-grade capabilities (Edit, Sign, Fill, Compress, Scan) in a lightweight native package. 

Unlike web-based or Electron-heavy editors, Aerialist is built with **Pure Rust** and the **MuPDF** engine, ensuring near-instant launch times and a minimal system footprint.

![Aerialist Preview](https://github.com/cyberhirsch/aerialist/raw/main/docs/preview_mockup.png) *(Placeholder for actual screenshot)*

## 🚀 Key Features

### 🖋️ Precision Editing & Redaction
- **True Text Replacement**: Uses a unique "Redact + Inject" method to modify PDF text without corrupting font subsets.
- **Smart Font Capture**: Automatically detects font metrics and geometry from existing text to ensure seamless replacements.
- **Image Overlays**: Place images or signatures with coordinate-accurate precision.

### 📋 Forms & Signatures
- **AcroForm Detection**: Automatically identifies form fields for easy sidebar access and filling.
- **Interactive Filling**: Native Iced widgets provide a smooth, responsive form-filling experience.
- **Signature Studio**: (In Development) Support for drawing signatures and loading transparent PNG stamps.

### 🛠️ Advanced Utilities
- **Native Scan (WIA)**: Integrated Windows Scanning support. Scan documents directly into Aerialist and append them to your PDF.
- **System Printing**: Direct integration with the Windows Print Spooler for reliable physical output.
- **One-Click Compression**: Uses MuPDF's advanced garbage collection and linearization to drastically reduce file sizes without quality loss.
- **Page Management**: Thumbnail grid for visual navigation and (soon) drag-and-drop reordering.

### ⚡ Performance & UX
- **3-Zone Architecture**: Professional layout inspired by top-tier design tools (Toolbar, Sidebar, Canvas).
- **Pro-Pan & Zoom**: Space+Drag panning, Ctrl+Scroll zoom, and buttery-smooth WGPU-accelerated rendering.
- **Single-Instance Daemon**: A custom IPC system using Named Pipes allows multiple files selected in Windows Explorer to be handled by a single running instance.

## 🏗️ Technical Architecture

Aerialist is structured as a decoupled Rust workspace to ensure maximum stability and UI responsiveness:

- **`pdf_core`**: The engine room. A safe Rust wrapper around MuPDF C-bindings generated via `bindgen`. Handles all heavy lifting: rendering, merging, and document manipulation.
- **`pdf_cli`**: The command-line interface and Single-Instance Daemon. Handles OS integration and background batch processing.
- **`pdf_gui`**: The frontend built with **Iced**. It communicates with the core via asynchronous channels, ensuring the UI thread never freezes during intense PDF operations.

## 🛠️ Building from Source

### Prerequisites
- **Rust**: Latest stable version.
- **MuPDF**: The project includes automated build scripts, but ensure you have a C compiler (like MSVC on Windows) installed.
- **LLVM**: Required by `bindgen` to generate the MuPDF bindings.

### Build Instructions
```bash
# Clone the repository
git clone https://github.com/cyberhirsch/aerialist.git
cd aerialist

# Build the entire workspace
cargo build --release
```

The resulting binaries will be located in `target/release/`.

## 📜 License

Aerialist is licensed under the **GNU Affero General Public License v3.0 (AGPL-3.0)**. 

Since Aerialist utilizes the MuPDF engine, it adheres to the AGPL's requirements for open-source distribution. See the `LICENSE` file for details.

---

*Aerialist - Scaling PDF workflows with precision.*
