# Changelog

All notable changes to the Aerialist PDF Utility will be documented in this file.

## [v0.1.0-alpha] - 2024-02-24

### Added
- **Core Engine (pdf_core)**:
    - **Smart Font Capture**: Implemented `fz_stext_page` bridge to extract font name, size, and precise bounding box geometry at any coordinate.
    - **True Text Replacement**: Sophisticated text manipulation via non-destructive actions. Uses invisible redaction of original content followed by a fresh PDF stream injection using matching metrics.
    - **Action Pipeline**: Implemented `PdfAction` variants for `Redact`, `AddText`, `AddImage`, `Rotate`, and `FillForm` with real-time rendering support on the image buffer.
    - **AcroForm Support**: Added `get_widgets` to detect and list interactive form fields.
    - **Optimization**: Implemented `compress_pdf` utilizing MuPDF's garbage collection and linearize passes for file size reduction.
    - **Page Utilities**: Added `get_size` for physical dimension retrieval (72dpi).

- **GUI Application (pdf_gui)**:
    - **3-Zone Layout**: Implemented a professional dark-mode UI with a Top Toolbar, a contextual Sidebar, and a performant Canvas.
    - **Pro-Panning Controls**: Added industry-standard "Spacebar + Drag" and "Middle Mouse" panning logic.
    - **Adaptive Zooming**: Implemented "Fit Width" and "Fit Page" modes using engine-queried page metrics.
    - **Advanced Navigation**: Added First/Last page jumps and a numerical `text_input` for direct page jumping.
    - **Context Menu**: Implemented a right-click menu that translates screen coordinates to PDF page coordinates for precise object placement.
    - **Thumbnail System**: sidebar grid for visual page management.
    - **Form Interaction**: Widgets are now detected and listed in the sidebar for one-click form filling.
    - **Iced Implementation**: migrated to a stable background worker pattern to prevent UI hangs during heavy render operations.

- **CLI & Integration**:
    - **Daemon IPC**: Implemented Named Pipes (via `interprocess`) to allow a single instance to handle multiple file open requests from the OS.
    - **Windows Shell Integration**: Generated `.reg` scripts for "Open with Aerialist" context menu support in Explorer.

### Improved
- **Rendering Pipeline**: Enhanced RGBA rendering with alpha-blending onto a solid white background to ensure text readability in dark mode.
- **Undo/Redo**: Added a robust `UndoStack` to manage `PdfAction` history.
- **Horizontal Scroll**: Added `Shift + Scroll` support for horizontal canvas movement.

### Fixed
- Fixed coordinate translation bugs when the canvas is zoomed or scrolled.
- Resolved type mismatch errors in Iced layout components.
- Fixed MuPDF context leaking by implementing the `Drop` trait for `PdfPage` and `PdfDocument`.

---
*Aerialist - Precision PDF Manipulation*
