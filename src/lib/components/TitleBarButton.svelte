<script lang="ts">
  import type { ComponentType } from "svelte";

  export let id: string;
  export let title: string;
  export let onclick: () => void | Promise<void>;
  export let icon: ComponentType;
  export let active: boolean = false;
  export let iconSize: number = 20;
</script>

<button {id} {title} {onclick} class:active>
  <svelte:component this={icon} size={iconSize} />
</button>

<style>
  button {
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

  button:hover {
    background: hsl(49, 7%, 70%);
  }

  button.active {
    background: rgb(218, 216, 206);
  }

  button:global(#titlebar-close):hover {
    background: hsl(5, 61%, 65%);
  }
</style>
