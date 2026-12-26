<script lang="ts">
  import { onDestroy } from "svelte";
  import { listen } from "@tauri-apps/api/event";
  import { session } from "../lib/session.svelte";

  const BAR_COUNT = 32;
  const VIEW_WIDTH = 320;
  const VIEW_HEIGHT = 80;
  const BAR_WIDTH = 6;
  const GAP = (VIEW_WIDTH - BAR_COUNT * BAR_WIDTH) / (BAR_COUNT - 1);

  // Rullande historik över de senaste nivåerna från Rust-strömmarna (inte Web Audio API).
  let levels = $state<number[]>(Array(BAR_COUNT).fill(0));
  let unlisten: (() => void) | undefined;

  listen<number>("audio-level", (event) => {
    if (session.phase !== "recording") return;
    levels = [...levels.slice(1), event.payload];
  }).then((fn) => {
    unlisten = fn;
  });

  onDestroy(() => unlisten?.());

  // Platta staplar i idle, paused och ready.
  const displayLevels = $derived(session.phase === "recording" ? levels : Array(BAR_COUNT).fill(0));
</script>

<svg class="audiobars" viewBox="0 0 {VIEW_WIDTH} {VIEW_HEIGHT}" aria-hidden="true">
  {#each displayLevels as level, i}
    {@const barHeight = Math.max(2, Math.min(1, level) * (VIEW_HEIGHT - 10))}
    <rect
      x={i * (BAR_WIDTH + GAP)}
      y={(VIEW_HEIGHT - barHeight) / 2}
      width={BAR_WIDTH}
      height={barHeight}
      rx="2"
    />
  {/each}
</svg>

<style>
  .audiobars {
    display: block;
    width: 100%;
    height: 80px;
  }

  rect {
    fill: #ffcc00;
    transition: height 0.05s linear, y 0.05s linear;
  }
</style>
