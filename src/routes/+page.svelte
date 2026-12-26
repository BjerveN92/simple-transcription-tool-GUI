<script lang="ts">
  import InputView from "../components/InputView.svelte";
  import ProcessingView from "../components/ProcessingView.svelte";
  import ResultView from "../components/ResultView.svelte";
  import { transcribe, type TranscriptAnalysis } from "./api";
  import { session } from "../lib/session.svelte";

  type View = "input" | "processing" | "result";
  let view = $state<View>("input");
  let result = $state<TranscriptAnalysis | null>(null);

  async function startTranscribe(file: File) {
    view = "processing";
    try {
      result = await transcribe(file);
      view = "result";
    } catch (err) {
      // Ljudet ligger kvar i session.audio - användaren kan försöka igen.
      session.error = err instanceof Error ? err.message : String(err);
      view = "input";
    }
  }

  function newTranscription() {
    result = null;
    view = "input";
  }
</script>

{#if view === "input"}
  <InputView onTranscribe={startTranscribe} />
{:else if view === "processing"}
  <ProcessingView />
{:else if result}
  <ResultView {result} onNewTranscription={newTranscription} />
{/if}

<style>
</style>
