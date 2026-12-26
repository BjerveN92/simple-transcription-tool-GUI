//! Inspelningskommandon: mikrofon + systemljud (loopback), mixning till Opus.
//! Logiken byggs ut stegvis (se byggspecen); detta är steg 1 med tomma kommandon.

use std::sync::Mutex;

use tauri::State;

#[derive(serde::Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct RecordingInfo {
    pub name: String,
    pub duration_ms: u64,
}

#[derive(Default)]
pub struct RecorderState(#[allow(dead_code)] Mutex<()>);

fn temp_dir() -> std::path::PathBuf {
    std::env::temp_dir().join("simple-transcription-tool")
}

/// Rensar temp-katalogen. Körs vid appstart.
pub fn clear_temp_dir() {
    let dir = temp_dir();
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::create_dir_all(&dir);
}

#[tauri::command]
pub fn start_recording(_state: State<RecorderState>) -> Result<(), String> {
    Ok(())
}

#[tauri::command]
pub fn pause_recording(_state: State<RecorderState>) -> Result<(), String> {
    Ok(())
}

#[tauri::command]
pub fn resume_recording(_state: State<RecorderState>) -> Result<(), String> {
    Ok(())
}

#[tauri::command]
pub async fn stop_recording(_state: State<'_, RecorderState>) -> Result<RecordingInfo, String> {
    Ok(RecordingInfo {
        name: "inspelning-stub.opus".to_string(),
        duration_ms: 0,
    })
}

#[tauri::command]
pub fn read_recording(_state: State<RecorderState>) -> Result<tauri::ipc::Response, String> {
    Ok(tauri::ipc::Response::new(Vec::<u8>::new()))
}

#[tauri::command]
pub fn save_recording(_dest: String, _state: State<RecorderState>) -> Result<(), String> {
    Ok(())
}

#[tauri::command]
pub fn discard_recording(_state: State<RecorderState>) -> Result<(), String> {
    Ok(())
}
