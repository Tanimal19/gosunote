<script lang="ts">
  import { onMount } from "svelte";
  import { setupDocumentBehavior } from "../lib";
  import TitleBar from "./TitleBar.svelte";

  onMount(() => {
    const cleanup = setupDocumentBehavior();
    return cleanup;
  });
</script>

<main>
  <TitleBar />
  <slot />
</main>

<style>
  :global(*) {
    box-sizing: border-box;
  }

  :global(body) {
    margin: 0;
    padding: 0;
    overflow: hidden;
    user-select: none;
  }

  main {
    width: 100vw;
    height: 100vh;
    display: flex;
    flex-direction: column;
  }
</style>
