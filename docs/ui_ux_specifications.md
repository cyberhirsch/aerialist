# PROJECT: NATIVE-PDF (Minimalist Acrobat) UI/UX DESIGN SPECIFICATIONS

## 1. Core Philosophy & Theme
- **Aesthetic:** Professional Dark Mode (Permanent). No light mode.
- **UI Layout:** Fixed 3-Zone Architecture. No floating windows, no hidden ribbons, no pop-up dialogs.
- **Interaction:** Pro-Workflow. Heavy reliance on mouse-gestures and hardware shortcuts for speed.
- **Performance:** 60fps rendering via background threads. Immediate CLI response.

## 2. ZONE 1: THE TOP MENU (Global Controls)
Horizontal bar, fixed at top. Primary file and viewport actions.

**[Group A: File Operations]**
`[📂 Open]` | `[💾 Save]` | `[📑 Save As]` | `[🖨️ Print]` | `[↶ Undo]` | `[↷ Redo]`

**[Group B: Viewport State]**
`[🖐️ Pan Tool]` (Default) | `[↖️ Select Tool]`
`[ 150% ]` (Zoom Input: Editable text box)
`[⤢ Fit Width]` | `[📄 Fit Page]`

**[Group C: Navigation & Search]**
`[⏮ First]` | `[◀ Prev]` | `[ 5 / 24 ]` (Editable) | `[▶ Next]` | `[⏭ Last]`
`[🔍 Search...]` (Input Box) | `[∧]` | `[∨]`

## 3. ZONE 2: THE SIDE MENU (The Command Center)
Vertical bar, fixed at Left. Split into two permanent halves.

### TOP HALF: TOOLS & PROPERTIES
**Edit Tools:**
`[T Add Text]` | `[📝 Replace Text]` | `[⬛ Redact (Blackout)]` | `[🖼️ Add Image]`

**Smart Property Bar (Dynamic):**
- **Behavior:** If cursor is over existing text, these update automatically. If clicked, they override the tool.
- **Font:** `[ ◀ ] Helvetica [ ▶ ]` (Cycles Standard 14 Fonts)
- **Size:** `[ - ] 12 pt [ + ]` (Editable)
- **Style:** `[ B ]` | `[ I ]`
- **Color:** `[⬛]` `[⬜]` `[🟥]` `[🟦]` `[🟩]` (Direct Swatches)

**Forms & Signatures:**
`[☑ Highlight Fields]` | `[🖋️ Draw Sig]` | `[📁 Load Sig]` | `[🔒 Digital Cert]` | `[🛡️ Flatten]`

**Utility:**
`[🗜️ Compress]` | `[🔗 Append PDF]`

### BOTTOM HALF: PAGE MANAGEMENT
Scrollable thumbnail grid.
- **Actions:** `[⬆ Up]` | `[⬇ Down]` | `[↻ Rotate]` | `[✂️ Extract]` | `[🗑️ Delete]`
- **Thumbnails:** Direct drag-and-drop reordering within the grid.

## 4. ZONE 3: THE CANVAS & VIEWPORT
The main rendering area. Dark background (`#1A1A1A`), PDF pages rendered center-aligned.

**Hardware Controls (The "Blender/Figma" Logic):**
- **Zooming:** `Ctrl + Mouse Wheel`
- **Vertical Scroll:** `Mouse Wheel`
- **Horizontal Scroll:** `Shift + Mouse Wheel`
- **Pro-Pan (Overwrites Tool):** Hold `Spacebar + Drag` OR `Middle-Mouse Button + Drag`.

**Smart Form-Filling:**
- Hovering over a fillable field highlights it.
- Clicking an AcroForm field instantly spawns a native Iced input widget at the field’s coordinates.
- Properties Bar (Zone 2) updates to match the field’s font/size.

## 5. ZONE 4: CONTEXT MENU (Right-Click)
Context-aware floating menu. Options appear based on mouse-over coordinates.
- **Over Text:** `[ Copy Text ]` | `[ Replace Text ]` | `[ Redact Text ]`
- **Over Image:** `[ Copy Image ]` | `[ Redact Image ]` | `[ Delete Image ]`
- **Over AcroForm:** `[ Clear Field ]` | `[ Toggle Checkbox ]`
- **Over Blank Space:** `[ Add Text Here ]` | `[ Place Signature Here ]` | `[ Paste ]`
- **Over Thumbnail:** `[ Rotate 90° ]` | `[ Delete Page ]` | `[ Extract Page ]` | `[ Insert Blank Page Here ]`

## 6. KEY TECHNICAL LOGIC

### A. The "Smart Font Capture" (Essential)
- **Probe on Hover:** When Replace Text is active, the engine calls `mupdf_stext_page` to find the character under the cursor.
- **Extract Meta:** It identifies the `font_name`, `font_size`, and `color` of that specific character.
- **Update UI:** The Sidebar Properties Bar instantly updates to match.
- **Execute:** When the user types, the new text is written into the PDF stream using the exact same metrics, ensuring a seamless edit.

### B. Redact vs. Replace (Visuals)
- **Redact:** Permanently deletes underlying vector/text data; draws an opaque `#000000` rectangle.
- **Replace:** Invisibly redacts (transparent); injects new text stream at the same X/Y coordinates using the captured font metadata.

### C. OS Shell Integration
- **Multi-Select:** App logic uses a Named Pipe Daemon to catch multiple file paths from Windows Explorer and trigger a "Background Merge" without opening the full UI.
- **Instant Compress:** CLI command `native_pdf.exe --compress "file.pdf"` runs the MuPDF clean and garbage collection pass silently.

## 7. DEVELOPER DELIVERABLES
- **Binary:** A single standalone `.exe` (< 20MB).
- **UI:** Iced-based dark theme, zero-lag rendering.
- **Shell:** `.reg` file for Windows Explorer context menu integration (Merge, Compress).
- **License:** AGPL (MuPDF compliance).
