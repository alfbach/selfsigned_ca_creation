mod openssl;

use openssl::{CaConfig, GenerateResult, OpenSslInfo};
use std::process::Command;

#[tauri::command]
fn check_openssl() -> Result<OpenSslInfo, String> {
    openssl::check_openssl()
}

#[tauri::command]
fn generate_ca(config: CaConfig) -> Result<GenerateResult, String> {
    openssl::generate(&config)
}

#[tauri::command]
fn open_in_finder(path: String) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg(path)
            .spawn()
            .map_err(|e| format!("Finder konnte nicht geöffnet werden: {e}"))?;
        return Ok(());
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = path;
        Err("Finder-Öffnen ist nur unter macOS verfügbar.".into())
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            check_openssl,
            generate_ca,
            open_in_finder
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
