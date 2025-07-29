<script>
  import { getCurrentWindow } from "@tauri-apps/api/window";
</script>

<div class="titlebar">
  <button id="titlebar-add" title="new note">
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
    id="titlebar-minimize"
    title="minimize"
    on:click={() => getCurrentWindow().minimize()}
  >
    <!-- https://lucide.dev/icons/minus -->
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
      class="lucide lucide-minus-icon lucide-minus"><path d="M5 12h14" /></svg
    >
  </button>
  <button
    id="titlebar-close"
    title="close"
    on:click={() => getCurrentWindow().close()}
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
    background: hsl(48, 100%, 97%, 75%);
    user-select: none;
    display: flex;
    flex-direction: row;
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

  #titlebar-close:hover {
    background: hsl(5, 61%, 65%);
  }
</style>
