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
  :global(body) {
    margin: 0;
    font-family: "Segoe UI", Tahoma, Geneva, Verdana, sans-serif;
    background: linear-gradient(135deg, #f8f9fa 0%, #e9ecef 100%);
    color: #212529;
  }

  .milkdown-container {
    width: 100%;
    height: 100vh;
    display: flex;
    flex-direction: column;
  }

  .milkdown-editor {
    flex: 1;
    padding: 1rem;
    font-size: 1rem;
    overflow-y: auto;
  }

  /* Custom Milkdown theme overrides for grayscale */
  :global(.milkdown) {
    background: transparent !important;
    color: #212529 !important;
  }

  :global(.milkdown .editor) {
    background: transparent !important;
    border: none !important;
    outline: none !important;
    padding: 0 !important;
  }

  :global(.milkdown .prose) {
    max-width: none !important;
    color: #212529 !important;
  }

  /* Code blocks styling */
  :global(.milkdown pre) {
    background: #e9ecef !important;
    border: 1px solid #dee2e6 !important;
    border-radius: 6px !important;
    padding: 0.75rem !important;
    color: #212529 !important;
  }

  :global(.milkdown code) {
    background: #e9ecef !important;
    color: #212529 !important;
    padding: 0.2rem 0.4rem !important;
    border-radius: 3px !important;
    font-family: "Consolas", "Monaco", "Courier New", monospace !important;
  }

  :global(.milkdown pre code) {
    background: transparent !important;
    padding: 0 !important;
  }

  /* Headers */
  :global(.milkdown h1) {
    color: #495057 !important;
    font-size: 1.5em !important;
    margin: 0.5em 0 !important;
  }

  :global(.milkdown h2) {
    color: #495057 !important;
    font-size: 1.3em !important;
    margin: 0.5em 0 !important;
  }

  :global(.milkdown h3) {
    color: #495057 !important;
    font-size: 1.1em !important;
    margin: 0.5em 0 !important;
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
