# ARCHITECTURE & DEVELOPMENT BRIEFING: Minimal PDF Utility

## 1. Project Overview & Philosophy
We are building a highly performant, minimal, cross-platform PDF utility that rivals Adobe Acrobat in core capabilities (Merge, Split, Edit, Sign, Fill, Compress) but operates like a lightweight native system tool.
Core Constraints:
- **Zero Web Technology:** No Electron, no CEF, no HTML/JS.
- **Speed & Size:** The application must launch instantly (< 0.5s) and maintain a minimal RAM and disk footprint.
- **CLI-First Architecture:** The core logic must be accessible via CLI to allow seamless integration into OS context menus (Windows Explorer, macOS Finder).
- **License:** Open Source (AGPL compliant).

## 2. The Tech Stack
- **Language:** Rust (Edition 2021)
- **PDF Engine:** MuPDF (C-Library) via FFI bindings.
- **GUI Framework:** Iced (Pure Rust, WGPU-accelerated, Elm-architecture).
- **IPC (Inter-Process Communication):** Named Pipes (via interprocess crate).
- **CLI Parser:** clap (Derive API).

## 3. Project Structure (Rust Workspace)
The project must be divided into strictly decoupled crates to ensure the GUI never directly handles raw PDF pointers:
- **`pdf_core`:** Pure Rust wrapper around MuPDF C-bindings. Handles all PDF manipulation logic.
- **`pdf_cli`:** The command-line interface and Single-Instance Daemon.
- **`pdf_gui`:** The Iced frontend. Talks to `pdf_core` via asynchronous channels.

## 4. CRITICAL DIRECTIVES: Pitfalls to Avoid
The team must strictly adhere to the following architectural decisions to avoid catastrophic performance or UX failures later in development:

### Directive A: The Multi-Select Context Menu Trap (IPC Daemon)
- **The Pitfall:** When a user selects 5 PDFs in Windows Explorer and clicks "Merge", Windows will execute `app.exe 1.pdf`, `app.exe 2.pdf`, etc., simultaneously, spawning 5 separate processes and crashing the operation.
- **The Solution:** Implement a Single-Instance Daemon using Named Pipes. On boot, the app checks if the pipe exists. If yes, it sends its CLI arguments to the main instance and instantly exits. If no, it creates the pipe, waits ~300ms to collect incoming file paths from the other processes, and then executes the batch operation.

### Directive B: UI Thread Unblocking (Async Rendering)
- **The Pitfall:** Calling MuPDF rendering functions (which take 20–100ms) on the Iced main thread will cause the UI to stutter, freezing the app during scrolling or zooming.
- **The Solution:** MuPDF operations must run in a dedicated background thread pool. Use Iced's `Command` and `Subscription` architecture. The GUI requests a page rendering. The background thread uses MuPDF to generate a raw RGBA pixel buffer, passes it back to the GUI thread via MPSC channels, and Iced renders it using `iced::widget::image::Handle::from_pixels`.

### Directive C: "Acrobat-Style" Editing (The Font-Subset Trap)
- **The Pitfall:** Attempting to implement text editing by directly modifying the underlying PDF text streams will corrupt the document because PDFs use embedded font subsets. (e.g., Changing "Cat" to "Dog" will render blank squares if the letter "D" is not in the embedded subset).
- **The Solution (The Redaction Trick):** Do not reflow text. When a user deletes or modifies existing text, use MuPDF's Redaction API to draw a white box over the exact bounding coordinates of the old text. Overlay a FreeText annotation (or inject a new text stream) over that blank space using a standard, bundled system font (e.g., Arial/Helvetica).

### Directive D: Non-Destructive Editing (The Command Pattern)
- **The Pitfall:** Applying modifications (rotations, signatures) directly to the MuPDF context on every click makes Ctrl+Z (Undo) impossible and causes excessive disk/RAM I/O.
- **The Solution:** Maintain an Undo Stack: `Vec<PdfAction>` (e.g., `Action::Rotate(Page, Degrees)`, `Action::AddSignature(Page, X, Y)`). Apply these visually in the Iced GUI on the fly (e.g., rotate the image buffer in memory). Only apply the actual transformations to the MuPDF object when the user clicks "Save", executing the `Vec<Action>` queue as a single batch process.

### Directive E: Future-Proofing MuPDF Bindings
- **The Pitfall:** The high-level Rust wrapper for MuPDF (`mupdf` crate) may lack bindings for advanced C functions (like specific garbage collection flags or PKCS#7 signing).
- **The Solution:** Implement `bindgen` in the `build.rs` file of the `pdf_core` crate. This will automatically generate unsafe Rust bindings for every C function in `mupdf.h`. The team can write custom safe wrappers for specific advanced features without waiting for the community crate to update.

## 5. Feature Implementation Guide
1. **View & Navigate:** Engine: MuPDF extracts page dimensions and renders to an RGBA byte array. UI: Iced displays the array. Mouse wheel events trigger scale/zoom transforms on the Iced Image widget.
2. **Merge, Sort & Rotate:** Engine: Use MuPDF's `mutool` equivalent logic. Create a new empty PDF context, and graft the target page-trees into the new document.
3. **Fill & Sign:** Engine (Fill): MuPDF detects AcroForm widget coordinates. Iced renders standard TextInput widgets seamlessly overlaid on those exact screen coordinates. Upon save, write the text back to the AcroForm dictionary. Engine (Sign): Support PKCS#7 digital signatures. MuPDF handles the cryptography natively.
4. **Compress:** Engine: On save, utilize MuPDF's write options to rewrite the document. Enable the "garbage collection" flag to strip unreferenced objects and linearize the PDF.

## 6. OS Integration Strategy (Phase 1: Windows 10/11 Legacy)
We are bypassing the Windows 11 Sparse Package requirement for V1. We will use classic registry-based shell extensions.
Registry Keys required via the App Installer:
`HKEY_CLASSES_ROOT\SystemFileAssociations\.pdf\shell`
Add Merge, Compress.
Pass the command string as: `"C:\Path\To\pdf_cli.exe" --merge "%1"`
(Note: Because of Directive A, the IPC Daemon will catch multiple `%1` calls and route them correctly).

## 7. Development Milestones
- **Milestone 1:** The Engine Bridge. Setup `pdf_core` with `bindgen` and MuPDF. Write automated tests that merge two PDFs and render page 1 to a PNG on disk. (No UI yet).
- **Milestone 2:** The CLI & Daemon. Build `pdf_cli`. Ensure that running `pdf_cli --merge a.pdf b.pdf` works, and implement the Named Pipe IPC daemon to handle multi-select concurrent executions.
- **Milestone 3:** Basic GUI. Initialize Iced. Implement the background worker thread. Successfully render a PDF to the screen and allow the user to scroll smoothly.
- **Milestone 4:** Interactive Features. Implement the `Vec<Action>` undo stack. Add UI tools for Redaction (Editing), Rotation, and Form Filling.
- **Milestone 5:** Export & Compress. Tie the "Save" button to the batch-processing engine, applying compression and writing to disk. Add Registry keys for Windows context menu.
