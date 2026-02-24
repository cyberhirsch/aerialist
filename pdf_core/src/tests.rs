#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};
    use crate::{PdfContext, PdfDocument, PdfPage, merge_pdfs_to_path};

    fn test_file(name: &str) -> PathBuf {
        let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
        let path = Path::new(&manifest_dir)
            .join("../vendor/mupdf/thirdparty/leptonica/prog")
            .join(name);
        
        // Ensure test file exists
        assert!(path.exists(), "Test file not found: {}", path.display());
        path
    }

    #[test]
    fn test_context_creation() {
        let ctx = PdfContext::new();
        assert!(ctx.is_ok(), "Failed to create context");
    }

    #[test]
    fn test_document_open() {
        let ctx = PdfContext::new().unwrap();
        let path = test_file("testfile1.pdf");
        
        let doc = PdfDocument::open(&ctx, &path);
        assert!(doc.is_ok(), "Failed to open document");
        let doc = doc.unwrap();
        
        let count = doc.page_count();
        assert!(count.is_ok(), "Failed to get page count");
        assert!(count.unwrap() > 0, "Document should have at least 1 page");
    }

    #[test]
    fn test_page_render() {
        let ctx = PdfContext::new().unwrap();
        let path = test_file("testfile1.pdf");
        let doc = PdfDocument::open(&ctx, &path).unwrap();
        
        // Load first page
        let page = PdfPage::load(&doc, 0).expect("Failed to load page");
        
        // Render to RGBA buffer
        // Let's use scale 1.0. Depending on page size, it will return WxH image
        let img = page.render_to_rgba(1.0, &[]);
        assert!(img.is_ok(), "Failed to render page");
        let img = img.unwrap();
        
        assert!(img.width > 0 && img.height > 0);
        assert_eq!(img.stride, img.width * img.components);
        assert_eq!(img.data.len(), (img.stride * img.height) as usize);
        assert!(img.components >= 3 && img.components <= 4, "Should be RGB or RGBA");
    }

    #[test]
    fn test_pdf_merge() {
        let ctx = PdfContext::new().unwrap();
        let path1 = test_file("testfile1.pdf");
        let path2 = test_file("testfile2.pdf");

        let doc1 = PdfDocument::open(&ctx, &path1).unwrap();
        let doc2 = PdfDocument::open(&ctx, &path2).unwrap();
        
        let expected_pages = doc1.page_count().unwrap() + doc2.page_count().unwrap();

        let out_path = std::env::temp_dir().join("merged_test.pdf");

        // Perform merge
        let result = merge_pdfs_to_path(&ctx, &[&path1, &path2], &out_path);
        assert!(result.is_ok(), "Failed to merge PDFs: {:?}", result.err());

        // Verify output document has combined pages
        let merged_doc = PdfDocument::open(&ctx, &out_path).unwrap();
        let merged_pages = merged_doc.page_count().unwrap();
        assert_eq!(merged_pages, expected_pages, "Merged page count does not match");
    }
    #[test]
    fn test_export_actions() {
        use crate::action::PdfAction;
        use crate::export::apply_actions_and_save;

        let ctx = PdfContext::new().unwrap();
        let path1 = test_file("testfile1.pdf");
        let out_path = std::env::temp_dir().join("exported_test.pdf");

        let actions = vec![
            PdfAction::Rotate { page_num: 0, degrees: 90.0 },
            PdfAction::Redact { page_num: 0, x: 100.0, y: 100.0, w: 50.0, h: 50.0 },
        ];

        let result = apply_actions_and_save(&ctx, &path1, &out_path, &actions);
        assert!(result.is_ok(), "Failed to export PDF with actions: {:?}", result.err());
        assert!(out_path.exists(), "Exported file was not created");
    }
}
