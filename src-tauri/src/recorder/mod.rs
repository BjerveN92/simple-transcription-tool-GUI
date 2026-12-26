//! Inspelningskommandon: mikrofon + systemljud (loopback), mixning till Opus.
//! Byggs ut stegvis (se byggspecen). Steg 2: mikrofon, paus och stop
//! (ingen loopback eller mixning till Opus än).

mod capture;

use std::path::PathBuf;
use std::sync::mpsc::{self, Sender};
use std::sync::Mutex;
use std::thread::JoinHandle;

use tauri::{AppHandle, State};

#[derive(serde::Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct RecordingInfo {
    pub name: String,
    pub duration_ms: u64,
}

pub(crate) enum ControlCmd {
    Pause,
    Resume,
    Stop(Sender<Result<StopInfo, String>>),
    Discard,
}

pub(crate) struct StopInfo {
    // Används för mixning till Opus i ett senare steg.
    #[allow(dead_code)]
    pub mic_path: PathBuf,
    #[allow(dead_code)]
    pub loop_path: PathBuf,
    pub duration_ms: u64,
}

struct ActiveRecording {
    cmd_tx: Sender<ControlCmd>,
    join: JoinHandle<()>,
}

#[derive(Default)]
struct Inner {
    active: Option<ActiveRecording>,
}

#[derive(Default)]
pub struct RecorderState(Mutex<Inner>);

fn temp_dir() -> PathBuf {
    std::env::temp_dir().join("simple-transcription-tool")
}

/// Rensar temp-katalogen. Körs vid appstart.
pub fn clear_temp_dir() {
    let dir = temp_dir();
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::create_dir_all(&dir);
}

#[tauri::command]
pub fn start_recording(app: AppHandle, state: State<RecorderState>) -> Result<(), String> {
    let mut inner = state.0.lock().map_err(|_| "internt låsfel".to_string())?;
    if inner.active.is_some() {
        return Err("En inspelning pågår redan".into());
    }

    std::fs::create_dir_all(temp_dir()).map_err(|e| e.to_string())?;
    let mic_path = temp_dir().join("mic.wav");
    let loop_path = temp_dir().join("loop.wav");

    let (cmd_tx, cmd_rx) = mpsc::channel();
    let (ack_tx, ack_rx) = mpsc::channel();

    let join = std::thread::spawn(move || {
        capture::run(app, mic_path, loop_path, cmd_rx, ack_tx);
    });

    match ack_rx.recv() {
        Ok(Ok(())) => {
            inner.active = Some(ActiveRecording { cmd_tx, join });
            Ok(())
        }
        Ok(Err(e)) => {
            let _ = join.join();
            Err(e)
        }
        Err(_) => {
            let _ = join.join();
            Err("ljudtråden startade inte".into())
        }
    }
}

#[tauri::command]
pub fn pause_recording(state: State<RecorderState>) -> Result<(), String> {
    let inner = state.0.lock().map_err(|_| "internt låsfel".to_string())?;
    let active = inner
        .active
        .as_ref()
        .ok_or_else(|| "ingen inspelning pågår".to_string())?;
    active
        .cmd_tx
        .send(ControlCmd::Pause)
        .map_err(|_| "ljudtråden svarar inte".to_string())
}

#[tauri::command]
pub fn resume_recording(state: State<RecorderState>) -> Result<(), String> {
    let inner = state.0.lock().map_err(|_| "internt låsfel".to_string())?;
    let active = inner
        .active
        .as_ref()
        .ok_or_else(|| "ingen inspelning pågår".to_string())?;
    active
        .cmd_tx
        .send(ControlCmd::Resume)
        .map_err(|_| "ljudtråden svarar inte".to_string())
}

#[tauri::command]
pub async fn stop_recording(state: State<'_, RecorderState>) -> Result<RecordingInfo, String> {
    let active = {
        let mut inner = state.0.lock().map_err(|_| "internt låsfel".to_string())?;
        inner
            .active
            .take()
            .ok_or_else(|| "ingen inspelning pågår".to_string())?
    };

    let (reply_tx, reply_rx) = mpsc::channel();
    active
        .cmd_tx
        .send(ControlCmd::Stop(reply_tx))
        .map_err(|_| "ljudtråden svarar inte".to_string())?;
    let stop_info = reply_rx
        .recv()
        .map_err(|_| "ljudtråden svarade inte".to_string())??;
    let _ = active.join.join();

    // Mixning till Opus läggs till i ett senare steg; mic.wav finns kvar i temp-katalogen.
    Ok(RecordingInfo {
        name: "mic.wav".to_string(),
        duration_ms: stop_info.duration_ms,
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
pub fn discard_recording(state: State<RecorderState>) -> Result<(), String> {
    let mut inner = state.0.lock().map_err(|_| "internt låsfel".to_string())?;
    if let Some(active) = inner.active.take() {
        let _ = active.cmd_tx.send(ControlCmd::Discard);
        let _ = active.join.join();
    }
    Ok(())
}
