mod recorder;

use recorder::{
    discard_recording, pause_recording, read_recording, resume_recording, save_recording,
    start_recording, stop_recording, RecorderState,
};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    recorder::clear_temp_dir();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .manage(RecorderState::default())
        .invoke_handler(tauri::generate_handler![
            start_recording,
            pause_recording,
            resume_recording,
            stop_recording,
            read_recording,
            save_recording,
            discard_recording,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
