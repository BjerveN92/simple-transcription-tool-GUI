//! Mixar mic.wav och loop.wav till en enda Opus-fil med ffmpeg.

use std::path::Path;
use std::process::Command;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn ffmpeg_path() -> String {
    std::env::var("FFMPEG_PATH").unwrap_or_else(|_| "ffmpeg".to_string())
}

/// Mixar de två WAV-filerna till `out_path` som Opus. Vid lyckad mixning
/// raderas WAV-filerna; vid fel behålls de och slutet av ffmpegs stderr
/// returneras.
pub(crate) fn mix(mic_path: &Path, loop_path: &Path, out_path: &Path) -> Result<(), String> {
    let mut cmd = Command::new(ffmpeg_path());
    cmd.arg("-hide_banner")
        .arg("-nostdin")
        .arg("-y")
        .arg("-i")
        .arg(mic_path)
        .arg("-i")
        .arg(loop_path)
        .arg("-filter_complex")
        .arg("amix=inputs=2:duration=longest:normalize=0,alimiter=limit=0.95:level=false")
        .arg("-ac")
        .arg("1")
        .arg("-ar")
        .arg("16000")
        .arg("-c:a")
        .arg("libopus")
        .arg("-b:a")
        .arg("24k")
        .arg(out_path);

    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);

    let output = cmd
        .output()
        .map_err(|e| format!("kunde inte starta ffmpeg: {e}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let tail = tail_chars(&stderr, 500);
        return Err(format!("ffmpeg misslyckades: {tail}"));
    }

    let _ = std::fs::remove_file(mic_path);
    let _ = std::fs::remove_file(loop_path);
    Ok(())
}

fn tail_chars(s: &str, n: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    let start = chars.len().saturating_sub(n);
    chars[start..].iter().collect()
}
