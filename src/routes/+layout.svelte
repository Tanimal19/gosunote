<script lang="ts">
  import { onMount } from "svelte";
  import TitleBar from "./TitleBar.svelte";

  onMount(() => {
    // Prevent default context menu to make it feel more app-like
    document.addEventListener("contextmenu", (e) => {
      e.preventDefault();
    });

    // Prevent text selection on non-editable elements
    document.addEventListener("selectstart", (e) => {
      const target = e.target as HTMLElement;
      if (
        !target.matches("textarea") &&
        !target.hasAttribute("contenteditable")
      ) {
        e.preventDefault();
      }
    });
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
