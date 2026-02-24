use std::ptr;
use anyhow::{Result, anyhow};

use crate::{
    fz_context, fz_drop_context, fz_new_context_imp, fz_register_document_handlers,
    FZ_STORE_DEFAULT, FZ_VERSION,
};

pub struct PdfContext {
    pub(crate) ctx: *mut fz_context,
}

impl PdfContext {
    pub fn new() -> Result<Self> {
        let ctx = unsafe {
            // fz_new_context is a macro in C, we must call fz_new_context_imp
            fz_new_context_imp(
                ptr::null(),
                ptr::null(),
                FZ_STORE_DEFAULT as usize,
                FZ_VERSION.as_ptr() as *const _,
            )
        };

        if ctx.is_null() {
            return Err(anyhow!("Failed to initialize MuPDF context"));
        }

        unsafe {
            fz_register_document_handlers(ctx);
        }

        Ok(PdfContext { ctx })
    }
}

impl Drop for PdfContext {
    fn drop(&mut self) {
        if !self.ctx.is_null() {
            unsafe {
                fz_drop_context(self.ctx);
            }
        }
    }
}
