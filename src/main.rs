
// this should hide the console window on startup in windows
#![cfg_attr(all(not(debug_assertions), target_os = "windows"), windows_subsystem = "windows")]
fn main() -> Result<(), slint::PlatformError> {
    schraubim::run()
}

