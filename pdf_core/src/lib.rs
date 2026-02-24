#![allow(warnings)]
#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]

// Include the generated bindings
include!(concat!(env!("OUT_DIR"), "/bindings.rs"));

pub mod context;
pub mod document;
pub mod page;
pub mod merge;

pub mod action;
pub mod export;

#[cfg(test)]
mod tests;

pub use context::PdfContext;
pub use document::PdfDocument;
pub use page::PdfPage;
pub use merge::{merge_pdfs_to_path, image_to_pdf, append_image_to_pdf};
pub use action::{PdfAction, UndoStack};
