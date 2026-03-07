use anyhow::{Result, anyhow};
use std::slice;

use crate::context::PdfContext;
use crate::document::PdfDocument;
use crate::action::PdfAction;
use crate::{
    fz_page, fz_load_page, fz_drop_page,
    fz_scale, fz_rotate, fz_concat, fz_device_rgb, fz_new_pixmap_from_page, 
    fz_drop_pixmap, fz_pixmap_width, fz_pixmap_height, 
    fz_pixmap_samples, fz_pixmap_stride, fz_pixmap_components,
    fz_clear_pixmap_rect_with_value, fz_irect,
    fz_stext_page, fz_new_stext_page_from_page, fz_drop_stext_page,
    fz_new_output_with_buffer, fz_print_stext_page_as_text, fz_drop_output,
    fz_new_buffer, fz_drop_buffer, fz_buffer_storage,
    fz_font_name, fz_font, fz_stext_block, fz_stext_line, fz_stext_char,
    fz_rect, fz_bound_page, fz_search_stext_page, fz_quad,
    pdf_page_from_fz_page, pdf_first_widget, pdf_next_widget, pdf_annot_rect, pdf_annot_field_label,
};

pub struct PdfPage<'a> {
    pub(crate) ctx: &'a PdfContext,
    pub(crate) page: *mut fz_page,
}

#[derive(Debug, Clone)]
pub struct ImageBuffer {
    pub width: u32,
    pub height: u32,
    pub stride: u32,
    pub components: u32,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone)]
pub struct TextMetadata {
    pub font: String,
    pub size: f32,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

#[derive(Debug, Clone)]
pub struct SearchHit {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
}

#[derive(Debug, Clone)]
pub struct PdfWidget {
    pub name: String,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl<'a> PdfPage<'a> {
    pub fn load(doc: &'a PdfDocument<'a>, page_number: i32) -> Result<Self> {
        let page = unsafe { fz_load_page(doc.ctx.ctx, doc.doc, page_number) };
        if page.is_null() {
            return Err(anyhow!("Failed to load page {}", page_number));
        }
        Ok(PdfPage { ctx: doc.ctx, page })
    }

    /// Enumerates AcroForm widgets on the page
    pub fn get_widgets(&self) -> Result<Vec<PdfWidget>> {
        let mut widgets = Vec::new();
        unsafe {
            let pdf_page = pdf_page_from_fz_page(self.ctx.ctx, self.page);
            if pdf_page.is_null() {
                return Ok(Vec::new());
            }

            let mut widget = pdf_first_widget(self.ctx.ctx, pdf_page);
            while !widget.is_null() {
                let rect = pdf_annot_rect(self.ctx.ctx, widget);
                let label_ptr = pdf_annot_field_label(self.ctx.ctx, widget);
                let name = if !label_ptr.is_null() {
                    std::ffi::CStr::from_ptr(label_ptr).to_string_lossy().into_owned()
                } else {
                    "Unknown".to_string()
                };

                widgets.push(PdfWidget {
                    name,
                    x: rect.x0,
                    y: rect.y0,
                    w: rect.x1 - rect.x0,
                    h: rect.y1 - rect.y0,
                });

                widget = pdf_next_widget(self.ctx.ctx, widget);
            }
        }
        Ok(widgets)
    }

    /// Returns the page bounding box at 72dpi
    pub fn get_size(&self) -> Result<(f32, f32)> {
        unsafe {
            let rect = fz_bound_page(self.ctx.ctx, self.page);
            Ok((rect.x1 - rect.x0, rect.y1 - rect.y0))
        }
    }

    /// Renders the page to an RGBA buffer, dynamically applying interactive transformations.
    pub fn render_to_rgba(&self, zoom_scale: f32, actions: &[PdfAction], highlights: &[SearchHit]) -> Result<ImageBuffer> {
        unsafe {
            let mut total_rotation = 0.0;
            
            for action in actions {
                if let PdfAction::Rotate { degrees, .. } = action {
                    total_rotation += degrees;
                }
            }
            
            let scale_ctm = fz_scale(zoom_scale, zoom_scale);
            let rotate_ctm = fz_rotate(total_rotation);
            let ctm = fz_concat(scale_ctm, rotate_ctm);
            
            let colorspace = fz_device_rgb(self.ctx.ctx);
            // Request an alpha channel (alpha = 1) for RGBA
            let pixmap = fz_new_pixmap_from_page(self.ctx.ctx, self.page, ctm, colorspace, 1);
            
            if pixmap.is_null() {
                return Err(anyhow!("Failed to render page to pixmap"));
            }
            
            // Apply Redactions directly over the resulting buffer using the scaled dimensions
            for action in actions {
                if let PdfAction::Redact { x, y, w, h, .. } = action {
                    // Coordinates arrive unscaled usually, so multiply by zoom
                    let rx = (*x * zoom_scale) as i32;
                    let ry = (*y * zoom_scale) as i32;
                    let rw = (*w * zoom_scale) as i32;
                    let rh = (*h * zoom_scale) as i32;
                    
                    let rect = fz_irect {
                        x0: rx,
                        y0: ry,
                        x1: rx + rw,
                        y1: ry + rh,
                    };
                    
                    // Fills the rect with black
                    fz_clear_pixmap_rect_with_value(self.ctx.ctx, pixmap, 0, rect);
                } else if let PdfAction::AddText { x, y, text, size, color_hex, .. } = action {
                    // Placeholder for text rendering on pixmap using MuPDF's draw_text or similar.
                    // For now, we will at least draw a small marker or just log it.
                    // In a real implementation, we'd use fz_show_text.
                } else if let PdfAction::AddImage { x, y, w, h, .. } = action {
                    // Placeholder for image rendering. 
                    let rx = (*x * zoom_scale) as i32;
                    let ry = (*y * zoom_scale) as i32;
                    let rw = (*w * zoom_scale) as i32;
                    let rh = (*h * zoom_scale) as i32;
                    let rect = fz_irect { x0: rx, y0: ry, x1: rx + rw, y1: ry + rh };
                    
                    // Fill with a gray placeholder for the image
                    fz_clear_pixmap_rect_with_value(self.ctx.ctx, pixmap, 128, rect);
                }
            }

            let width = fz_pixmap_width(self.ctx.ctx, pixmap) as u32;
            let height = fz_pixmap_height(self.ctx.ctx, pixmap) as u32;
            let stride = fz_pixmap_stride(self.ctx.ctx, pixmap) as u32;
            let components = fz_pixmap_components(self.ctx.ctx, pixmap) as u32;
            let samples_ptr = fz_pixmap_samples(self.ctx.ctx, pixmap);
            
            let data_length = (stride * height) as usize;
            
            // create a copy of the pixel data so we can securely drop the MuPDF pixmap
            let slice = slice::from_raw_parts(samples_ptr, data_length);
            let mut data = slice.to_vec();
            
            // MuPDF renders with premultiplied alpha. Blend onto a solid white background 
            // so text isn't drawn over black inside our dark mode UI.
            if components == 4 {
                for chunk in data.chunks_exact_mut(4) {
                    let inv_a = 255 - chunk[3];
                    chunk[0] = chunk[0].saturating_add(inv_a);
                    chunk[1] = chunk[1].saturating_add(inv_a);
                    chunk[2] = chunk[2].saturating_add(inv_a);
                    chunk[3] = 255; // Set solid opaque
                }
            }

            fz_drop_pixmap(self.ctx.ctx, pixmap);

            // Apply Search Highlights (Yellow semi-transparent overlay)
            for hit in highlights {
                let rx = (hit.x0 * zoom_scale) as u32;
                let ry = (hit.y0 * zoom_scale) as u32;
                let rw = ((hit.x1 - hit.x0) * zoom_scale) as u32;
                let rh = ((hit.y1 - hit.y0) * zoom_scale) as u32;

                for y_pixel in ry..(ry + rh) {
                    if y_pixel >= height { continue; }
                    for x_pixel in rx..(rx + rw) {
                        if x_pixel >= width { continue; }
                        let idx = (y_pixel * stride + x_pixel * components) as usize;
                        if idx + 2 < data.len() {
                            // Simple additive blending for yellow
                            data[idx] = data[idx].saturating_add(100).min(255); // More Red
                            data[idx+1] = data[idx+1].saturating_add(100).min(255); // More Green
                        }
                    }
                }
            }

            Ok(ImageBuffer {
                width,
                height,
                stride,
                components,
                data
            })
        }
    }

    /// Extracts text from the page.
    pub fn extract_text(&self) -> Result<String> {
        unsafe {
            let stext = fz_new_stext_page_from_page(self.ctx.ctx, self.page, std::ptr::null());
            if stext.is_null() {
                return Err(anyhow!("Failed to create stext page"));
            }

            let buf = fz_new_buffer(self.ctx.ctx, 1024);
            let out = fz_new_output_with_buffer(self.ctx.ctx, buf);
            
            fz_print_stext_page_as_text(self.ctx.ctx, out, stext);
            
            let mut data: *mut u8 = std::ptr::null_mut();
            let len = fz_buffer_storage(self.ctx.ctx, buf, &mut data);
            
            let text = if len > 0 && !data.is_null() {
                let s = std::slice::from_raw_parts(data, len);
                String::from_utf8_lossy(s).into_owned()
            } else {
                String::new()
            };

            fz_drop_output(self.ctx.ctx, out);
            fz_drop_buffer(self.ctx.ctx, buf);
            fz_drop_stext_page(self.ctx.ctx, stext);
            
            Ok(text)
        }
    }

    /// Finds font name, size and geometry at a given location in page coordinates.
    pub fn get_text_metadata_at(&self, x: f32, y: f32) -> Result<Option<TextMetadata>> {
        unsafe {
            let stext = fz_new_stext_page_from_page(self.ctx.ctx, self.page, std::ptr::null());
            if stext.is_null() {
                return Err(anyhow!("Failed to create stext page"));
            }

            let mut block = (*stext).first_block;
            while !block.is_null() {
                let b = *block;
                // Check if point is inside block bbox
                if x >= b.bbox.x0 && x <= b.bbox.x1 && y >= b.bbox.y0 && y <= b.bbox.y1 {
                    if b.type_ == 0 { // FZ_STEXT_BLOCK_TEXT
                        let mut line = b.u.t.first_line;
                        while !line.is_null() {
                            let l = *line;
                            if x >= l.bbox.x0 && x <= l.bbox.x1 && y >= l.bbox.y0 && y <= l.bbox.y1 {
                                let mut ch = l.first_char;
                                while !ch.is_null() {
                                    let c = *ch;
                                    // Use character quad for precision
                                    // A point is inside a quad if it's within the range of its vertices for axis-aligned
                                    // For simplicity and standard PDFs, we check against min/max of quad vertices.
                                    let x0 = c.quad.ul.x.min(c.quad.ll.x).min(c.quad.ur.x).min(c.quad.lr.x);
                                    let x1 = c.quad.ul.x.max(c.quad.ll.x).max(c.quad.ur.x).max(c.quad.lr.x);
                                    let y0 = c.quad.ul.y.min(c.quad.ll.y).min(c.quad.ur.y).min(c.quad.lr.y);
                                    let y1 = c.quad.ul.y.max(c.quad.ll.y).max(c.quad.ur.y).max(c.quad.lr.y);

                                    if x >= x0 && x <= x1 && y >= y0 && y <= y1 {
                                        let font_name = if !c.font.is_null() {
                                            let name_ptr = fz_font_name(self.ctx.ctx, c.font);
                                            if !name_ptr.is_null() {
                                                std::ffi::CStr::from_ptr(name_ptr).to_string_lossy().into_owned()
                                            } else {
                                                "Unknown".to_string()
                                            }
                                        } else {
                                            "Unknown".to_string()
                                        };
                                    let meta = TextMetadata {
                                        font: font_name,
                                        size: c.size,
                                        x: l.bbox.x0,
                                        y: l.bbox.y0,
                                        w: l.bbox.x1 - l.bbox.x0,
                                        h: l.bbox.y1 - l.bbox.y0,
                                    };
                                    fz_drop_stext_page(self.ctx.ctx, stext);
                                    return Ok(Some(meta));
                                    }
                                    ch = c.next;
                                }
                            }
                            line = l.next;
                        }
                    }
                }
                block = b.next;
            }

            fz_drop_stext_page(self.ctx.ctx, stext);
            Ok(None)
        }
    }

    /// Searches for text on the page and returns a list of hit rectangles.
    pub fn search_text(&self, needle: &str) -> Result<Vec<SearchHit>> {
        unsafe {
            let stext = fz_new_stext_page_from_page(self.ctx.ctx, self.page, std::ptr::null());
            if stext.is_null() {
                return Err(anyhow!("Failed to create stext page"));
            }

            let needle_c = std::ffi::CString::new(needle)?;
            let mut quads = vec![std::mem::zeroed::<fz_quad>(); 512];
            let mut hit_mark: i32 = 0;
            
            let n = fz_search_stext_page(
                self.ctx.ctx, 
                stext, 
                needle_c.as_ptr(), 
                &mut hit_mark, 
                quads.as_mut_ptr(), 
                quads.len() as i32
            );
            
            fz_drop_stext_page(self.ctx.ctx, stext);
            
            let mut results = Vec::new();
            for i in 0..n as usize {
                let q = quads[i];
                results.push(SearchHit {
                    x0: q.ul.x.min(q.ll.x).min(q.ur.x).min(q.lr.x),
                    y0: q.ul.y.min(q.ur.y).min(q.ll.y).min(q.lr.y),
                    x1: q.ul.x.max(q.ll.x).max(q.ur.x).max(q.lr.x),
                    y1: q.ul.y.max(q.ur.y).max(q.ll.y).max(q.lr.y),
                });
            }
            
            Ok(results)
        }
    }
}

impl<'a> Drop for PdfPage<'a> {
    fn drop(&mut self) {
        if !self.page.is_null() {
            unsafe {
                fz_drop_page(self.ctx.ctx, self.page);
            }
        }
    }
}
