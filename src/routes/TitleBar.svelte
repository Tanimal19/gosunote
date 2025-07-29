<script lang="ts">
  import { onMount } from "svelte";
  import {
    toggleWindowStayOnTop,
    toggleWindowTransparency,
    createNewNoteWindow,
    closeCurrentWindow,
    setupKeyboardListeners,
    KEYBOARD_SHORTCUTS,
    type KeyboardShortcut,
  } from "../lib";
  import { TitleBarButton } from "../lib/components";
  import { PlusIcon, PinIcon, EyeIcon, CloseIcon } from "../lib/icons";

  // State management
  let stayOnTop = $state(false);
  let isTransparent = $state(false);

  // Event handlers
  async function handleToggleStayOnTop() {
    try {
      stayOnTop = await toggleWindowStayOnTop(stayOnTop);
    } catch (error) {
      // State is reverted in the utility function
    }
  }

  async function handleToggleTransparency() {
    try {
      isTransparent = toggleWindowTransparency(isTransparent);
    } catch (error) {
      // State is reverted in the utility function
    }
  }

  async function handleCreateNewNote() {
    try {
      await createNewNoteWindow();
    } catch (error) {
      console.error("Failed to create new note window:", error);
    }
  }

  async function handleCloseWindow() {
    try {
      await closeCurrentWindow();
    } catch (error) {
      // Error handling is done in the utility function
    }
  }

  // Keyboard shortcuts setup
  onMount(() => {
    const shortcuts: KeyboardShortcut[] = [
      {
        key: "P",
        ctrlKey: true,
        shiftKey: true,
        handler: handleToggleStayOnTop,
      },
      {
        key: "T",
        ctrlKey: true,
        shiftKey: true,
        handler: handleToggleTransparency,
      },
    ];

    const cleanup = setupKeyboardListeners(shortcuts);
    return cleanup;
  });
</script>

<div class="titlebar">
  <TitleBarButton
    id="titlebar-add"
    title="new note"
    onclick={handleCreateNewNote}
    icon={PlusIcon}
    iconSize={24}
  />

  <div id="titlebar-drag" data-tauri-drag-region></div>

  <TitleBarButton
    id="titlebar-pin"
    title="stay on top ({KEYBOARD_SHORTCUTS.TOGGLE_STAY_ON_TOP})"
    onclick={handleToggleStayOnTop}
    icon={PinIcon}
    active={stayOnTop}
  />

  <TitleBarButton
    id="titlebar-transparency"
    title="toggle transparency ({KEYBOARD_SHORTCUTS.TOGGLE_TRANSPARENCY})"
    onclick={handleToggleTransparency}
    icon={EyeIcon}
    active={isTransparent}
  />

  <TitleBarButton
    id="titlebar-close"
    title="close"
    onclick={handleCloseWindow}
    icon={CloseIcon}
    iconSize={24}
  />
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
</style>
