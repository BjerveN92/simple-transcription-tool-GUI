<script lang="ts">
  import Header from "./Header.svelte";
  import SplitCard from "./SplitCard.svelte";

  let { onTranscribe }: { onTranscribe: (file: File) => void } = $props();
  let file = $state<File | null>(null);
</script>

<!-- Läge 1: idle / recording / paused / ready -->
<main class="view">
  <Header />

  <section class="sources">
    <SplitCard>
      <!-- Uppladdning: label + dold input = klick öppnar filväljaren utan JS -->
      <label class="dropzone-content">
        <input
          type="file"
          accept=".mp3,.wav,.m4a,.ogg,.opus,.flac,.webm"
          hidden
          onchange={(e) => (file = e.currentTarget.files?.[0] ?? null)}
        />
        <p>Drag-and-drop eller klicka för att ladda upp</p>
        <small>mp3, wav, m4a, ogg, opus, flac, webm</small>
      </label>
    </SplitCard>

    <!-- Inspelning (WASAPI mic + loopback) -->
    <SplitCard>
      <div class="recorder-content">
        <canvas class="visualizer"></canvas>
        <time class="timer">00:00:00</time>
        <div class="controls">
          <button type="button">Spela in</button>
          <button type="button" disabled>Pausa</button>
          <button type="button" disabled>Stop</button>
        </div>
      </div>
    </SplitCard>
  </section>

  <!-- Visas i ready: ett ljud åt gången (inspelning ELLER uppladdning) -->
  <section class="audio-file">
    <span class="audio-meta">&lt;namn på ljudfil&gt; : &lt;tidslängd&gt;</span>
    <div class="audio-actions">
      <button type="button">Ladda ner</button>
      <button type="button" aria-label="Ta bort ljud">✕</button>
    </div>
  </section>

  <button
    type="button"
    class="transcribe"
    disabled={!file}
    onclick={() => file && onTranscribe(file)}
  >
    Transkribera
  </button>
</main>

<style>
  .view {
    --beige: #f2e8d5;
    --english-red: #ab4b52;
    --placeholder-dark: #2e3440;

    display: flex;
    flex-direction: column;
    gap: 2rem;
    max-width: 960px;
    min-height: 100vh;
    margin: 0 auto;
    padding: 1.5rem 2rem;
    box-sizing: border-box;
    color: var(--english-red);
  }

  .header {
    display: flex;
    align-items: center;
  }

  /* Uppladdning och inspelning sida vid sida, bryts till kolumn på smal skärm */
  .sources {
    display: flex;
    flex-direction: row;
    flex-wrap: wrap;
    gap: 2rem;
  }

  .dropzone-content {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 0.5rem;
    width: 100%;
    cursor: pointer;
  }

  .dropzone-content p,
  .dropzone-content small {
    margin: 0;
    text-align: center;
    color: var(--english-red);
  }

  .recorder-content {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 0.75rem;
    width: 100%;
  }

  .visualizer {
    width: 100%;
    height: 80px;
    border-radius: 6px;
    background: rgba(171, 75, 82, 0.08);
  }

  .timer {
    color: var(--english-red);
    font-variant-numeric: tabular-nums;
  }

  .controls {
    display: flex;
    flex-direction: row;
    gap: 0.75rem;
  }

  button {
    font: inherit;
    color: var(--english-red);
    background: transparent;
    border: 1.5px solid var(--english-red);
    border-radius: 6px;
    padding: 0.5rem 1rem;
    cursor: pointer;
  }

  button:disabled {
    opacity: 0.4;
    cursor: not-allowed;
  }

  .audio-file {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 1rem;
    padding: 0.75rem 1rem;
    background: var(--beige);
    border-radius: 8px;
    color: var(--english-red);
  }

  .audio-actions {
    display: flex;
    gap: 0.5rem;
  }

  .transcribe {
    align-self: center;
    padding: 0.75rem 2.5rem;
    background: var(--english-red);
    color: var(--beige);
    border-color: var(--english-red);
  }

  .transcribe:disabled {
    background: var(--english-red);
    opacity: 0.4;
  }
</style>
