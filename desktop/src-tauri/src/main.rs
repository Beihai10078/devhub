// Prevents additional console window on Windows in release
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use devhub_core::{base64_tool, timestamp_tool};

#[tauri::command]
fn b64_encode(text: &str) -> String {
    base64_tool::encode(text)
}

#[tauri::command]
fn b64_decode(text: &str) -> Result<String, String> {
    base64_tool::decode(text)
}

#[tauri::command]
fn ts_to_readable(timestamp: i64) -> String {
    timestamp_tool::ts_to_readable(timestamp)
}

#[tauri::command]
fn readable_to_ts(datetime: &str) -> Result<i64, String> {
    timestamp_tool::readable_to_ts(datetime)
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            b64_encode,
            b64_decode,
            ts_to_readable,
            readable_to_ts,
        ])
        .run(tauri::generate_context!())
        .expect("启动 DevHub 桌面版失败");
}
