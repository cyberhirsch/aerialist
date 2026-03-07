#![windows_subsystem = "windows"]
use iced::{
    Application, Command, Element, Length, Settings, Theme, Subscription, executor,
    widget::{container, image, scrollable, text, button, Row, Column, text_input},
};
use tokio::sync::{mpsc, oneshot};
use std::path::PathBuf;
use pdf_core::page::ImageBuffer;

mod worker;
use worker::{start_pdf_worker, PdfWorkerCommand};
use pdf_core::page::{TextMetadata, PdfWidget, SearchHit};

// Custom button style to make sure they are visible on dark themes
struct ToolbarButton;
impl iced::widget::button::StyleSheet for ToolbarButton {
    type Style = iced::Theme;
    fn active(&self, _style: &Self::Style) -> iced::widget::button::Appearance {
        iced::widget::button::Appearance {
            background: Some(iced::Background::Color(iced::Color::from_rgb(0.25, 0.25, 0.25))),
            text_color: iced::Color::WHITE,
            border_radius: 4.0.into(),
            border_width: 1.0,
            border_color: iced::Color::from_rgb(0.35, 0.35, 0.35),
            shadow_offset: iced::Vector::ZERO,
        }
    }
    fn hovered(&self, _style: &Self::Style) -> iced::widget::button::Appearance {
        iced::widget::button::Appearance {
            background: Some(iced::Background::Color(iced::Color::from_rgb(0.35, 0.35, 0.35))),
            text_color: iced::Color::WHITE,
            border_radius: 4.0.into(),
            border_width: 1.0,
            border_color: iced::Color::from_rgb(0.45, 0.45, 0.45),
            shadow_offset: iced::Vector::ZERO,
        }
    }
    fn pressed(&self, _style: &Self::Style) -> iced::widget::button::Appearance {
        iced::widget::button::Appearance {
            background: Some(iced::Background::Color(iced::Color::from_rgb(0.15, 0.15, 0.15))),
            text_color: iced::Color::WHITE,
            border_radius: 4.0.into(),
            border_width: 1.0,
            border_color: iced::Color::from_rgb(0.25, 0.25, 0.25),
            shadow_offset: iced::Vector::ZERO,
        }
    }
    fn disabled(&self, _style: &Self::Style) -> iced::widget::button::Appearance {
        iced::widget::button::Appearance {
            background: Some(iced::Background::Color(iced::Color::from_rgb(0.15, 0.15, 0.15))),
            text_color: iced::Color::from_rgb(0.5, 0.5, 0.5),
            border_radius: 4.0.into(),
            border_width: 1.0,
            border_color: iced::Color::from_rgb(0.2, 0.2, 0.2),
            shadow_offset: iced::Vector::ZERO,
        }
    }
}

fn get_initial_path() -> Option<PathBuf> {
    std::env::args().nth(1).map(PathBuf::from).or_else(|| {
        // Fallback to testing file if no arguments given
        let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap_or_else(|_| ".".to_string());
        let test_path = std::path::Path::new(&manifest_dir)
            .join("../vendor/mupdf/thirdparty/leptonica/prog/testfile1.pdf");
        if test_path.exists() {
            Some(test_path)
        } else {
            None
        }
    })
}

pub fn main() -> iced::Result {
    PdfApp::run(Settings {
        default_font: iced::Font::DEFAULT,
        ..Settings::default()
    })
}

use pdf_core::{UndoStack, PdfAction};

struct PdfApp {
    worker_tx: mpsc::Sender<PdfWorkerCommand>,
    current_path: Option<PathBuf>,
    ui_mode: UIMode,
    current_page: i32,
    total_pages: i32,
    zoom_scale: f32,
    rendered_image: Option<image::Handle>,
    thumbnails: std::collections::HashMap<i32, image::Handle>,
    error_msg: Option<String>,
    undo_stack: UndoStack,
    modifiers: iced::keyboard::Modifiers,
    space_pressed: bool,
    cursor_position: iced::Point,
    context_menu: Option<iced::Point>,
    canvas_scroll_id: iced::widget::scrollable::Id,
    middle_mouse_pressed: bool,
    left_mouse_pressed: bool,
    captured_metadata: Option<TextMetadata>,
    scroll_viewport: Option<iced::widget::scrollable::Viewport>,
    page_input: String,
    detected_widgets: Vec<PdfWidget>,
    search_query: String,
    search_hits: Vec<SearchHit>,
    active_form_field: Option<String>,
    active_form_value: String,
    selection_start: Option<iced::Point>,
    selection_end: Option<iced::Point>,
    is_selecting: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum UIMode {
    Pan,
    Select,
    Redact,
    Replace,
}

#[derive(Debug, Clone)]
enum Message {
    DocumentLoaded(Result<i32, String>),
    PageRendered(Result<ImageBuffer, String>),
    ThumbnailRendered(i32, Result<ImageBuffer, String>),
    GoToPage(i32),
    NextPage,
    PrevPage,
    ZoomIn,
    ZoomOut,
    AddAction(PdfAction),
    Undo,
    Redo,
    ExportDocument,
    DocumentExported(Result<(), String>),
    TriggerOpen,
    OpenFileSelected(Option<PathBuf>),
    TriggerSaveAs,
    SaveFileSelected(Option<PathBuf>),
    SetUIMode(UIMode),
    EventOccurred(iced::Event),
    CaptureFontAt(f32, f32),
    FontCaptured(Result<Option<TextMetadata>, String>),
    FirstPage,
    LastPage,
    FitWidth,
    FitPage,
    PageSizeReceived((f32, f32), bool), // bool: true for FitWidth, false for FitPage
    Scrolled(iced::widget::scrollable::Viewport),
    PageInputChanged(String),
    PageJump,
    Compress,
    WidgetsDetected(Result<Vec<PdfWidget>, String>),
    TriggerPrint,
    TriggerScan,
    ScanCompleted(PathBuf),
    OpenRecent(PathBuf),
    SearchInputChanged(String),
    TriggerSearch,
    SearchResultsReceived(Result<Vec<SearchHit>, String>),
    FormValueChanged(String),
    SelectFormField(String),
    ConfirmRedaction,
    ClearSelection,
}

impl Application for PdfApp {
    type Executor = executor::Default;
    type Message = Message;
    type Theme = Theme;
    type Flags = ();

    fn theme(&self) -> Theme {
        Theme::Dark
    }

    fn new(_flags: ()) -> (Self, Command<Message>) {
        let worker_tx = start_pdf_worker();
        
        let path_opt = get_initial_path();
        
        let mut app = PdfApp {
            worker_tx,
            current_path: path_opt.clone(),
            ui_mode: UIMode::Pan,
            current_page: 0,
            total_pages: 0,
            zoom_scale: 1.0,
            rendered_image: None,
            thumbnails: std::collections::HashMap::new(),
            error_msg: None,
            undo_stack: UndoStack::new(),
            modifiers: iced::keyboard::Modifiers::empty(),
            space_pressed: false,
            cursor_position: iced::Point::ORIGIN,
            context_menu: None,
            canvas_scroll_id: iced::widget::scrollable::Id::unique(),
            middle_mouse_pressed: false,
            left_mouse_pressed: false,
            captured_metadata: None,
            scroll_viewport: None,
            page_input: "1".to_string(),
            detected_widgets: Vec::new(),
            search_query: String::new(),
            search_hits: Vec::new(),
            active_form_field: None,
            active_form_value: String::new(),
            selection_start: None,
            selection_end: None,
            is_selecting: false,
        };

        let cmd = match path_opt {
            Some(path) => {
                let tx = app.worker_tx.clone();
                Command::perform(async move {
                    let (reply_tx, reply_rx) = oneshot::channel();
                    let _ = tx.send(PdfWorkerCommand::LoadDocument { path, reply: reply_tx }).await;
                    reply_rx.await.unwrap_or(Err("Channel closed".to_string()))
                }, Message::DocumentLoaded)
            },
            None => {
                app.error_msg = Some("No PDF file provided via arguments.\nExample: pdf_gui.exe file.pdf".to_string());
                Command::none()
            }
        };

        (app, cmd)
    }

    fn subscription(&self) -> Subscription<Message> {
        iced::subscription::events().map(Message::EventOccurred)
    }

    fn title(&self) -> String {
        format!("Aerialist PDF Viewer - Page {}/{} (Zoom: {:.0}%)", 
            self.current_page + 1, self.total_pages, self.zoom_scale * 100.0)
    }

    fn update(&mut self, message: Message) -> Command<Message> {
        match message {
            Message::DocumentLoaded(res) => {
                match res {
                    Ok(pages) => {
                        self.total_pages = pages;
                        self.current_page = 0;
                        self.page_input = "1".to_string();
                        let mut cmds = vec![self.render_current_page()];
                        for i in 0..pages {
                            cmds.push(self.render_thumbnail(i));
                        }
                        return Command::batch(cmds);
                    }
                    Err(e) => {
                        self.error_msg = Some(format!("Failed to load: {}", e));
                    }
                }
            }
            Message::PageRendered(res) => {
                match res {
                    Ok(buffer) => {
                        let handle = image::Handle::from_pixels(
                            buffer.width,
                            buffer.height,
                            buffer.data,
                        );
                        self.rendered_image = Some(handle);
                        
                        // Fetch widgets for this page
                        let tx = self.worker_tx.clone();
                        let page_num = self.current_page;
                        return Command::perform(async move {
                            let (reply_tx, reply_rx) = oneshot::channel();
                            let _ = tx.send(PdfWorkerCommand::GetWidgets { page_num, reply: reply_tx }).await;
                            reply_rx.await.unwrap_or(Err("Worker channel closed".to_string()))
                        }, Message::WidgetsDetected);
                    }
                    Err(e) => {
                        self.error_msg = Some(format!("Render error: {}", e));
                    }
                }
            }
            Message::WidgetsDetected(res) => {
                match res {
                    Ok(w) => { self.detected_widgets = w; }
                    Err(e) => { eprintln!("Widget detection failed: {}", e); }
                }
            }
            Message::ThumbnailRendered(p, res) => {
                if let Ok(buffer) = res {
                    let handle = image::Handle::from_pixels(
                        buffer.width,
                        buffer.height,
                        buffer.data,
                    );
                    self.thumbnails.insert(p, handle);
                }
            }
            Message::GoToPage(p) => {
                if p >= 0 && p < self.total_pages && p != self.current_page {
                    self.current_page = p;
                    self.page_input = (p + 1).to_string();
                    return self.render_current_page();
                }
            }
            Message::NextPage => {
                if self.current_page < self.total_pages - 1 {
                    self.current_page += 1;
                    self.page_input = (self.current_page + 1).to_string();
                    return self.render_current_page();
                }
            }
            Message::PrevPage => {
                if self.current_page > 0 {
                    self.current_page -= 1;
                    self.page_input = (self.current_page + 1).to_string();
                    return self.render_current_page();
                }
            }
            Message::ZoomIn => {
                self.zoom_scale *= 1.2;
                if self.zoom_scale > 10.0 { self.zoom_scale = 10.0; }
                return self.render_current_page();
            }
            Message::ZoomOut => {
                self.zoom_scale /= 1.2;
                if self.zoom_scale < 0.1 { self.zoom_scale = 0.1; }
                return self.render_current_page();
            }
            Message::FirstPage => {
                if self.current_page != 0 {
                    self.current_page = 0;
                    self.page_input = "1".to_string();
                    return self.render_current_page();
                }
            }
            Message::LastPage => {
                if self.current_page != self.total_pages - 1 {
                    self.current_page = self.total_pages - 1;
                    return self.render_current_page();
                }
            }
            Message::FitWidth => {
                let tx = self.worker_tx.clone();
                let page_num = self.current_page;
                return Command::perform(async move {
                    let (reply_tx, reply_rx) = oneshot::channel();
                    let _ = tx.send(PdfWorkerCommand::GetPageSize { page_num, reply: reply_tx }).await;
                    reply_rx.await.unwrap_or(Err("Worker channel closed".to_string()))
                }, |res| match res {
                    Ok(size) => Message::PageSizeReceived(size, true),
                    Err(_) => Message::EventOccurred(iced::Event::Mouse(iced::mouse::Event::ButtonReleased(iced::mouse::Button::Left))), // Dummy
                });
            }
            Message::FitPage => {
                let tx = self.worker_tx.clone();
                let page_num = self.current_page;
                return Command::perform(async move {
                    let (reply_tx, reply_rx) = oneshot::channel();
                    let _ = tx.send(PdfWorkerCommand::GetPageSize { page_num, reply: reply_tx }).await;
                    reply_rx.await.unwrap_or(Err("Worker channel closed".to_string()))
                }, |res| match res {
                    Ok(size) => Message::PageSizeReceived(size, false),
                    Err(_) => Message::EventOccurred(iced::Event::Mouse(iced::mouse::Event::ButtonReleased(iced::mouse::Button::Left))), // Dummy
                });
            }
            Message::PageSizeReceived((pw, ph), is_width) => {
                // Hardcoded sidebar/top menu offsets for now
                // Sidebar: 250px, Top: 60px
                if is_width {
                    // Fit to width of canvas area
                    // We don't have the canvas width easily, assume 1200 - 250 = 950
                    self.zoom_scale = 950.0 / pw;
                } else {
                    // Fit to height
                    // Assume 800 - 60 = 740
                    self.zoom_scale = 740.0 / ph;
                }
                return self.render_current_page();
            }
            Message::PageInputChanged(s) => {
                self.page_input = s;
            }
            Message::PageJump => {
                if let Ok(p) = self.page_input.parse::<i32>() {
                    let p = p - 1; // 1-indexed to 0-indexed
                    if p >= 0 && p < self.total_pages {
                        self.current_page = p;
                        return self.render_current_page();
                    }
                }
                self.page_input = (self.current_page + 1).to_string();
            }
            Message::Compress => {
                let tx = self.worker_tx.clone();
                return Command::perform(async move {
                    let (reply_tx, reply_rx) = oneshot::channel();
                    let _ = tx.send(PdfWorkerCommand::CompressDocument { reply: reply_tx }).await;
                    reply_rx.await.unwrap_or(Err("Worker channel closed".to_string()))
                }, |res| match res {
                    Ok(_) => Message::DocumentExported(Ok(())), // Re-use success message
                    Err(e) => Message::DocumentExported(Err(e)),
                });
            }
            Message::TriggerPrint => {
                let tx = self.worker_tx.clone();
                let actions = self.undo_stack.active_actions().to_vec();
                let temp_path = std::env::temp_dir().join("aerialist_print_temp.pdf");
                
                return Command::perform(async move {
                    let (reply_tx, reply_rx) = oneshot::channel();
                    let _ = tx.send(PdfWorkerCommand::ExportDocument { out_path: temp_path.clone(), actions, reply: reply_tx }).await;
                    match reply_rx.await.unwrap_or(Err("Worker channel closed".to_string())) {
                        Ok(_) => {
                            // Trigger system print verb
                            #[cfg(target_os = "windows")]
                            {
                                let status = std::process::Command::new("powershell")
                                    .arg("-Command")
                                    .arg(format!("Start-Process -FilePath '{}' -Verb Print", temp_path.display()))
                                    .status();
                                if let Ok(s) = status {
                                    if s.success() { Ok(()) } else { Err("Print command failed".to_string()) }
                                } else {
                                    Err("Failed to execute powershell".to_string())
                                }
                            }
                            #[cfg(not(target_os = "windows"))]
                            Err("Print only supported on Windows for now".to_string())
                        }
                        Err(e) => Err(e),
                    }
                }, |res| match res {
                    Ok(_) => Message::EventOccurred(iced::Event::Mouse(iced::mouse::Event::ButtonReleased(iced::mouse::Button::Left))), // Dummy success
                    Err(e) => Message::DocumentExported(Err(e)),
                });
            }
            Message::TriggerScan => {
                let tx = self.worker_tx.clone();
                
                return Command::perform(async move {
                    let temp_scan = std::env::temp_dir().join(format!("aerialist_scan_{}.jpg", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs()));
                    // PowerShell to trigger WIA
                    let status = std::process::Command::new("powershell")
                        .arg("-Command")
                        .arg(format!("
                            $ErrorActionPreference = 'Stop'
                            try {{
                                $deviceManager = New-Object -ComObject WIA.DeviceManager
                                if ($deviceManager.DeviceInfos.Count -eq 0) {{
                                    throw 'No scanners found'
                                }}
                                $device = $deviceManager.SelectDevice(1, $true)
                                if ($device) {{
                                    $item = $device.Items.Item(1)
                                    $image = $item.Transfer()
                                    $image.SaveFile('{}')
                                    exit 0
                                }}
                                exit 1
                            }} catch {{
                                Write-Error $_.Exception.Message
                                exit 2
                            }}
                        ", temp_scan.display()))
                        .status();
                        
                    if let Ok(s) = status {
                        if s.success() && temp_scan.exists() {
                            Ok(temp_scan)
                        } else if s.code() == Some(1) {
                            Err("Scan canceled".to_string())
                        } else {{
                            Err("Scan failed or no scanners found".to_string())
                        }}
                    } else {
                         Err("PowerShell failed to execute".to_string())
                    }
                }, |res| match res {
                    Ok(path) => Message::ScanCompleted(path),
                    Err(e) => Message::DocumentExported(Err(e)),
                });
            }
            Message::ScanCompleted(path) => {
                 let tx = self.worker_tx.clone();
                 let current_path = self.current_path.clone();
                 return Command::perform(async move {
                    let (reply_tx, reply_rx) = oneshot::channel();
                    let _ = tx.send(PdfWorkerCommand::AppendImage { path: path.clone(), reply: reply_tx }).await;
                    match reply_rx.await.unwrap_or(Err("Worker channel closed".to_string())) {
                        Ok(_) => {
                            let _ = std::fs::remove_file(path);
                            Ok(current_path)
                        }
                        Err(e) => Err(e),
                    }
                 }, |res| match res {
                     Ok(path_opt) => {
                         if let Some(p) = path_opt {
                             Message::OpenRecent(p)
                         } else {
                             Message::DocumentExported(Ok(()))
                         }
                     }
                     Err(e) => Message::DocumentExported(Err(e)),
                 });
            }
            Message::OpenRecent(path) => {
                self.current_path = Some(path.clone());
                let tx = self.worker_tx.clone();
                return Command::perform(
                    async move {
                        let (reply_tx, reply_rx) = oneshot::channel();
                        let _ = tx.send(PdfWorkerCommand::LoadDocument { path, reply: reply_tx }).await;
                        reply_rx.await.unwrap_or(Err("Worker channel closed".to_string()))
                    },
                    Message::DocumentLoaded,
                );
            }
            Message::AddAction(action) => {
                self.undo_stack.push(action);
                return self.render_current_page();
            }
            Message::Undo => {
                if self.undo_stack.undo().is_some() {
                    return self.render_current_page();
                }
            }
            Message::Redo => {
                if self.undo_stack.redo().is_some() {
                    return self.render_current_page();
                }
            }
            Message::ExportDocument => {
                if let Some(ref path) = self.current_path {
                    let tx = self.worker_tx.clone();
                    let actions = self.undo_stack.active_actions().to_vec();
                    let out_path = path.clone();

                    return Command::perform(async move {
                        let (reply_tx, reply_rx) = oneshot::channel();
                        let _ = tx.send(PdfWorkerCommand::ExportDocument { out_path, actions, reply: reply_tx }).await;
                        reply_rx.await.unwrap_or(Err("Worker channel closed".to_string()))
                    }, Message::DocumentExported);
                } else {
                    return Command::perform(async { () }, |_| Message::TriggerSaveAs);
                }
            }
            Message::DocumentExported(res) => {
                match res {
                    Ok(_) => { self.error_msg = Some("Export successful!".to_string()); }
                    Err(e) => { self.error_msg = Some(format!("Export failed: {}", e)); }
                }
            }
            Message::TriggerOpen => {
                return Command::perform(async {
                    rfd::AsyncFileDialog::new()
                        .add_filter("PDF Documents", &["pdf"])
                        .pick_file()
                        .await
                        .map(|f| f.path().to_path_buf())
                }, Message::OpenFileSelected);
            }
            Message::OpenFileSelected(path) => {
                if let Some(path) = path {
                    let tx = self.worker_tx.clone();
                    self.current_path = Some(path.clone());
                    self.error_msg = None;
                    self.zoom_scale = 1.0;
                    self.undo_stack = UndoStack::new();
                    return Command::perform(async move {
                        let (reply_tx, reply_rx) = oneshot::channel();
                        let _ = tx.send(PdfWorkerCommand::LoadDocument { path, reply: reply_tx }).await;
                        reply_rx.await.unwrap_or(Err("Channel closed".to_string()))
                    }, Message::DocumentLoaded);
                }
            }
            Message::TriggerSaveAs => {
                return Command::perform(async {
                    rfd::AsyncFileDialog::new()
                        .add_filter("PDF Documents", &["pdf"])
                        .set_file_name("output.pdf")
                        .save_file()
                        .await
                        .map(|f| f.path().to_path_buf())
                }, Message::SaveFileSelected);
            }
            Message::SaveFileSelected(path) => {
                if let Some(path) = path {
                    self.current_path = Some(path.clone());
                    let tx = self.worker_tx.clone();
                    let actions = self.undo_stack.active_actions().to_vec();
                    return Command::perform(async move {
                        let (reply_tx, reply_rx) = oneshot::channel();
                        let _ = tx.send(PdfWorkerCommand::ExportDocument { out_path: path, actions, reply: reply_tx }).await;
                        reply_rx.await.unwrap_or(Err("Worker channel closed".to_string()))
                    }, Message::DocumentExported);
                }
            }
            Message::SetUIMode(mode) => {
                self.ui_mode = mode;
            }
            Message::CaptureFontAt(x, y) => {
                let tx = self.worker_tx.clone();
                let page_num = self.current_page;
                return Command::perform(async move {
                    let (reply_tx, reply_rx) = oneshot::channel();
                    let _ = tx.send(PdfWorkerCommand::CaptureFont { page_num, x, y, reply: reply_tx }).await;
                    reply_rx.await.unwrap_or(Err("Worker channel closed".to_string()))
                }, Message::FontCaptured);
            }
            Message::FontCaptured(res) => {
                match res {
                    Ok(Some(meta)) => {
                        self.captured_metadata = Some(meta.clone());
                        if self.ui_mode == UIMode::Replace {
                            // Instant Click-to-Redact
                            self.undo_stack.push(PdfAction::Redact {
                                page_num: self.current_page,
                                x: meta.x,
                                y: meta.y,
                                w: meta.w,
                                h: meta.h,
                            });
                            // Prepare for typing
                            self.active_form_field = Some("REPLACE_ACTIVE".to_string());
                            self.active_form_value = String::new();
                            return self.render_current_page();
                        }
                    }
                    Ok(None) => {}
                    Err(e) => {
                        self.error_msg = Some(format!("Font capture failed: {}", e));
                    }
                }
            }
            Message::Scrolled(viewport) => {
                self.scroll_viewport = Some(viewport);
            }
            Message::EventOccurred(event) => {
                match event {
                    iced::Event::Keyboard(iced::keyboard::Event::ModifiersChanged(modifiers)) => {
                        self.modifiers = modifiers;
                    }
                    iced::Event::Keyboard(iced::keyboard::Event::KeyPressed { key_code, .. }) => {
                        match key_code {
                            iced::keyboard::KeyCode::Space => self.space_pressed = true,
                            iced::keyboard::KeyCode::Plus | iced::keyboard::KeyCode::Equals | iced::keyboard::KeyCode::NumpadAdd if self.modifiers.control() => {
                                return self.update(Message::ZoomIn);
                            }
                            iced::keyboard::KeyCode::Minus | iced::keyboard::KeyCode::NumpadSubtract if self.modifiers.control() => {
                                return self.update(Message::ZoomOut);
                            }
                            _ => {}
                        }
                    }
                    iced::Event::Keyboard(iced::keyboard::Event::KeyReleased { key_code: iced::keyboard::KeyCode::Space, .. }) => {
                        self.space_pressed = false;
                    }
                    iced::Event::Mouse(iced::mouse::Event::WheelScrolled { delta }) => {
                        if self.modifiers.control() {
                            match delta {
                                iced::mouse::ScrollDelta::Lines { y, .. } | iced::mouse::ScrollDelta::Pixels { y, .. } => {
                                    if y > 0.0 {
                                        self.zoom_scale *= 1.1;
                                    } else if y < 0.0 {
                                        self.zoom_scale /= 1.1;
                                    }
                                    self.zoom_scale = self.zoom_scale.clamp(0.1, 10.0);
                                    return self.render_current_page();
                                }
                            }
                        } else if self.modifiers.shift() {
                            match delta {
                                iced::mouse::ScrollDelta::Lines { y, .. } | iced::mouse::ScrollDelta::Pixels { y, .. } => {
                                    if let Some(viewport) = &self.scroll_viewport {
                                        let offset = viewport.absolute_offset();
                                        // Scroll X by the Y delta (inverted for natural feel)
                                        let new_offset_x = offset.x - y * 30.0; 
                                        return iced::widget::scrollable::scroll_to(
                                            self.canvas_scroll_id.clone(),
                                            iced::widget::scrollable::AbsoluteOffset { x: new_offset_x, y: offset.y }
                                        );
                                    }
                                }
                            }
                        }
                    }
                    iced::Event::Mouse(iced::mouse::Event::CursorMoved { position }) => {
                        let delta = position - self.cursor_position;
                        self.cursor_position = position;
                        
                        if self.is_selecting {
                            self.selection_end = Some(iced::Point::new(
                                (self.cursor_position.x - 250.0) / self.zoom_scale,
                                (self.cursor_position.y - 60.0) / self.zoom_scale
                            ));
                        }

                        // Handle Pro-Panning (Space + Left Drag, or Middle Drag)
                        if (self.space_pressed && self.left_mouse_pressed && !self.is_selecting) || self.middle_mouse_pressed {
                             if let Some(viewport) = &self.scroll_viewport {
                                 let offset = viewport.absolute_offset();
                                 let new_offset_x = offset.x - delta.x;
                                 let new_offset_y = offset.y - delta.y;
                                 
                                 return iced::widget::scrollable::scroll_to(
                                     self.canvas_scroll_id.clone(),
                                     iced::widget::scrollable::AbsoluteOffset { x: new_offset_x, y: new_offset_y }
                                 );
                             }
                        }
                    }
                    iced::Event::Mouse(iced::mouse::Event::ButtonPressed(button)) => {
                        match button {
                            iced::mouse::Button::Right => {
                                self.context_menu = Some(self.cursor_position);
                            }
                            iced::mouse::Button::Left => {
                                self.left_mouse_pressed = true;
                                self.context_menu = None;
                                
                                if self.ui_mode == UIMode::Redact {
                                    self.is_selecting = true;
                                    self.selection_start = Some(iced::Point::new(
                                        (self.cursor_position.x - 250.0) / self.zoom_scale,
                                        (self.cursor_position.y - 60.0) / self.zoom_scale
                                    ));
                                    self.selection_end = self.selection_start;
                                    return Command::none();
                                }
                                
                                if self.ui_mode == UIMode::Select || self.ui_mode == UIMode::Replace {
                                    // Click detection for form fields
                                    let x = (self.cursor_position.x - 250.0) / self.zoom_scale;
                                    let y = (self.cursor_position.y - 60.0) / self.zoom_scale;
                                    
                                    if self.ui_mode == UIMode::Select {
                                        for w in &self.detected_widgets {
                                            if x >= w.x && x <= (w.x + w.w) && y >= w.y && y <= (w.y + w.h) {
                                                self.active_form_field = Some(w.name.clone());
                                                self.active_form_value = String::new();
                                                return Command::none();
                                            }
                                        }
                                    }

                                    // Trigger Font Capture for both Select (Info) and Replace (Action)
                                    return Command::perform(async move { (x, y) }, |(x, y)| Message::CaptureFontAt(x, y));
                                }
                            }
                            iced::mouse::Button::Middle => {
                                self.middle_mouse_pressed = true;
                            }
                            _ => {}
                        }
                    }
                    iced::Event::Mouse(iced::mouse::Event::ButtonReleased(button)) => {
                        match button {
                            iced::mouse::Button::Left => {
                                self.left_mouse_pressed = false;
                                self.is_selecting = false;
                            }
                            iced::mouse::Button::Middle => self.middle_mouse_pressed = false,
                            _ => {}
                        }
                    }
                    _ => {}
                }
            }
            Message::SearchInputChanged(s) => {
                self.search_query = s;
                if self.search_query.is_empty() {
                    self.search_hits.clear();
                    return self.render_current_page();
                }
            }
            Message::TriggerSearch => {
                if !self.search_query.is_empty() {
                    let tx = self.worker_tx.clone();
                    let page_num = self.current_page;
                    let needle = self.search_query.clone();
                    return Command::perform(async move {
                        let (reply_tx, reply_rx) = oneshot::channel();
                        let _ = tx.send(PdfWorkerCommand::SearchPage { page_num, needle, reply: reply_tx }).await;
                        reply_rx.await.unwrap_or(Err("Worker channel closed".to_string()))
                    }, Message::SearchResultsReceived);
                }
            }
            Message::FormValueChanged(s) => {
                self.active_form_value = s;
                if let Some(ref field) = self.active_form_field {
                    if field == "REPLACE_ACTIVE" {
                        if let Some(ref meta) = self.captured_metadata {
                            self.undo_stack.push(PdfAction::AddText {
                                page_num: self.current_page,
                                text: self.active_form_value.clone(),
                                x: meta.x,
                                y: meta.y,
                                font: meta.font.clone(),
                                size: meta.size,
                                color_hex: "#000000".into(),
                            });
                            return self.render_current_page();
                        }
                    } else {
                        self.undo_stack.push(PdfAction::FillForm {
                            page_num: self.current_page,
                            field_name: field.clone(),
                            value: self.active_form_value.clone(),
                        });
                        return self.render_current_page();
                    }
                }
            }
            Message::SelectFormField(name) => {
                self.active_form_field = Some(name);
                self.active_form_value = String::new();
            }
            Message::SearchResultsReceived(res) => {
                match res {
                    Ok(hits) => {
                        self.search_hits = hits;
                        return self.render_current_page();
                    }
                    Err(e) => {
                        self.error_msg = Some(format!("Search failed: {}", e));
                    }
                }
            }
            Message::ConfirmRedaction => {
                if let (Some(s), Some(e)) = (self.selection_start, self.selection_end) {
                    let x0 = s.x.min(e.x);
                    let y0 = s.y.min(e.y);
                    let w = (s.x - e.x).abs();
                    let h = (s.y - e.y).abs();
                    
                    self.undo_stack.push(PdfAction::Redact { 
                        page_num: self.current_page, 
                        x: x0, 
                        y: y0, 
                        w, 
                        h 
                    });
                    self.selection_start = None;
                    self.selection_end = None;
                    return self.render_current_page();
                }
            }
            Message::ClearSelection => {
                self.selection_start = None;
                self.selection_end = None;
            }
        }
        Command::none()
    }

    fn view(&self) -> Element<'_, Message> {
        let content = if let Some(handle) = &self.rendered_image {
            Element::from(image(handle.clone()))
        } else if let Some(msg) = &self.error_msg {
            Element::from(
                container(text(msg.clone()).size(20))
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .center_x()
                    .center_y()
            )
        } else {
            Element::from(
                container(text("No document loaded. Click 'Open' to start.").size(20))
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .center_x()
                    .center_y()
            )
        };
        
        macro_rules! top_btn {
            ($label:expr) => {
                button(text($label)).style(iced::theme::Button::Custom(Box::new(ToolbarButton))).padding([4, 10])
            }
        }
        
        macro_rules! side_btn {
            ($label:expr) => {
                button(text($label)).style(iced::theme::Button::Custom(Box::new(ToolbarButton))).width(Length::Fill)
            }
        }

        // ZONE 1: THE TOP MENU
        let top_menu = container(
            Row::new()
                .spacing(20)
                .width(Length::Fill)
                // Group A: File Operations
                .push(Row::new().spacing(5).align_items(iced::Alignment::Center)
                    .push(top_btn!("Open").on_press(Message::TriggerOpen))
                    .push(top_btn!("Save").on_press(Message::ExportDocument))
                    .push(top_btn!("Save As").on_press(Message::TriggerSaveAs))
                    .push(top_btn!("Print").on_press(Message::TriggerPrint))
                    .push(top_btn!("Undo").on_press(Message::Undo))
                    .push(top_btn!("Redo").on_press(Message::Redo))
                    .push(top_btn!("Export").on_press(Message::ExportDocument))
                )
                // Group B: Viewport State
                .push(Row::new().spacing(5).align_items(iced::Alignment::Center)
                    .push(
                        if self.ui_mode == UIMode::Pan {
                            button("Pan").style(iced::theme::Button::Primary).padding([4, 10])
                        } else {
                            top_btn!("Pan").on_press(Message::SetUIMode(UIMode::Pan))
                        }
                    )
                    .push(
                        if self.ui_mode == UIMode::Select {
                            button("Select").style(iced::theme::Button::Primary).padding([4, 10])
                        } else {
                            top_btn!("Select").on_press(Message::SetUIMode(UIMode::Select))
                        }
                    )
                    .push(top_btn!("-").on_press(Message::ZoomOut))
                    .push(text(format!("{:.0}%", self.zoom_scale * 100.0)))
                    .push(top_btn!("+").on_press(Message::ZoomIn))
                    .push(top_btn!("Fit Width").on_press(Message::FitWidth))
                    .push(top_btn!("Fit Page").on_press(Message::FitPage))
                )
                .push(iced::widget::Space::with_width(Length::Fill))
                // Group C: Navigation & Search
                .push(Row::new().spacing(5).align_items(iced::Alignment::Center)
                    .push(top_btn!("First").on_press(Message::FirstPage))
                    .push(top_btn!("Prev").on_press(Message::PrevPage))
                    .push(
                        text_input("", &self.page_input)
                            .on_input(Message::PageInputChanged)
                            .on_submit(Message::PageJump)
                            .width(Length::Fixed(40.0))
                            .padding(2)
                    )
                    .push(text(format!(" / {}", self.total_pages)))
                    .push(top_btn!("Next").on_press(Message::NextPage))
                    .push(top_btn!("Last").on_press(Message::LastPage))
                    .push(
                        text_input("Search...", &self.search_query)
                            .on_input(Message::SearchInputChanged)
                            .on_submit(Message::TriggerSearch)
                            .width(Length::Fixed(120.0))
                            .padding(2)
                    )
                )
        ).padding(10).style(iced::theme::Container::Box);

        // ZONE 2: THE SIDE MENU
        let mut side_menu_col = Column::new().spacing(20);
        
        if let Some(pos) = self.context_menu {
            let px = (pos.x - 250.0) / self.zoom_scale;
            let py = (pos.y - 60.0) / self.zoom_scale;
            
            side_menu_col = side_menu_col.push(
                Column::new().spacing(5)
                    .push(text("CONTEXT ACTIONS").size(16).style(iced::theme::Text::Color(iced::Color::from_rgb(1.0, 0.5, 0.5))))
                    .push(text(format!("At: {:.0}, {:.0}", px, py)).size(12))
                    .push(side_btn!("Add Text Here").on_press(Message::AddAction(PdfAction::AddText { page_num: self.current_page, text: "New Text".into(), x: px, y: py, font: "Helvetica".into(), size: 12.0, color_hex: "#000000".into() })))
                    .push(side_btn!("Place Signature Here").on_press(Message::AddAction(PdfAction::AddImage { page_num: self.current_page, path: std::path::PathBuf::from("signature.png"), x: px, y: py, w: 100.0, h: 40.0 })))
                    .push(side_btn!("Paste"))
            );
        }
        
        side_menu_col = side_menu_col
            .push(text("TOOLS & PROPERTIES").size(16))
            // Edit Tools
            .push(Column::new().spacing(5)
                .push(side_btn!("Add Text").on_press(Message::AddAction(PdfAction::AddText { page_num: self.current_page, text: "Aerialist Pro".into(), x: 100.0, y: 100.0, font: "Helvetica".into(), size: 24.0, color_hex: "#FF0000".into() })))
                .push(if self.ui_mode == UIMode::Replace {
                    button(text("Replace Tool Active")).style(iced::theme::Button::Primary).width(Length::Fill).on_press(Message::SetUIMode(UIMode::Select))
                } else {
                    side_btn!("Replace Tool").on_press(Message::SetUIMode(UIMode::Replace))
                })
                .push(if self.ui_mode == UIMode::Redact {
                    button(text("Redact Tool Active")).style(iced::theme::Button::Primary).width(Length::Fill).on_press(Message::SetUIMode(UIMode::Select))
                } else {
                    side_btn!("Redact (Blackout)").on_press(Message::SetUIMode(UIMode::Redact))
                })
                .push(side_btn!("Add Image").on_press(Message::AddAction(PdfAction::AddImage { page_num: self.current_page, path: std::path::PathBuf::from("logo.png"), x: 10.0, y: 10.0, w: 100.0, h: 100.0 })))
            )
            // Smart Property Bar
            .push(Column::new().spacing(5)
                .push(text("Font Properties"))
                .push(side_btn!(self.captured_metadata.as_ref().map(|m| m.font.as_str()).unwrap_or("Capture Font...")))
                .push(side_btn!(format!("{:.1} pt", self.captured_metadata.as_ref().map(|m| m.size).unwrap_or(12.0))))
                .push(Row::new().spacing(5).push(side_btn!("B")).push(side_btn!("I")))
            )
            // Forms & Signatures
            .push({
                let mut form_col = Column::new().spacing(5);
                form_col = form_col.push(text("Forms & Signatures"));
                if let Some(ref field) = self.active_form_field {
                    form_col = form_col.push(text(format!("Filling: {}", field)).size(12));
                    form_col = form_col.push(text_input("Enter value...", &self.active_form_value).on_input(Message::FormValueChanged).padding(5));
                }
                form_col = form_col.push(side_btn!("Draw Signature"));
                form_col = form_col.push(side_btn!("Load Signature"));
                for w in &self.detected_widgets {
                    form_col = form_col.push(side_btn!(format!("Select {}", w.name)).on_press(Message::SelectFormField(w.name.clone())));
                }
                form_col
            })
            // Utility
            .push(Column::new().spacing(5)
                .push(text("Utility"))
                .push(side_btn!("Compress").on_press(Message::Compress))
                .push(side_btn!("Scan Document").on_press(Message::TriggerScan))
                .push(side_btn!("Append PDF"))
                .push(side_btn!("Rotate 90 (Test)").on_press(Message::AddAction(PdfAction::Rotate { page_num: self.current_page, degrees: 90.0 })))
            )
            // Page Management
            .push(text("PAGE MANAGEMENT").size(16))
            .push({
                let mut thumb_col = Column::new().spacing(10);
                for i in 0..self.total_pages {
                    let mut thumb_row = Row::new().align_items(iced::Alignment::Center).spacing(5);
                    thumb_row = thumb_row.push(text(format!("{}", i + 1)).width(Length::Fixed(20.0)));
                    
                    if let Some(handle) = self.thumbnails.get(&i) {
                        let img = image(handle.clone()).width(Length::Fixed(100.0));
                        let btn = button(img).style(if i == self.current_page {
                            iced::theme::Button::Primary
                        } else {
                            iced::theme::Button::Secondary
                        }).on_press(Message::GoToPage(i));
                        thumb_row = thumb_row.push(btn);
                    } else {
                        let btn = button(text("...")).width(Length::Fixed(100.0)).height(Length::Fixed(140.0)).on_press(Message::GoToPage(i));
                        thumb_row = thumb_row.push(btn);
                    }
                    
                    thumb_col = thumb_col.push(thumb_row);
                }
                thumb_col
            });

        if self.selection_start.is_some() && self.ui_mode == UIMode::Redact {
            side_menu_col = side_menu_col.push(
                container(
                    Column::new().spacing(10)
                        .push(text("Selection Ready").size(14))
                        .push(button(text("Confirm Redaction")).style(iced::theme::Button::Destructive).width(Length::Fill).on_press(Message::ConfirmRedaction))
                        .push(button(text("Cancel")).style(iced::theme::Button::Secondary).width(Length::Fill).on_press(Message::ClearSelection))
                ).padding(10).style(iced::theme::Container::Box)
            );
        }

        let side_menu = container(
            scrollable(side_menu_col)
        ).width(Length::Fixed(250.0)).padding(10).style(iced::theme::Container::Box);

        // ZONE 3: THE CANVAS
        let canvas = container(
            scrollable(content)
            .id(self.canvas_scroll_id.clone())
            .on_scroll(Message::Scrolled)
            .width(Length::Fill)
            .height(Length::Fill)
        ).width(Length::Fill).height(Length::Fill);

        let main_workspace = Row::new()
            .push(side_menu)
            .push(canvas);

        Column::new()
            .push(top_menu)
            .push(main_workspace)
            .into()
    }
}

impl PdfApp {
    fn render_current_page(&self) -> Command<Message> {
        let tx = self.worker_tx.clone();
        let page_num = self.current_page;
        let zoom = self.zoom_scale;
        
        let actions: Vec<_> = self.undo_stack.active_actions().iter()
            .filter(|a| match a {
                PdfAction::Rotate { page_num: p, .. } => *p == page_num,
                PdfAction::Redact { page_num: p, .. } => *p == page_num,
                PdfAction::FillForm { page_num: p, .. } => *p == page_num,
                PdfAction::AddText { page_num: p, .. } => *p == page_num,
                PdfAction::ReplaceText { page_num: p, .. } => *p == page_num,
                PdfAction::AddImage { page_num: p, .. } => *p == page_num,
            })
            .cloned()
            .collect();
        
        let highlights = self.search_hits.clone();

        Command::perform(async move {
            let (reply_tx, reply_rx) = oneshot::channel();
            let _ = tx.send(PdfWorkerCommand::RenderPage { page_num, zoom, actions, highlights, reply: reply_tx }).await;
            reply_rx.await.unwrap_or(Err("Worker channel closed".to_string()))
        }, Message::PageRendered)
    }

    fn render_thumbnail(&self, page_num: i32) -> Command<Message> {
        let tx = self.worker_tx.clone();
        
        let actions: Vec<_> = self.undo_stack.active_actions().iter()
            .filter(|a| match a {
                PdfAction::Rotate { page_num: p, .. } => *p == page_num,
                PdfAction::Redact { page_num: p, .. } => *p == page_num,
                PdfAction::FillForm { page_num: p, .. } => *p == page_num,
                PdfAction::AddText { page_num: p, .. } => *p == page_num,
                PdfAction::ReplaceText { page_num: p, .. } => *p == page_num,
                PdfAction::AddImage { page_num: p, .. } => *p == page_num,
            })
            .cloned()
            .collect();
            
        Command::perform(async move {
            let (reply_tx, reply_rx) = oneshot::channel();
            let _ = tx.send(PdfWorkerCommand::RenderPage { page_num, zoom: 0.15, actions, highlights: Vec::new(), reply: reply_tx }).await;
            let result = reply_rx.await.unwrap_or(Err("Worker channel closed".to_string()));
            (page_num, result)
        }, |(p, res)| Message::ThumbnailRendered(p, res))
    }
}
