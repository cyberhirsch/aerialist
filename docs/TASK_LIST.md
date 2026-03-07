# Aerialist: Minimal PDF Utility Task List

## Project Initialization
- [x] Create Cargo workspace structure
- [x] Initialize pdf_core crate
- [x] Initialize pdf_cli crate
- [x] Initialize pdf_gui crate

## Milestone 1: The Engine Bridge
- [x] Configure pdf_core with bindgen for MuPDF
- [x] Implement MuPDF context and document loading
- [x] Implement page rendering to RGBA buffer
- [x] Implement PDF merging logic
- [x] Write automated tests for rendering and merging

## Milestone 2: CLI & IPC Daemon
- [x] Implement CLI using clap in pdf_cli
- [x] Implement Single-Instance Daemon using interprocess (Named Pipes)
- [x] Logic to collect file paths and trigger operations

## Milestone 3: Basic GUI (Basic Viewer)
- [x] Initialize Iced in pdf_gui
- [x] Implement background worker thread for MuPDF
- [x] Implement PDF page rendering and display
- [x] Implement smooth scrolling and zooming

## Milestone 4: Interactive Features (Non-Destructive)
- [x] Implement PdfAction enum and Undo Stack
- [x] Implement Rotation tool
- [x] Implement Redaction (Editing) tool
- [x] Implement Form Filling tool

## Milestone 5: Export & Finalization
- [x] Implement batch application of actions to MuPDF document
- [x] Implement robust save and overwrite logic
- [x] Trigger export from `pdf_cli` daemon and `pdf_gui` actions for context menus

## Milestone 6: Advanced UI & Navigation (3-Zone Architecture)
- [x] Implement permanent regular dark mode
- [x] Build Fixed 3-Zone Architecture layout (Top Menu, Side Menu, Canvas)
- [/] Top Menu Group A: File Operations
    - [x] Open (Functional - Native Dialog)
    - [x] Save (Functional - IPC Overwrite)
    - [x] Save As (Functional - Native Dialog)
    - [x] Print (Functional - System Dialog)
    - [x] Undo (Functional)
    - [x] Redo (Functional)
    - [x] Export (Functional IPC)
- [/] Top Menu Group B: Viewport State
    - [x] Pan Mode (Functional Toggle)
    - [x] Select Mode (Functional Toggle)
    - [x] Zoom In / Out Buttons (Functional)
    - [x] Zoom scale indicator (Functional)
    - [x] Fit Width / Fit Page (Functional)
- [/] Top Menu Group C: Navigation & Search
    - [x] First / Last Page (Functional)
    - [x] Prev / Next Page (Functional)
    - [x] Page jump / indicator (Functional)
    - [x] Search (Functional - Engine + UI)
- [x] Canvas & Hardware Controls
    - [x] Image buffer container
    - [x] Ctrl+Scroll Zoom
    - [x] Shift+Scroll Horizontal Pan
    - [x] Space+Drag / Middle-Drag Pro-Pan (Functional)

## Milestone 7: Advanced Editing & Context UI
- [/] Side Menu Top: Edit Tools & Properties
    - [x] Add / Replace Text (Functional)
    - [x] Redact (Functional)
    - [x] Add Image (Functional)
    - [x] Smart Property Bar (Functional Capture)
- [/] Side Menu Top: Forms & Signatures
    - [ ] Forms (Highlight, Draw Sig, Load Sig, Digital Cert, Flatten - UI only)
    - [x] Fill Form (Functional Detection & Selection + Sidebar Input)
- [/] Side Menu Top: Utility
    - [x] Compress / Append (Compress Functional)
    - [x] Scan Document (WIA Integration)
    - [x] Rotate Page (Functional)
- [/] Side Menu Bottom: Page Management
    - [x] Scrollable Thumbnail Grid
    - [x] Jump to page via thumbnail
    - [ ] Drag-and-drop thumbnail reordering
- [ ] Implement Smart Form-Filling (Hover effects, native Iced input widget spawning)
- [/] Context Menu: Right-Click logic
    - [x] Floating context menu tracking mouse coordinates
    - [ ] Execute actions based on coordinate data (Text, Image, AcroForm, Blank)

## Milestone 8: Engine Deep Dive & OS Integration
- [x] Implement "Smart Font Capture" via `fz_stext_page` for accurate text replacement properties (Functional in core)
- [x] Implement true text replacement (invisible redact + inject new text stream with matching metrics) (Functional in core/export)
- [ ] Extract and bundle standard fonts (Helvetica, etc) or use system fonts securely
- [x] OS Shell Integration: Build `.reg` file for Windows Explorer context menu
- [x] Implement Compression logic (`--compress` via CLI and UI with GC pass)
- [x] Bundle down to a single standalone `.exe` (< 20MB)
