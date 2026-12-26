//! Ljudtråden: öppnar mikrofon- och loopback-strömmar, skriver WAV och
//! rapporterar nivåer. Mixning till Opus sker i ett senare steg.

use std::fs::File;
use std::io::BufWriter;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use tauri::{AppHandle, Emitter};

use super::{ControlCmd, StopInfo};

type Writer = Arc<Mutex<Option<hound::WavWriter<BufWriter<File>>>>>;

struct Setup {
    mic_stream: cpal::Stream,
    loop_stream: cpal::Stream,
    silent_stream: cpal::Stream,
    mic_writer: Writer,
    loop_writer: Writer,
    mic_frames: Arc<AtomicU64>,
    mic_rate: u32,
    mic_level: Arc<AtomicU32>,
    loop_level: Arc<AtomicU32>,
    paused: Arc<AtomicBool>,
}

/// Körs i en egen tråd. Skickar `Ok(())` på `ack` när strömmarna är igång, annars `Err`.
pub(crate) fn run(
    app: AppHandle,
    mic_path: PathBuf,
    loop_path: PathBuf,
    cmd_rx: Receiver<ControlCmd>,
    ack: Sender<Result<(), String>>,
) {
    let setup = match setup_streams(&mic_path, &loop_path) {
        Ok(v) => v,
        Err(e) => {
            let _ = ack.send(Err(e));
            return;
        }
    };
    let Setup {
        mic_stream,
        loop_stream,
        silent_stream,
        mic_writer,
        loop_writer,
        mic_frames,
        mic_rate,
        mic_level,
        loop_level,
        paused,
    } = setup;

    let started = mic_stream
        .play()
        .and_then(|_| loop_stream.play())
        .and_then(|_| silent_stream.play());
    if let Err(e) = started {
        let _ = ack.send(Err(format!("kunde inte starta ljudströmmarna: {e}")));
        return;
    }

    if ack.send(Ok(())).is_err() {
        return; // mottagaren är borta, inget att göra
    }

    loop {
        // Vänta på nästa kommando, men rapportera nivån ~30 ggr/sek oavsett.
        match cmd_rx.recv_timeout(Duration::from_millis(33)) {
            Ok(ControlCmd::Pause) => paused.store(true, Ordering::Relaxed),
            Ok(ControlCmd::Resume) => paused.store(false, Ordering::Relaxed),
            Ok(ControlCmd::Stop(reply)) => {
                drop(mic_stream);
                drop(loop_stream);
                drop(silent_stream);
                finalize_writer(&mic_writer);
                finalize_writer(&loop_writer);
                let duration_ms = mic_frames.load(Ordering::Relaxed) * 1000 / mic_rate.max(1) as u64;
                let _ = reply.send(Ok(StopInfo {
                    mic_path,
                    loop_path,
                    duration_ms,
                }));
                return;
            }
            Ok(ControlCmd::Discard) => {
                drop(mic_stream);
                drop(loop_stream);
                drop(silent_stream);
                finalize_writer(&mic_writer);
                finalize_writer(&loop_writer);
                let _ = std::fs::remove_file(&mic_path);
                let _ = std::fs::remove_file(&loop_path);
                return;
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }

        let level = if paused.load(Ordering::Relaxed) {
            0.0
        } else {
            let mic = f32::from_bits(mic_level.load(Ordering::Relaxed));
            let loopb = f32::from_bits(loop_level.load(Ordering::Relaxed));
            mic.max(loopb)
        };
        let _ = app.emit("audio-level", level);
    }
}

fn setup_streams(mic_path: &PathBuf, loop_path: &PathBuf) -> Result<Setup, String> {
    let host = cpal::default_host();

    let mic_device = host
        .default_input_device()
        .ok_or_else(|| "ingen mikrofon hittades".to_string())?;
    let mic_config = mic_device
        .default_input_config()
        .map_err(|e| format!("kunde inte läsa mikrofonens format: {e}"))?;

    // Loopback: default UTgångsenhet öppnad som INgångsström. cpal lägger på
    // AUDCLNT_STREAMFLAGS_LOOPBACK automatiskt när enheten är en utgång.
    let loop_device = host
        .default_output_device()
        .ok_or_else(|| "ingen ljudutgång hittades".to_string())?;
    let loop_config = loop_device
        .default_output_config()
        .map_err(|e| format!("kunde inte läsa utgångens format: {e}"))?;

    let mic_spec = hound::WavSpec {
        channels: mic_config.channels(),
        sample_rate: mic_config.sample_rate(),
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let loop_spec = hound::WavSpec {
        channels: loop_config.channels(),
        sample_rate: loop_config.sample_rate(),
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };

    let mic_writer: Writer = Arc::new(Mutex::new(Some(
        hound::WavWriter::create(mic_path, mic_spec).map_err(|e| e.to_string())?,
    )));
    let loop_writer: Writer = Arc::new(Mutex::new(Some(
        hound::WavWriter::create(loop_path, loop_spec).map_err(|e| e.to_string())?,
    )));

    let paused = Arc::new(AtomicBool::new(false));
    let mic_level = Arc::new(AtomicU32::new(0));
    let loop_level = Arc::new(AtomicU32::new(0));
    let mic_frames = Arc::new(AtomicU64::new(0));

    let mic_cfg: cpal::StreamConfig = mic_config.config();
    let mic_rate = mic_cfg.sample_rate;
    let mic_stream = build_wav_input_stream(
        &mic_device,
        mic_cfg,
        mic_config.sample_format(),
        mic_writer.clone(),
        mic_level.clone(),
        Some(mic_frames.clone()),
        paused.clone(),
    )?;

    let loop_cfg: cpal::StreamConfig = loop_config.config();
    let loop_stream = build_wav_input_stream(
        &loop_device,
        loop_cfg,
        loop_config.sample_format(),
        loop_writer.clone(),
        loop_level.clone(),
        None,
        paused.clone(),
    )?;

    // Tyst utström: håller WASAPI-loopbacken igång under tysta perioder.
    // Buffern är förifylld med nollor, så callbacken behöver inte skriva något.
    let silent_stream = loop_device
        .build_output_stream_raw(
            loop_cfg,
            loop_config.sample_format(),
            |_data, _info| {},
            |e| eprintln!("ljudström-fel (tyst utström): {e}"),
            None,
        )
        .map_err(|e| e.to_string())?;

    Ok(Setup {
        mic_stream,
        loop_stream,
        silent_stream,
        mic_writer,
        loop_writer,
        mic_frames,
        mic_rate,
        mic_level,
        loop_level,
        paused,
    })
}

/// Väljer rätt generisk ström-byggare för enhetens sampleformat.
fn build_wav_input_stream(
    device: &cpal::Device,
    config: cpal::StreamConfig,
    format: cpal::SampleFormat,
    writer: Writer,
    level: Arc<AtomicU32>,
    frames: Option<Arc<AtomicU64>>,
    paused: Arc<AtomicBool>,
) -> Result<cpal::Stream, String> {
    match format {
        cpal::SampleFormat::F32 => {
            build_typed_input_stream::<f32>(device, config, writer, level, frames, paused)
        }
        cpal::SampleFormat::I16 => {
            build_typed_input_stream::<i16>(device, config, writer, level, frames, paused)
        }
        cpal::SampleFormat::U16 => {
            build_typed_input_stream::<u16>(device, config, writer, level, frames, paused)
        }
        other => Err(format!("ljudformatet {other:?} stöds inte")),
    }
}

fn build_typed_input_stream<T>(
    device: &cpal::Device,
    config: cpal::StreamConfig,
    writer: Writer,
    level: Arc<AtomicU32>,
    frames: Option<Arc<AtomicU64>>,
    paused: Arc<AtomicBool>,
) -> Result<cpal::Stream, String>
where
    T: cpal::SizedSample + Send + 'static,
    f32: cpal::FromSample<T>,
    i16: cpal::FromSample<T>,
{
    let channels = config.channels.max(1) as usize;
    device
        .build_input_stream(
            config,
            move |data: &[T], _: &cpal::InputCallbackInfo| {
                if paused.load(Ordering::Relaxed) {
                    return;
                }

                let mut sum_sq = 0.0f32;
                if let Ok(mut guard) = writer.lock() {
                    if let Some(w) = guard.as_mut() {
                        for &sample in data {
                            let f: f32 = sample.to_sample();
                            sum_sq += f * f;
                            let i: i16 = sample.to_sample();
                            let _ = w.write_sample(i);
                        }
                    }
                }
                // Roten ur RMS, och en gång till, ger tydligare utslag i stapeldiagrammet.
                let rms = (sum_sq / data.len().max(1) as f32).sqrt();
                level.store(rms.sqrt().min(1.0).to_bits(), Ordering::Relaxed);

                if let Some(f) = &frames {
                    f.fetch_add((data.len() / channels) as u64, Ordering::Relaxed);
                }
            },
            move |e| eprintln!("ljudström-fel: {e}"),
            None,
        )
        .map_err(|e| e.to_string())
}

fn finalize_writer(writer: &Writer) {
    if let Ok(mut guard) = writer.lock() {
        if let Some(w) = guard.take() {
            let _ = w.finalize();
        }
    }
}
