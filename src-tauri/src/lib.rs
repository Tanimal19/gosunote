use std::fs::{create_dir_all, read_to_string, write};
use std::path::PathBuf;

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
async fn open_note_window(app: tauri::AppHandle, label: String) -> Result<String, String> {
    let open_label = if label.is_empty() {
        // create a new note if no label is provided
        format!("gosunote-{}", chrono::Utc::now().timestamp_millis())
    } else {
        label
    };

    let mut conf = app.config().app.windows.iter().find(|c| c.label == "main").unwrap().clone();
    conf.label = open_label.clone();
    conf.url = tauri::WebviewUrl::App(format!("/note/{}", open_label).into());

    let _note_window = tauri::WebviewWindowBuilder::from_config(&app, &conf)
        .unwrap()
        .build()
        .map_err(|e| format!("Failed to create window: {}", e))?;
    
    Ok(format!("Open note with label: {}", open_label))
}


#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![open_note_window])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
