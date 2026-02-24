use std::ffi::CString;
use std::path::Path;
use anyhow::{Result, anyhow};

use crate::context::PdfContext;
use crate::{fz_document, fz_drop_document, fz_open_document, fz_count_pages};

pub struct PdfDocument<'a> {
    pub(crate) ctx: &'a PdfContext,
    pub(crate) doc: *mut fz_document,
}

impl<'a> PdfDocument<'a> {
    pub fn open(ctx: &'a PdfContext, path: &Path) -> Result<Self> {
        let path_str = path.to_str().ok_or_else(|| anyhow!("Invalid path"))?;
        let c_path = CString::new(path_str)?;

        let doc = unsafe { fz_open_document(ctx.ctx, c_path.as_ptr()) };

        if doc.is_null() {
            return Err(anyhow!("Failed to open document: {}", path.display()));
        }

        Ok(PdfDocument { ctx, doc })
    }

    pub fn page_count(&self) -> Result<i32> {
        let count = unsafe { fz_count_pages(self.ctx.ctx, self.doc) };
        Ok(count)
    }
}

impl<'a> Drop for PdfDocument<'a> {
    fn drop(&mut self) {
        if !self.doc.is_null() {
            unsafe {
                fz_drop_document(self.ctx.ctx, self.doc);
            }
        }
    }
}
