<script lang="ts">
  import Editor from "./Editor.svelte";
  import { getCurrentWindow } from "@tauri-apps/api/window";

  let stayOnTop = $state(false);
  async function toggleStayOnTop() {
    try {
      stayOnTop = !stayOnTop;
      await getCurrentWindow().setAlwaysOnTop(stayOnTop);
    } catch (error) {
      console.error("Failed to toggle always on top:", error);
      stayOnTop = !stayOnTop;
    }
  }

  let isTransparent = $state(false);
  async function toggleTransparency() {
    try {
      isTransparent = !isTransparent;

      const htmlElement = document.documentElement;
      if (isTransparent) {
        htmlElement.style.background = "hsl(48, 100%, 97%, 60%)";
      } else {
        htmlElement.style.background = "hsl(48, 100%, 97%, 100%)";
      }
    } catch (error) {
      console.error("Failed to toggle transparency:", error);
      isTransparent = !isTransparent;
    }
  }

  function onKeyDown(event: KeyboardEvent) {
    if (event.ctrlKey && event.shiftKey && event.key === "P") {
      event.preventDefault();
      toggleStayOnTop();
    } else if (event.ctrlKey && event.shiftKey && event.key === "T") {
      event.preventDefault();
      toggleTransparency();
    }
  }
</script>

<div class="editor-wrapper">
  <Editor />
  <div class="editor-control">
    <div class="space"></div>
    <button
      id="titlebar-pin"
      title="stay on top (Ctrl+Shift+P)"
      onclick={toggleStayOnTop}
      class:active={stayOnTop}
    >
      <!-- https://lucide.dev/icons/pin -->
      <svg
        xmlns="http://www.w3.org/2000/svg"
        width="20"
        height="20"
        viewBox="0 0 24 24"
        fill="none"
        stroke="currentColor"
        stroke-width="1.5"
        stroke-linecap="round"
        stroke-linejoin="round"
        class="lucide lucide-pin-icon lucide-pin"
        ><path d="M12 17v5" /><path
          d="M9 10.76a2 2 0 0 1-1.11 1.79l-1.78.9A2 2 0 0 0 5 15.24V16a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1v-.76a2 2 0 0 0-1.11-1.79l-1.78-.9A2 2 0 0 1 15 10.76V7a1 1 0 0 1 1-1 2 2 0 0 0 0-4H8a2 2 0 0 0 0 4 1 1 0 0 1 1 1z"
        /></svg
      >
    </button>
    <button
      id="titlebar-transparency"
      title="toggle transparency (Ctrl+Shift+T)"
      onclick={toggleTransparency}
      class:active={isTransparent}
    >
      <!-- https://lucide.dev/icons/eye -->
      <svg
        xmlns="http://www.w3.org/2000/svg"
        width="20"
        height="20"
        viewBox="0 0 24 24"
        fill="none"
        stroke="currentColor"
        stroke-width="1.5"
        stroke-linecap="round"
        stroke-linejoin="round"
        class="lucide lucide-eye-icon lucide-eye"
        ><path d="M2 12s3-7 10-7 10 7 10 7-3 7-10 7-10-7-10-7Z" /><circle
          cx="12"
          cy="12"
          r="3"
        /></svg
      >
    </button>
  </div>
</div>

<svelte:window on:keydown={onKeyDown} />

<style>
  .editor-wrapper {
    display: flex;
    flex-direction: column;
    height: 100%;
  }

  .editor-control {
    height: 30px;
    background: hsl(48, 100%, 97%);
    display: flex;
    flex-direction: row;
    align-items: center;
    justify-content: center;
  }

  .editor-control .space {
    flex: 1;
  }

  .editor-control button {
    appearance: none;
    padding: 0;
    margin: 0;
    border: none;
    display: inline-flex;
    justify-content: center;
    align-items: center;
    width: 30px;
    height: 30px;
    background-color: transparent;
    color: hsl(0, 0%, 20%);
    cursor: pointer;
    transition: background-color 0.2s ease;
  }

  .editor-control button:hover {
    background: hsl(49, 7%, 70%);
  }

  .editor-control button.active {
    background: rgb(218, 216, 206);
  }
</style>
