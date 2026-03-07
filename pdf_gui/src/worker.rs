use std::path::PathBuf;
use tokio::sync::{mpsc, oneshot};

use pdf_core::{PdfContext, PdfDocument, PdfPage, page::{TextMetadata, PdfWidget, SearchHit}};
use pdf_core::page::ImageBuffer;

pub enum PdfWorkerCommand {
    LoadDocument {
        path: PathBuf,
        reply: oneshot::Sender<Result<i32, String>>,
    },
    RenderPage {
        page_num: i32,
        zoom: f32,
        actions: Vec<pdf_core::action::PdfAction>,
        highlights: Vec<SearchHit>,
        reply: oneshot::Sender<Result<ImageBuffer, String>>,
    },
    ExportDocument {
        out_path: PathBuf,
        actions: Vec<pdf_core::action::PdfAction>,
        reply: oneshot::Sender<Result<(), String>>,
    },
    CaptureFont {
        page_num: i32,
        x: f32,
        y: f32,
        reply: oneshot::Sender<Result<Option<TextMetadata>, String>>,
    },
    GetPageSize {
        page_num: i32,
        reply: oneshot::Sender<Result<(f32, f32), String>>,
    },
    CompressDocument {
        reply: oneshot::Sender<Result<(), String>>,
    },
    GetWidgets {
        page_num: i32,
        reply: oneshot::Sender<Result<Vec<PdfWidget>, String>>,
    },
    AppendImage {
        path: PathBuf,
        reply: oneshot::Sender<Result<(), String>>,
    },
    SearchPage {
        page_num: i32,
        needle: String,
        reply: oneshot::Sender<Result<Vec<SearchHit>, String>>,
    },
}

pub fn start_pdf_worker() -> mpsc::Sender<PdfWorkerCommand> {
    let (tx, mut rx) = mpsc::channel::<PdfWorkerCommand>(32);

    std::thread::spawn(move || {
        let ctx = match PdfContext::new() {
            Ok(c) => c,
            Err(e) => {
                eprintln!("Failed to initialize MuPDF in worker thread: {}", e);
                return;
            }
        };

        // We can only hold one document at a time in this simple version
        // To be safe against lifetimes, we'll recreate the document per request,
        // or hold ownership carefully.
        // Wait, `PdfDocument<'a>` has a lifetime bound to `PdfContext`.
        // We can't easily store it across loops without self-referential structs.
        // So we will just parse the file path each time, OR we can unsafe-cast lifetimes.
        // For a basic viewer MVP, it's fast enough to open the document, render, and close.
        // Even better: read file into memory, but `fz_open_document` takes a path.
        // Wait! `PdfDocument` can be held if it's in the same scope as `ctx`.
        
        let mut current_doc_path: Option<PathBuf> = None;

        while let Some(cmd) = rx.blocking_recv() {
            match cmd {
                PdfWorkerCommand::LoadDocument { path, reply } => {
                    let doc_res = PdfDocument::open(&ctx, &path);
                    match doc_res {
                        Ok(doc) => {
                            let count = doc.page_count().unwrap_or(0);
                            current_doc_path = Some(path.clone());
                            let _ = reply.send(Ok(count));
                        }
                        Err(e) => {
                            let _ = reply.send(Err(e.to_string()));
                        }
                    }
                }
                PdfWorkerCommand::RenderPage { page_num, zoom, actions, highlights, reply } => {
                    if let Some(path) = &current_doc_path {
                        let doc_res = PdfDocument::open(&ctx, path);
                        if let Ok(doc) = doc_res {
                            let page_res = PdfPage::load(&doc, page_num);
                            match page_res {
                                Ok(page) => {
                                    match page.render_to_rgba(zoom, &actions, &highlights) {
                                        Ok(img) => { let _ = reply.send(Ok(img)); }
                                        Err(e) => { let _ = reply.send(Err(e.to_string())); }
                                    }
                                }
                                Err(e) => {
                                    let _ = reply.send(Err(e.to_string()));
                                }
                            }
                        } else {
                            let _ = reply.send(Err("Failed to open current document".to_string()));
                        }
                    } else {
                        let _ = reply.send(Err("No document loaded".to_string()));
                    }
                }
                PdfWorkerCommand::ExportDocument { out_path, actions, reply } => {
                    if let Some(path) = &current_doc_path {
                        match pdf_core::export::apply_actions_and_save(&ctx, path, &out_path, &actions) {
                            Ok(_) => { let _ = reply.send(Ok(())); }
                            Err(e) => { let _ = reply.send(Err(e.to_string())); }
                        }
                    } else {
                        let _ = reply.send(Err("No document loaded".to_string()));
                    }
                }
                PdfWorkerCommand::CaptureFont { page_num, x, y, reply } => {
                    if let Some(path) = &current_doc_path {
                        let doc_res = PdfDocument::open(&ctx, path);
                        if let Ok(doc) = doc_res {
                            let page_res = PdfPage::load(&doc, page_num);
                            match page_res {
                                Ok(page) => {
                                    match page.get_text_metadata_at(x, y) {
                                        Ok(meta) => { let _ = reply.send(Ok(meta)); }
                                        Err(e) => { let _ = reply.send(Err(e.to_string())); }
                                    }
                                }
                                Err(e) => { let _ = reply.send(Err(e.to_string())); }
                            }
                        } else {
                            let _ = reply.send(Err("Failed to open document".to_string()));
                        }
                    } else {
                        let _ = reply.send(Err("No document loaded".to_string()));
                    }
                }
                PdfWorkerCommand::GetPageSize { page_num, reply } => {
                    if let Some(path) = &current_doc_path {
                        let doc_res = PdfDocument::open(&ctx, path);
                        if let Ok(doc) = doc_res {
                            let page_res = PdfPage::load(&doc, page_num);
                            match page_res {
                                Ok(page) => {
                                    match page.get_size() {
                                        Ok(s) => { let _ = reply.send(Ok(s)); }
                                        Err(e) => { let _ = reply.send(Err(e.to_string())); }
                                    }
                                }
                                Err(e) => { let _ = reply.send(Err(e.to_string())); }
                            }
                        } else {
                            let _ = reply.send(Err("Failed to open document".to_string()));
                        }
                    } else {
                        let _ = reply.send(Err("No document loaded".to_string()));
                    }
                }
                PdfWorkerCommand::CompressDocument { reply } => {
                    if let Some(path) = &current_doc_path {
                        // For simplicity, compress to temp then overwrite
                        let tmp_path = path.with_extension("tmp_compressed.pdf");
                        match pdf_core::export::compress_pdf(&ctx, path, &tmp_path) {
                            Ok(_) => {
                                // Overwrite original
                                if let Err(e) = std::fs::rename(&tmp_path, path) {
                                    let _ = reply.send(Err(format!("Failed to overwrite: {}", e)));
                                } else {
                                    let _ = reply.send(Ok(()));
                                }
                            }
                            Err(e) => { let _ = reply.send(Err(e.to_string())); }
                        }
                    } else {
                        let _ = reply.send(Err("No document loaded".to_string()));
                    }
                }
                PdfWorkerCommand::GetWidgets { page_num, reply } => {
                    if let Some(path) = &current_doc_path {
                        let doc_res = PdfDocument::open(&ctx, path);
                        if let Ok(doc) = doc_res {
                            let page_res = PdfPage::load(&doc, page_num);
                            match page_res {
                                Ok(page) => {
                                    match page.get_widgets() {
                                        Ok(w) => { let _ = reply.send(Ok(w)); }
                                        Err(e) => { let _ = reply.send(Err(e.to_string())); }
                                    }
                                }
                                Err(e) => { let _ = reply.send(Err(e.to_string())); }
                            }
                        } else {
                            let _ = reply.send(Err("Failed to open document".to_string()));
                        }
                    } else {
                        let _ = reply.send(Err("No document loaded".to_string()));
                    }
                }
                PdfWorkerCommand::AppendImage { path, reply } => {
                    if let Some(doc_path) = &current_doc_path {
                        match pdf_core::append_image_to_pdf(&ctx, doc_path, &path) {
                            Ok(_) => { let _ = reply.send(Ok(())); }
                            Err(e) => { let _ = reply.send(Err(e.to_string())); }
                        }
                    } else {
                        // If no document is open, create a new one from image
                        let new_pdf = path.with_extension("pdf");
                        match pdf_core::image_to_pdf(&ctx, &path, &new_pdf) {
                            Ok(_) => { let _ = reply.send(Ok(())); }
                            Err(e) => { let _ = reply.send(Err(e.to_string())); }
                        }
                    }
                }
                PdfWorkerCommand::SearchPage { page_num, needle, reply } => {
                     if let Some(path) = &current_doc_path {
                        let doc_res = PdfDocument::open(&ctx, path);
                        if let Ok(doc) = doc_res {
                            let page_res = PdfPage::load(&doc, page_num);
                            match page_res {
                                Ok(page) => {
                                    match page.search_text(&needle) {
                                        Ok(hits) => { let _ = reply.send(Ok(hits)); }
                                        Err(e) => { let _ = reply.send(Err(e.to_string())); }
                                    }
                                }
                                Err(e) => { let _ = reply.send(Err(e.to_string())); }
                            }
                        } else {
                            let _ = reply.send(Err("Failed to open document".to_string()));
                        }
                    } else {
                        let _ = reply.send(Err("No document loaded".to_string()));
                    }
                }
            }
        }
    });

    tx
}
