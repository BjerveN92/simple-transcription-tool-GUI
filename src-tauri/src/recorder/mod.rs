//! Inspelningskommandon: mikrofon + systemljud (loopback), mixning till Opus.

mod capture;
mod mix;

use std::path::PathBuf;
use std::sync::mpsc::{self, Sender};
use std::sync::Mutex;
use std::thread::JoinHandle;
use std::time::{SystemTime, UNIX_EPOCH};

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
    pub mic_path: PathBuf,
    pub loop_path: PathBuf,
    pub duration_ms: u64,
}

struct ActiveRecording {
    cmd_tx: Sender<ControlCmd>,
    join: JoinHandle<()>,
}

struct FinishedRecording {
    opus_path: PathBuf,
}

#[derive(Default)]
struct Inner {
    active: Option<ActiveRecording>,
    finished: Option<FinishedRecording>,
}

#[derive(Default)]
pub struct RecorderState(Mutex<Inner>);

fn temp_dir() -> PathBuf {
    std::env::temp_dir().join("simple-transcription-tool")
}

fn now_epoch_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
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
    inner.finished = None;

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

    let name = format!("inspelning-{}.opus", now_epoch_secs());
    let out_path = temp_dir().join(&name);

    let mix_result = {
        let mic_path = stop_info.mic_path.clone();
        let loop_path = stop_info.loop_path.clone();
        let out_path = out_path.clone();
        tauri::async_runtime::spawn_blocking(move || mix::mix(&mic_path, &loop_path, &out_path))
            .await
            .map_err(|e| e.to_string())?
    };
    mix_result?;

    let info = RecordingInfo {
        name,
        duration_ms: stop_info.duration_ms,
    };

    let mut inner = state.0.lock().map_err(|_| "internt låsfel".to_string())?;
    inner.finished = Some(FinishedRecording { opus_path: out_path });

    Ok(info)
}

#[tauri::command]
pub fn read_recording(state: State<RecorderState>) -> Result<tauri::ipc::Response, String> {
    let inner = state.0.lock().map_err(|_| "internt låsfel".to_string())?;
    let finished = inner
        .finished
        .as_ref()
        .ok_or_else(|| "ingen inspelning är klar".to_string())?;
    let bytes = std::fs::read(&finished.opus_path).map_err(|e| e.to_string())?;
    Ok(tauri::ipc::Response::new(bytes))
}

#[tauri::command]
pub fn save_recording(dest: String, state: State<RecorderState>) -> Result<(), String> {
    let inner = state.0.lock().map_err(|_| "internt låsfel".to_string())?;
    let finished = inner
        .finished
        .as_ref()
        .ok_or_else(|| "ingen inspelning är klar".to_string())?;
    std::fs::copy(&finished.opus_path, &dest).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn discard_recording(state: State<RecorderState>) -> Result<(), String> {
    let mut inner = state.0.lock().map_err(|_| "internt låsfel".to_string())?;
    if let Some(active) = inner.active.take() {
        let _ = active.cmd_tx.send(ControlCmd::Discard);
        let _ = active.join.join();
    }
    if let Some(finished) = inner.finished.take() {
        let _ = std::fs::remove_file(&finished.opus_path);
    }
    Ok(())
}
