use std::env;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;
use std::thread;

use clap::Parser;
use interprocess::local_socket::{LocalSocketListener, LocalSocketStream, NameTypeSupport};

use pdf_core::PdfContext;
use pdf_core::merge_pdfs_to_path;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
pub struct Cli {
    /// Send documents to merge
    #[arg(short, long)]
    pub merge: bool,

    /// Compress the output document
    #[arg(short, long)]
    pub compress: bool,

    /// Input PDF files
    pub files: Vec<PathBuf>,
}

fn get_socket_name() -> String {
    match NameTypeSupport::query() {
        NameTypeSupport::OnlyPaths | NameTypeSupport::Both => "/tmp/aerialist_daemon.sock".to_string(),
        NameTypeSupport::OnlyNamespaced => "@aerialist_daemon.sock".to_string(),
    }
}

fn main() {
    // Collect our own args
    let own_args: Vec<String> = env::args().collect();
    let socket_name = get_socket_name();

    // 1. Try to connect to existing daemon
    if let Ok(mut stream) = LocalSocketStream::connect(socket_name.clone()) {
        let args_str = own_args.join("\0");
        let _ = stream.write_all(args_str.as_bytes());
        return; // Exits instantly, fulfilling Windows' multi-select context menu behavior
    }

    // 2. We are the first instance, start the daemon
    let mut aggregated_args: Vec<Vec<String>> = vec![own_args];
    
    let listener = match LocalSocketListener::bind(socket_name.clone()) {
        Ok(l) => l,
        Err(e) if e.kind() == std::io::ErrorKind::AddrInUse => {
            // Race condition: another instance just bound it.
            if let Ok(mut stream) = LocalSocketStream::connect(socket_name) {
                let args_str = aggregated_args[0].join("\0");
                let _ = stream.write_all(args_str.as_bytes());
            }
            return;
        }
        Err(e) => {
            eprintln!("Error binding socket: {}", e);
            return;
        }
    };

    listener.set_nonblocking(true).expect("Failed to set nonblocking");

    // 3. Collection Loop (Directive A)
    // Wait ~300ms for incoming connections from other Explorer processes
    let mut idle_time = 0;
    while idle_time < 300 {
        match listener.accept() {
            Ok(mut stream) => {
                let mut buf = String::new();
                if stream.read_to_string(&mut buf).is_ok() {
                    let args: Vec<String> = buf.split('\0').map(|s| s.to_string()).collect();
                    aggregated_args.push(args);
                    idle_time = 0; // Reset idle timer when a new task arrives
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(10));
                idle_time += 10;
            }
            Err(_) => {
                // Ignore other errors
            }
        }
    }

    // 4. Process arguments
    process_arguments(aggregated_args);
}

fn process_arguments(all_args: Vec<Vec<String>>) {
    let mut files_to_merge = Vec::new();
    let mut files_to_compress = Vec::new();
    let mut standalone_files = Vec::new();

    for args in &all_args {
        // Try parsing to filter out invalid CLI commands
        if let Ok(cli) = Cli::try_parse_from(args) {
            if cli.merge {
                files_to_merge.extend(cli.files.clone());
            } else if cli.compress {
                files_to_compress.extend(cli.files.clone());
            } else {
                standalone_files.extend(cli.files.clone());
            }
        }
    }

    // Execute Merge if requested
    if !files_to_merge.is_empty() {
        println!("Merging {} files...", files_to_merge.len());
        let ctx = PdfContext::new().expect("Failed to initialize PDF Context");

        let parent = files_to_merge[0].parent().unwrap_or(Path::new(""));
        let out_path = parent.join("merged_output.pdf");

        let path_refs: Vec<&Path> = files_to_merge.iter().map(|p| p.as_path()).collect();
        match merge_pdfs_to_path(&ctx, &path_refs, &out_path) {
            Ok(_) => println!("Successfully merged to: {}", out_path.display()),
            Err(e) => eprintln!("Failed to merge PDFs: {}", e),
        }
    } else if !files_to_compress.is_empty() {
        // Execute Compress if requested
        println!("Compressing {} files...", files_to_compress.len());
        let ctx = PdfContext::new().expect("Failed to initialize PDF Context");

        for file in files_to_compress {
            let file_name = file.file_stem().unwrap_or_default().to_string_lossy();
            let parent = file.parent().unwrap_or(Path::new(""));
            let ext = file.extension().unwrap_or_default().to_string_lossy();
            
            let out_path = parent.join(format!("{}_compressed.{}", file_name, ext));
            match pdf_core::export::compress_pdf(&ctx, &file, &out_path) {
                Ok(_) => println!("Successfully compressed: {}", out_path.display()),
                Err(e) => eprintln!("Failed to compress {}: {}", file.display(), e),
            }
        }
    } else {
        // Launch GUI for the first file if present
        if let Some(file) = standalone_files.first() {
            println!("Opening {} in aerialist viewer...", file.display());
            let current_exe = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("pdf_cli"));
            let gui_path = current_exe.with_file_name("pdf_gui.exe");
            
            if let Err(e) = std::process::Command::new(gui_path).arg(file).spawn() {
                eprintln!("Failed to launch GUI: {}", e);
            }
        }
    }
}
