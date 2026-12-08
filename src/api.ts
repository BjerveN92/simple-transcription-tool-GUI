
const DEV_URL = import.meta.env.VITE_BASE_DEV_URL;

export type TranscriptAnalysis = {
  correctedText: string;
  summary: string[];
  actionItems: string[];
};

export async function transcribe(file: File): Promise<TranscriptAnalysis> {
  const form = new FormData();
  form.append("file", file);

  const res = await fetch(DEV_URL + "/api/pipeline", {
    method: "POST",
    body: form,
  });
  if (!res.ok) throw new Error(`HTTP ${res.status}`);
  return res.json();
}