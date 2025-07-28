<script lang="ts">
  import { Editor, rootCtx, defaultValueCtx } from "@milkdown/core";
  import { commonmark } from "@milkdown/preset-commonmark";
  import { gfm } from "@milkdown/preset-gfm";
  import { nord } from "@milkdown/theme-nord";

  const markdown = `Welcome to **Gosunote**.`;

  function editor(dom) {
    Editor.make()
      .config((ctx) => {
        ctx.set(rootCtx, dom);
        ctx.set(defaultValueCtx, markdown);
      })
      .config(nord)
      .use(commonmark)
      .use(gfm)
      .create();
  }
</script>

<main class="milkdown-container">
  <div use:editor class="milkdown-editor"></div>
</main>

<style>
  :global(html) {
    background: hsl(0, 3%, 6%, 60%) !important;
  }

  :global(body) {
    font-family: "Segoe UI", Tahoma, Geneva, Verdana, sans-serif;
  }

  .milkdown-container {
    width: 100%;
    height: 100vh;
    display: flex;
    flex-direction: column;
    background: transparent;
  }

  .milkdown-editor {
    flex: 1;
    padding: 1rem;
    font-size: 1rem;
    color: hsl(55, 10%, 79%);
    overflow-y: auto;
  }

  /* Custom Milkdown theme overrides for grayscale */
  :global(.milkdown .editor) {
    background: transparent !important;
    border: none !important;
    outline: none !important;
    padding: 0 !important;
  }

  /* Paragraphs */
  :global(.milkdown p) {
    margin: 0.4em 0;
    line-height: 1.2;
  }

  /* Strong and emphasis */
  :global(.milkdown strong) {
    font-weight: 600 !important;
  }

  :global(.milkdown em) {
    font-style: italic !important;
  }

  /* Lists */
  :global(.milkdown ul, .milkdown ol) {
    margin: 0.5em 0 !important;
    padding-left: 1.5em !important;
  }

  :global(.milkdown li) {
    margin: 0.25em 0 !important;
  }

  /* Task list styling */
  :global(.milkdown .task-list-item) {
    list-style: none !important;
    margin: 0.25em 0 !important;
    position: relative !important;
  }

  :global(.milkdown .task-list-item-checkbox) {
    margin-right: 0.5em !important;
    transform: scale(1.1) !important;
    accent-color: #495057 !important;
    cursor: pointer !important;
  }

  :global(.milkdown .task-list-item.checked) {
    color: #6c757d !important;
    text-decoration: line-through !important;
  }

  /* Blockquotes */
  :global(.milkdown blockquote) {
    border-left: 4px solid #dee2e6 !important;
    margin: 0.5em 0 !important;
    padding-left: 1rem !important;
    color: #6c757d !important;
  }

  /* Remove theme-specific colors */
  :global(.milkdown [data-theme]) {
    background: transparent !important;
  }

  /* Selection and cursor */
  :global(.milkdown .ProseMirror-selectednode) {
    background: rgba(0, 0, 0, 0.1) !important;
  }
</style>
