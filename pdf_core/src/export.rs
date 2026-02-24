use crate::context::PdfContext;
use crate::action::PdfAction;
use crate::{
    pdf_specifics, pdf_save_document, pdf_page_from_fz_page,
    pdf_create_annot, pdf_set_annot_rect, pdf_apply_redaction,
    pdf_redact_options, fz_rect, pdf_annot_type_PDF_ANNOT_REDACT,
    pdf_annot_type_PDF_ANNOT_FREE_TEXT, pdf_annot_type_PDF_ANNOT_STAMP,
    pdf_default_write_options, pdf_write_options,
    pdf_lookup_page_obj, pdf_dict_put_int, pdf_new_name,
    pdf_set_field_value, pdf_lookup_field, fz_load_page, fz_drop_page,
    pdf_annot_type, pdf_obj, fz_open_document, fz_drop_document,
    pdf_trailer, pdf_dict_gets,
    pdf_set_annot_contents, pdf_set_annot_default_appearance,
    fz_new_image_from_file, pdf_set_annot_stamp_image, fz_drop_image,
    pdf_annot_request_resynthesis,
};
use std::path::Path;
use anyhow::{Result, anyhow};
use std::ffi::CString;

/// Open a PDF, apply actions chronologically, and save to output_path
pub fn apply_actions_and_save(
    ctx: &PdfContext,
    input_path: &Path,
    output_path: &Path,
    actions: &[PdfAction],
) -> Result<()> {
    let in_path_str = input_path.to_str().ok_or_else(|| anyhow!("Invalid input path"))?;
    let in_c_path = CString::new(in_path_str)?;

    let out_path_str = output_path.to_str().ok_or_else(|| anyhow!("Invalid output path"))?;
    let out_c_path = CString::new(out_path_str)?;

    unsafe {
        // 1. Open Document
        let doc = fz_open_document(ctx.ctx, in_c_path.as_ptr());
        if doc.is_null() {
            return Err(anyhow!("Failed to open document for export: {}", input_path.display()));
        }

        let pdf_doc = pdf_specifics(ctx.ctx, doc);
        if pdf_doc.is_null() {
            fz_drop_document(ctx.ctx, doc);
            return Err(anyhow!("Document is not a PDF"));
        }

        // 2. Apply Actions
        for action in actions {
            match action {
                PdfAction::Rotate { page_num, degrees } => {
                    let page_obj = pdf_lookup_page_obj(ctx.ctx, pdf_doc, *page_num);
                    if !page_obj.is_null() {
                        let name = pdf_new_name(ctx.ctx, b"Rotate\0".as_ptr() as *const _);
                        pdf_dict_put_int(ctx.ctx, page_obj, name, *degrees as i64);
                    }
                }
                PdfAction::Redact { page_num, x, y, w, h } => {
                    let fz_page = fz_load_page(ctx.ctx, doc, *page_num);
                    if !fz_page.is_null() {
                        let pdf_page = pdf_page_from_fz_page(ctx.ctx, fz_page);
                        if !pdf_page.is_null() {
                            let annot = pdf_create_annot(ctx.ctx, pdf_page, pdf_annot_type_PDF_ANNOT_REDACT as pdf_annot_type);
                            if !annot.is_null() {
                                let rect = fz_rect {
                                    x0: *x,
                                    y0: *y,
                                    x1: *x + *w,
                                    y1: *y + *h,
                                };
                                pdf_set_annot_rect(ctx.ctx, annot, rect);
                                
                                let mut opts = pdf_redact_options {
                                    black_boxes: 1,
                                    image_method: 0,
                                    line_art: 1,
                                    text: 1,
                                };
                                pdf_apply_redaction(ctx.ctx, annot, &mut opts);
                            }
                        }
                        fz_drop_page(ctx.ctx, fz_page);
                    }
                }
                PdfAction::FillForm { page_num: _, field_name, value } => {
                    let trailer = pdf_trailer(ctx.ctx, pdf_doc);
                    let root = pdf_dict_gets(ctx.ctx, trailer, b"Root\0".as_ptr() as *const _);
                    let acroform = pdf_dict_gets(ctx.ctx, root, b"AcroForm\0".as_ptr() as *const _);
                    
                    if !acroform.is_null() {
                        let c_field_name = CString::new(field_name.clone()).unwrap();
                        let field = pdf_lookup_field(ctx.ctx, acroform, c_field_name.as_ptr());
                        if !field.is_null() {
                            let c_val = CString::new(value.clone()).unwrap();
                            pdf_set_field_value(ctx.ctx, pdf_doc, field, c_val.as_ptr(), 0);
                        }
                    }
                }
                PdfAction::AddText { page_num, text, x, y, font, size, color_hex } => {
                    let fz_page = fz_load_page(ctx.ctx, doc, *page_num);
                    if !fz_page.is_null() {
                        let pdf_page = pdf_page_from_fz_page(ctx.ctx, fz_page);
                        if !pdf_page.is_null() {
                            let annot = pdf_create_annot(ctx.ctx, pdf_page, pdf_annot_type_PDF_ANNOT_FREE_TEXT as pdf_annot_type);
                            if !annot.is_null() {
                                let rect = fz_rect {
                                    x0: *x,
                                    y0: *y,
                                    x1: *x + 1000.0, // Large enough width
                                    y1: *y + *size * 1.5,
                                };
                                pdf_set_annot_rect(ctx.ctx, annot, rect);
                                let c_text = CString::new(text.clone()).unwrap();
                                pdf_set_annot_contents(ctx.ctx, annot, c_text.as_ptr());
                                
                                let c_font = CString::new(font.clone()).unwrap();
                                let rgb = hex_to_rgb(color_hex);
                                pdf_set_annot_default_appearance(ctx.ctx, annot, c_font.as_ptr(), *size, 3, rgb.as_ptr());
                                pdf_annot_request_resynthesis(ctx.ctx, annot);
                            }
                        }
                        fz_drop_page(ctx.ctx, fz_page);
                    }
                }
                PdfAction::ReplaceText { page_num, text, x, y, w, h, font, size, color_hex } => {
                    let fz_page = fz_load_page(ctx.ctx, doc, *page_num);
                    if !fz_page.is_null() {
                        let pdf_page = pdf_page_from_fz_page(ctx.ctx, fz_page);
                        if !pdf_page.is_null() {
                            // 1. Redact existing area (invisible redact)
                            let red_annot = pdf_create_annot(ctx.ctx, pdf_page, pdf_annot_type_PDF_ANNOT_REDACT as pdf_annot_type);
                            if !red_annot.is_null() {
                                let rect = fz_rect { x0: *x, y0: *y, x1: *x + *w, y1: *y + *h };
                                pdf_set_annot_rect(ctx.ctx, red_annot, rect);
                                let mut opts = pdf_redact_options {
                                    black_boxes: 0,
                                    image_method: 0,
                                    line_art: 1,
                                    text: 1,
                                };
                                pdf_apply_redaction(ctx.ctx, red_annot, &mut opts);
                            }
                            
                            // 2. Add New Text
                            let text_annot = pdf_create_annot(ctx.ctx, pdf_page, pdf_annot_type_PDF_ANNOT_FREE_TEXT as pdf_annot_type);
                            if !text_annot.is_null() {
                                let rect = fz_rect { x0: *x, y0: *y, x1: *x + *w, y1: *y + *h };
                                pdf_set_annot_rect(ctx.ctx, text_annot, rect);
                                let c_text = CString::new(text.clone()).unwrap();
                                pdf_set_annot_contents(ctx.ctx, text_annot, c_text.as_ptr());
                                
                                let c_font = CString::new(font.clone()).unwrap();
                                let rgb = hex_to_rgb(color_hex);
                                pdf_set_annot_default_appearance(ctx.ctx, text_annot, c_font.as_ptr(), *size, 3, rgb.as_ptr());
                                pdf_annot_request_resynthesis(ctx.ctx, text_annot);
                            }
                        }
                        fz_drop_page(ctx.ctx, fz_page);
                    }
                }
                PdfAction::AddImage { page_num, path, x, y, w, h } => {
                    let fz_page = fz_load_page(ctx.ctx, doc, *page_num);
                    if !fz_page.is_null() {
                        let pdf_page = pdf_page_from_fz_page(ctx.ctx, fz_page);
                        if !pdf_page.is_null() {
                            let path_str = path.to_str().unwrap_or("");
                            let c_path = CString::new(path_str).unwrap();
                            let img = fz_new_image_from_file(ctx.ctx, c_path.as_ptr());
                            if !img.is_null() {
                                let annot = pdf_create_annot(ctx.ctx, pdf_page, pdf_annot_type_PDF_ANNOT_STAMP as pdf_annot_type);
                                if !annot.is_null() {
                                    let rect = fz_rect { x0: *x, y0: *y, x1: *x + *w, y1: *y + *h };
                                    pdf_set_annot_rect(ctx.ctx, annot, rect);
                                    pdf_set_annot_stamp_image(ctx.ctx, annot, img);
                                }
                                fz_drop_image(ctx.ctx, img);
                            }
                        }
                        fz_drop_page(ctx.ctx, fz_page);
                    }
                }
            }
        }

        // 3. Save Document
        let mut write_opts = pdf_default_write_options;
        pdf_save_document(ctx.ctx, pdf_doc, out_c_path.as_ptr(), &mut write_opts);

        // 4. Cleanup
        fz_drop_document(ctx.ctx, doc);
    }
    
    Ok(())
}

/// Simple helper to apply compression and garbage collection
pub fn compress_pdf(
    ctx: &PdfContext,
    input_path: &Path,
    output_path: &Path,
) -> Result<()> {
    let in_path_str = input_path.to_str().ok_or_else(|| anyhow!("Invalid input path"))?;
    let in_c_path = CString::new(in_path_str)?;

    let out_path_str = output_path.to_str().ok_or_else(|| anyhow!("Invalid output path"))?;
    let out_c_path = CString::new(out_path_str)?;

    unsafe {
        let doc = fz_open_document(ctx.ctx, in_c_path.as_ptr());
        if doc.is_null() {
            return Err(anyhow!("Failed to open document for compression: {}", input_path.display()));
        }

        let pdf_doc = pdf_specifics(ctx.ctx, doc);
        if pdf_doc.is_null() {
            fz_drop_document(ctx.ctx, doc);
            return Err(anyhow!("Document is not a PDF"));
        }

        let mut write_opts = pdf_default_write_options;
        write_opts.do_compress = 1;
        write_opts.do_compress_images = 1;
        write_opts.do_compress_fonts = 1;
        write_opts.do_garbage = 3; // Extensive garbage collection
        write_opts.do_clean = 1;   // Clean and linearize if possible

        pdf_save_document(ctx.ctx, pdf_doc, out_c_path.as_ptr(), &mut write_opts);

        fz_drop_document(ctx.ctx, doc);
    }
    
    Ok(())
}

fn hex_to_rgb(hex: &str) -> [f32; 3] {
    let hex = hex.trim_start_matches('#');
    if hex.len() != 6 {
        return [0.0, 0.0, 0.0];
    }
    let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0) as f32 / 255.0;
    let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0) as f32 / 255.0;
    let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0) as f32 / 255.0;
    [r, g, b]
}
