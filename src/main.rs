//! rust-sheets - A high-performance, cross-platform spreadsheet application


// Third-party dependencies
use eframe::{NativeOptions, run_native};

// Project dependencies
use rust_sheets::MainApp;

// Main app entrypoint
fn main() -> Result<(), eframe::Error> {

    // Configure native options for the application
    let options: NativeOptions = NativeOptions::default();

    // Run the application with the main app structure
    run_native(
        "Rust Sheets",
        options,
        Box::new(|_cc| Box::new(MainApp::default())),
    )
}
