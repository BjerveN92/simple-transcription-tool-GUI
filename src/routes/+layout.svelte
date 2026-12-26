<script>
  import { onMount } from "svelte";
  import "../global-layout.css";
  import { initSession } from "../lib/session.svelte";

  let { children } = $props();

  onMount(() => {
    initSession();
  });
</script>

<svelte:head>
  <link
    rel="stylesheet"
    href="/fonts/BespokeStencil_Complete/Fonts/WEB/css/bespoke-stencil.css"
  />
</svelte:head>

{@render children()}

<style>
  :global(body) {
    margin: 0;
    font-family: "Trebuchet MS", "Lucida Sans Unicode", "Lucida Grande",
      "Lucida Sans", Arial, sans-serif, sans-serif;
  }
</style>
