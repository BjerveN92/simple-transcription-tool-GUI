<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import type { Snippet } from "svelte";

  let { children }: { children: Snippet } = $props();

  const clipId = `split-card-clip-${Math.random().toString(36).slice(2)}`;
  const phase = Math.random() * Math.PI * 2;

  // Fyra kontrollpunkter spridda över bredden; ändarna ligger fast, de
  // mellersta vajar upp/ner runt baslinjen (samma Catmull-Rom-teknik som i
  // referensexemplet, men med x/y bytta eftersom skarven är horisontell).
  const base = [
    { x: 0, y: 50 },
    { x: 33, y: 50 },
    { x: 66, y: 50 },
    { x: 100, y: 50 },
  ];
  const pts = base.map((p) => ({ ...p }));

  let linePath = $state("");
  let clipPath = $state("");
  let frame: number;

  function smooth(p: { x: number; y: number }[]) {
    let d = `M${p[0].x} ${p[0].y}`;
    for (let i = 0; i < p.length - 1; i++) {
      const p0 = p[i - 1] ?? p[i];
      const p1 = p[i];
      const p2 = p[i + 1];
      const p3 = p[i + 2] ?? p2;
      d += ` C${p1.x + (p2.x - p0.x) / 6} ${p1.y + (p2.y - p0.y) / 6}, ${p2.x - (p3.x - p1.x) / 6} ${p2.y - (p3.y - p1.y) / 6}, ${p2.x} ${p2.y}`;
    }
    return d;
  }

  function tick(now: number) {
    const t = now / 1000 + phase;
    pts.forEach((p, i) => {
      if (i > 0 && i < pts.length - 1) {
        p.y = base[i].y + Math.sin(t * 1.2 + i * 1.7) * 16;
      }
    });
    const d = smooth(pts);
    linePath = d;
    clipPath = `${d} L100 0 L0 0 Z`;
    frame = requestAnimationFrame(tick);
  }

  onMount(() => {
    frame = requestAnimationFrame(tick);
  });

  onDestroy(() => {
    cancelAnimationFrame(frame);
  });
</script>

<div class="split-card">
  <div class="split-card__image" aria-hidden="true"></div>

  <svg
    class="split-card__seam"
    viewBox="0 0 100 100"
    preserveAspectRatio="none"
    aria-hidden="true"
  >
    <defs>
      <clipPath id={clipId} clipPathUnits="userSpaceOnUse">
        <path d={clipPath} />
      </clipPath>
    </defs>
    <rect
      width="100"
      height="100"
      class="split-card__fill"
      clip-path="url(#{clipId})"
    />
    <path
      d={linePath}
      class="split-card__line"
      vector-effect="non-scaling-stroke"
    />
  </svg>

  <div class="split-card__content">
    {@render children()}
  </div>
</div>

<style>
  .split-card {
    position: relative;
    display: flex;
    flex-direction: column;
    flex: 1 1 320px;
    min-height: 20px;
    border-radius: 8px;
    overflow: hidden;
    background: var(--beige, #f2e8d5);
  }

  .split-card__image {
    flex-shrink: 0;
    height: 110px;
    background: var(--placeholder-dark, #2e3440);
  }

  .split-card__seam {
    position: absolute;
    top: calc(110px - 14px);
    left: 0;
    width: 100%;
    height: 28px;
    display: block;
    overflow: visible;
  }

  .split-card__fill {
    fill: var(--placeholder-dark, #2e3440);
  }

  .split-card__line {
    fill: none;
    stroke: var(--english-red, #ab4b52);
    stroke-width: 18;
  }

  .split-card__content {
    position: relative;
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 0.75rem;
    padding: 1.75rem 2rem 1.5rem;
    box-sizing: border-box;
  }
</style>
