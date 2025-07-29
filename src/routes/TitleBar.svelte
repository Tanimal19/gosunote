<script lang="ts">
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { WebviewWindow } from "@tauri-apps/api/webviewWindow";
  import { onMount } from "svelte";

  let stayOnTop = $state(false);
  let isTransparent = $state(false);

  async function toggleStayOnTop() {
    try {
      stayOnTop = !stayOnTop;
      await getCurrentWindow().setAlwaysOnTop(stayOnTop);
    } catch (error) {
      console.error("Failed to toggle always on top:", error);
      stayOnTop = !stayOnTop;
    }
  }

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

  function handleKeydown(event: KeyboardEvent) {
    // Ctrl+Shift+P for toggle stay on top
    if (event.ctrlKey && event.shiftKey && event.key === "P") {
      event.preventDefault();
      toggleStayOnTop();
    }

    // Ctrl+Shift+T for toggle transparency
    if (event.ctrlKey && event.shiftKey && event.key === "T") {
      event.preventDefault();
      toggleTransparency();
    }
  }

  onMount(() => {
    // Add global keyboard listener
    document.addEventListener("keydown", handleKeydown);

    // Cleanup function
    return () => {
      document.removeEventListener("keydown", handleKeydown);
    };
  });

  async function createNewNote() {
    try {
      const windowId = `note-${Date.now()}`;

      // Create a new window with the same configuration as the main window
      const newWindow = new WebviewWindow(windowId, {
        url: "/", // Points to the main page
        title: "Gosunote",
        width: 320,
        height: 400,
        resizable: true,
        minimizable: true,
        maximizable: true,
        closable: true,
        alwaysOnTop: true,
        transparent: true,
        decorations: false,
      });

      // Optional: Handle window creation events
      newWindow.once("tauri://created", () => {
        console.log("New note window created");
      });

      newWindow.once("tauri://error", (e) => {
        console.error("Error creating new note window:", e);
      });
    } catch (error) {
      console.error("Failed to create new note window:", error);
    }
  }
</script>

<div class="titlebar">
  <button id="titlebar-add" title="new note" onclick={createNewNote}>
    <!-- https://lucide.dev/icons/plus -->
    <svg
      xmlns="http://www.w3.org/2000/svg"
      width="24"
      height="24"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      stroke-width="1.5"
      stroke-linecap="round"
      stroke-linejoin="round"
      class="lucide lucide-plus-icon lucide-plus"
      ><path d="M5 12h14" /><path d="M12 5v14" /></svg
    >
  </button>
  <div id="titlebar-drag" data-tauri-drag-region></div>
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
  <button
    id="titlebar-close"
    title="close"
    onclick={() => getCurrentWindow().close()}
  >
    <!-- https://lucide.dev/icons/x -->
    <svg
      xmlns="http://www.w3.org/2000/svg"
      width="24"
      height="24"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      stroke-width="1.5"
      stroke-linecap="round"
      stroke-linejoin="round"
      class="lucide lucide-x-icon lucide-x"
      ><path d="M18 6 6 18" /><path d="m6 6 12 12" /></svg
    >
  </button>
</div>

<style>
  .titlebar {
    height: 30px;
    background: hsl(48, 100%, 97%);
    user-select: none;
    display: flex;
    flex-direction: row;
    transition: background 0.3s ease;
  }

  #titlebar-drag {
    flex: 1;
  }

  .titlebar button {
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

  .titlebar button:hover {
    background: hsl(49, 7%, 70%);
  }

  .titlebar button.active {
    background: rgb(218, 216, 206);
  }

  #titlebar-close:hover {
    background: hsl(5, 61%, 65%);
  }
</style>
