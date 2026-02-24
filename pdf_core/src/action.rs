#[derive(Debug, Clone)]
pub enum PdfAction {
    /// Rotate a page by a given angle in degrees (usually 90, 180, 270)
    Rotate { page_num: i32, degrees: f32 },
    /// Apply a blackout redaction over a specific bounding box
    Redact { page_num: i32, x: f32, y: f32, w: f32, h: f32 },
    /// Fill a specific form field by name with text
    FillForm { page_num: i32, field_name: String, value: String },
    /// Add custom text to a page
    AddText { page_num: i32, text: String, x: f32, y: f32, font: String, size: f32, color_hex: String },
    /// Replace text underlying a bounding box (combines Redact + AddText)
    ReplaceText { page_num: i32, text: String, x: f32, y: f32, w: f32, h: f32, font: String, size: f32, color_hex: String },
    /// Paste an image onto the canvas
    AddImage { page_num: i32, path: std::path::PathBuf, x: f32, y: f32, w: f32, h: f32 },
}

#[derive(Default, Debug, Clone)]
pub struct UndoStack {
    actions: Vec<PdfAction>,
    undo_index: usize, // Points to the next action to overwrite if new action is added. 
}

impl UndoStack {
    pub fn new() -> Self {
        Self {
            actions: Vec::new(),
            undo_index: 0,
        }
    }

    pub fn push(&mut self, action: PdfAction) {
        // If we've undone some actions and then push a new one, we drop the redo history.
        self.actions.truncate(self.undo_index);
        self.actions.push(action);
        self.undo_index += 1;
    }

    pub fn undo(&mut self) -> Option<PdfAction> {
        if self.undo_index > 0 {
            self.undo_index -= 1;
            Some(self.actions[self.undo_index].clone())
        } else {
            None
        }
    }

    pub fn redo(&mut self) -> Option<PdfAction> {
        if self.undo_index < self.actions.len() {
            let action = self.actions[self.undo_index].clone();
            self.undo_index += 1;
            Some(action)
        } else {
            None
        }
    }

    pub fn active_actions(&self) -> &[PdfAction] {
        &self.actions[..self.undo_index]
    }
    
    pub fn clear(&mut self) {
        self.actions.clear();
        self.undo_index = 0;
    }
}
