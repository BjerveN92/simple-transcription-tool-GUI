<script>
  import Header from "./Header.svelte";
  import SoundWave from "./SoundWave.svelte";
</script>

<!-- Läge 2: processing -->
<main class="view">
  <Header />

  <section class="status">
    <!-- <h1 data-text="Transkriberar…">
      <span>Transkriberar…</span>
    </h1> -->
    <SoundWave />

    <!-- Senare: <time class="timer">00:00</time> och <button>Avbryt</button> -->
  </section>
</main>

<style>
  .view {
    display: flex;
    flex-direction: column;
    max-width: 960px;
    min-height: 100vh;
    margin: 0 auto;
    padding: 1.5rem 2rem;
    box-sizing: border-box;
  }

  /* flex: 1 fyller resten av höjden, så att innehållet hamnar mitt på skärmen */
  .status {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 1rem;
  }
</style>
