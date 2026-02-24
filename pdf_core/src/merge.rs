use std::ffi::CString;
use std::path::Path;
use anyhow::{Result, anyhow};

use crate::context::PdfContext;
use crate::document::PdfDocument;
use crate::{
    pdf_create_document, pdf_graft_page, pdf_save_document, pdf_specifics, pdf_drop_document, fz_drop_document,
    pdf_insert_page, fz_new_image_from_file, fz_drop_image, fz_image, 
    pdf_create_annot, pdf_set_annot_rect, pdf_set_annot_stamp_image,
    pdf_annot_type_PDF_ANNOT_STAMP, pdf_annot_type, fz_rect,
    pdf_add_page, pdf_load_page, pdf_drop_page
};

pub fn merge_pdfs_to_path(ctx: &PdfContext, input_paths: &[&Path], output_path: &Path) -> Result<()> {
    unsafe {
        // Create an empty PDF for the output
        let dst_doc = pdf_create_document(ctx.ctx);
        if dst_doc.is_null() {
            return Err(anyhow!("Failed to create destination document"));
        }

        let mut current_page_index = 0;

        for input in input_paths {
            let doc = PdfDocument::open(ctx, input)?;
            
            let src_pdf = pdf_specifics(ctx.ctx, doc.doc);
            if src_pdf.is_null() {
                pdf_drop_document(ctx.ctx, dst_doc);
                return Err(anyhow!("Cannot merge non-PDF document: {}", input.display()));
            }
            
            let pages = doc.page_count()?;
            for i in 0..pages {
                // Append the page. In many MuPDF pdf_*_page operations, passing -1 appends, 
                // but passing the exact index (current_page_index) is safer.
                pdf_graft_page(ctx.ctx, dst_doc, current_page_index, src_pdf, i);
                current_page_index += 1;
            }
        }

        // Save the composed document
        let out_c = CString::new(output_path.to_str().unwrap()).unwrap();
        // Passing NULL for options uses default save settings.
        pdf_save_document(ctx.ctx, dst_doc, out_c.as_ptr(), std::ptr::null());

        pdf_drop_document(ctx.ctx, dst_doc);
        Ok(())
    }
}

pub fn append_image_to_pdf(ctx: &PdfContext, pdf_path: &Path, image_path: &Path) -> Result<()> {
    unsafe {
        let doc = PdfDocument::open(ctx, pdf_path)?;
        let pdf = pdf_specifics(ctx.ctx, doc.doc);
        if pdf.is_null() {
            return Err(anyhow!("Target is not a PDF document"));
        }

        let img_doc = PdfDocument::open(ctx, image_path)?;
        let img_pdf = pdf_specifics(ctx.ctx, img_doc.doc);
        // If the image is not a PDF, MuPDF's specifics might return NULL.
        // But fz_open_document on an image creates a generic document.
        // We might need to use a different graft if it's not a PDF specifically.
        // Actually, if fz_open_document(image) doesn't return a PDF specifics, 
        // we can't use pdf_graft_page directly.
        
        // Alternative: Use fz_new_image_from_file and create a new page manually?
        // Or trust MuPDF to wrap it if we use the right open call.
        
        let src_pdf = if img_pdf.is_null() {
             // In MuPDF, if you open a JPG, it doesn't automatically become a "pdf_document".
             // It's just a "fz_document".
             return Err(anyhow!("Image-to-PDF grafting requires the image to be wrapped in a PDF. MuPDF can do this via 'mutool draw' style logic."));
        } else {
             img_pdf
        };

        let pages = img_doc.page_count()?;
        let dst_pages = doc.page_count()?;
        for i in 0..pages {
            pdf_graft_page(ctx.ctx, pdf, dst_pages + i, src_pdf, i);
        }

        let out_c = CString::new(pdf_path.to_str().unwrap()).unwrap();
        pdf_save_document(ctx.ctx, pdf, out_c.as_ptr(), std::ptr::null());

        Ok(())
    }
}

pub fn image_to_pdf(ctx: &PdfContext, image_path: &Path, pdf_path: &Path) -> Result<()> {
    unsafe {
        let doc = pdf_create_document(ctx.ctx);
        if doc.is_null() {
            return Err(anyhow!("Failed to create PDF document"));
        }

        let path_c = CString::new(image_path.to_str().unwrap()).unwrap();
        let img = fz_new_image_from_file(ctx.ctx, path_c.as_ptr());
        if img.is_null() {
            pdf_drop_document(ctx.ctx, doc);
            return Err(anyhow!("Failed to load image: {}", image_path.display()));
        }

        let w = (*img).w as f32;
        let h = (*img).h as f32;
        let rect = fz_rect { x0: 0.0, y0: 0.0, x1: w, y1: h };

        let page_obj = pdf_add_page(ctx.ctx, doc, rect, 0, std::ptr::null_mut(), std::ptr::null_mut());
        pdf_insert_page(ctx.ctx, doc, -1, page_obj);

        let page_count = crate::document::PdfDocument { ctx, doc: fz_doc_from_pdf_doc(ctx, doc) }.page_count().unwrap_or(1);
        let page = pdf_load_page(ctx.ctx, doc, page_count - 1);
        
        if page.is_null() {
            fz_drop_image(ctx.ctx, img);
            pdf_drop_document(ctx.ctx, doc);
            return Err(anyhow!("Failed to load inserted page"));
        }

        let annot = pdf_create_annot(ctx.ctx, page, pdf_annot_type_PDF_ANNOT_STAMP as pdf_annot_type);
        if !annot.is_null() {
            pdf_set_annot_rect(ctx.ctx, annot, rect);
            pdf_set_annot_stamp_image(ctx.ctx, annot, img);
        }

        let out_c = CString::new(pdf_path.to_str().unwrap()).unwrap();
        pdf_save_document(ctx.ctx, doc, out_c.as_ptr(), std::ptr::null());

        pdf_drop_page(ctx.ctx, page);
        fz_drop_image(ctx.ctx, img);
        pdf_drop_document(ctx.ctx, doc);
        Ok(())
    }
}

fn fz_doc_from_pdf_doc(ctx: &PdfContext, pdf: *mut crate::pdf_document) -> *mut crate::fz_document {
    // In MuPDF, a pdf_document can be cast to fz_document.
    pdf as *mut crate::fz_document
}
