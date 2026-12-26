import { invoke } from "@tauri-apps/api/core";
import { save } from "@tauri-apps/plugin-dialog";

export type Phase = "idle" | "recording" | "paused" | "ready";

export type AudioClip = {
  kind: "recording" | "upload";
  file: File;
  durationMs: number;
};

type RecordingInfo = {
  name: string;
  durationMs: number;
};

// Ligger i modulen (inte i InputView) eftersom komponenten avmonteras under
// processing, men ljudet måste finnas kvar om transkriberingen misslyckas.
export const session = $state<{
  phase: Phase;
  audio: AudioClip | null;
  busy: boolean;
  error: string | null;
}>({ phase: "idle", audio: null, busy: false, error: null });

async function withBusy(fn: () => Promise<void>) {
  if (session.busy) return;
  session.busy = true;
  try {
    await fn();
    session.error = null;
  } catch (err) {
    session.error = err instanceof Error ? err.message : String(err);
  } finally {
    session.busy = false;
  }
}

export function start() {
  return withBusy(async () => {
    await invoke("start_recording");
    session.audio = null;
    session.phase = "recording";
  });
}

export function togglePause() {
  return withBusy(async () => {
    if (session.phase === "recording") {
      await invoke("pause_recording");
      session.phase = "paused";
    } else if (session.phase === "paused") {
      await invoke("resume_recording");
      session.phase = "recording";
    }
  });
}

export function stop() {
  return withBusy(async () => {
    const info = await invoke<RecordingInfo>("stop_recording");
    const bytes = await invoke<ArrayBuffer>("read_recording");
    const file = new File([bytes], info.name, { type: "audio/ogg" });
    session.audio = { kind: "recording", file, durationMs: info.durationMs };
    session.phase = "ready";
  });
}

export function pickFile(file: File) {
  return withBusy(async () => {
    const durationMs = await readFileDurationMs(file);
    session.audio = { kind: "upload", file, durationMs };
    session.phase = "ready";
  });
}

export function discard() {
  return withBusy(async () => {
    await invoke("discard_recording");
    session.audio = null;
    session.phase = "idle";
  });
}

export function download() {
  return withBusy(async () => {
    if (!session.audio || session.audio.kind !== "recording") return;
    const dest = await save({ defaultPath: session.audio.file.name });
    if (!dest) return;
    await invoke("save_recording", { dest });
  });
}

// Körs en gång vid appstart, så att Rust och UI inte hamnar i otakt efter en omladdning.
export async function initSession() {
  try {
    await invoke("discard_recording");
  } catch {
    // Inget att städa vid första start.
  }
}

function readFileDurationMs(file: File): Promise<number> {
  return new Promise((resolve) => {
    const url = URL.createObjectURL(file);
    const el = document.createElement("audio");
    const done = (ms: number) => {
      URL.revokeObjectURL(url);
      resolve(ms);
    };
    el.addEventListener("loadedmetadata", () => {
      done(Number.isFinite(el.duration) ? el.duration * 1000 : NaN);
    });
    el.addEventListener("error", () => done(NaN));
    el.src = url;
  });
}

export function formatDuration(ms: number): string {
  if (!Number.isFinite(ms) || ms < 0) return "--:--";
  const totalSeconds = Math.floor(ms / 1000);
  const h = Math.floor(totalSeconds / 3600);
  const m = Math.floor((totalSeconds % 3600) / 60);
  const s = totalSeconds % 60;
  const pad = (n: number) => n.toString().padStart(2, "0");
  return `${pad(h)}:${pad(m)}:${pad(s)}`;
}
