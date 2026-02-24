# Handoff Memo - 2024-02-24

## Current State
Aerialist has evolved into a functional 3-Zone PDF editor. The bridge between the MuPDF engine and the Iced GUI is stable, supporting asynchronous rendering and real-time action previews via an Undo/Redo stack.

## Recently Completed
- **Smart Navigation**: Spacebar+Drag panning, Fit Width/Page, Shift+Scroll horizontal pan, and numerical page jumping.
- **Precision Editing**: "True Text Replacement" (Invisible Redact + Injected Stream) and "Smart Font Capture" (Geometry + Metrics).
- **Form Support**: Automatic detection and sidebar listing of AcroForm widgets.
- **Optimization**: Functional one-click compression (Garbage Collection + Linearization).
- **Context UI**: Fully coordinate-accurate right-click menu for object placement.
- **Native Print**: Integration with Windows Print Spooler via temp PDF export.
- **Native Scan**: Integrated Windows Scan Wizard (WIA) with automatic PDF appending.

## Next Targets (To-Do)
1.  **Search Engine**: Implement `fz_search_stext_page` logic in the worker and highlight findings on the canvas.
2.  **Signature Studio**: Add a small canvas/dialog for drawing a signature or loading a transparent PNG to be used in the `AddImage` action.
3.  **Merge / Append PDF**: Finalize the "Append PDF" button logic (already partially supported by worker merge logic).
4.  **Interactive Forms**: Implement native Iced input widget spawning over detected PDF widgets for direct "on-page" filling.
5.  **Thumbnail Drag-and-Drop**: Implement reordering of pages in the sidebar that updates the underlying document structure.
6.  **Bundling**: Finalize the resource bundling (Standard Fonts + MuPDF DLLs) for the standalone 20MB distributable.

## Known Technical Context
- **Coord Translation**: Screen to Page coords are: `(cursor.x - sidebar_width) / zoom` and `(cursor.y - top_menu_height) / zoom`. `sidebar_width` is 250px, `top_menu_height` is 60px.
- **Iced Version**: 0.10. Sequential `Element::from()` wrapping is required when mixing widget types in branches.
- **MuPDF**: Keep an eye on `pdf_page_from_fz_page` pointer management; always drop `fz_page` but be careful with `pdf_page` longevity.

---
*Session closed. Ready for Page Management and Search implementation tomorrow.*
