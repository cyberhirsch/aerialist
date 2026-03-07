# Aerialist: User Feedback & Bug Tracking

This document tracks bugs, missing features, and UX refinements identified during testing.

## 🔴 High Priority: Core UX & Rendering
- [x] **Scrolling Persistence**: Scrolling the canvas with mouse wheel or scrollbars is functional.
- [x] **Startup Visibility**: The main menu is fully visible and interactive on launch.

## 🖋️ Editing & Redaction
- [ ] **Redaction Confirm Workflow**: 
    - [ ] Implement interactive text selection for redaction.
    - [ ] Add a prominent "Confirm Redaction" button at the bottom of the sidebar when the redact tool is active.
- [ ] **Replace Text Cursor**: 
    - [ ] Change cursor to a text beam when the Replace tool is active.
    - [ ] Implement "Click-to-Redact-and-Type": Clicking should instantly redact the underlying word and allow typing over it.

## 📋 Forms & Signatures
- [ ] **Interactive Fill**: Implement on-page interactive form filling (Iced input widgets).
- [ ] **Signature Studio**:
    - [ ] Implement **Draw Signature** (Canvas-based drawing).
    - [ ] Implement **Load Signature** (Transparent PNG loading).
    - [ ] Add a **"Sign"** button/popup for selecting and applying signatures.

## 🛠️ Utilities & Compression
- [ ] **Inline Compression**: The "Compress" button should update the current document in-place rather than requiring a separate export.
- [ ] **Compression Metrics**: Show "File Size Before" vs. "File Size After" in the sidebar.
- [ ] **Compression Tuning**: 
    - [ ] Add options to reduce color depth.
    - [ ] Add gamma correction adjustment.

---
*Last updated: 2026-02-27*
