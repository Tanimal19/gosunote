<script lang="ts">
  import { Editor, rootCtx } from "@milkdown/kit/core";
  import {
    listItemBlockComponent,
    listItemBlockConfig,
  } from "@milkdown/kit/component/list-item-block";
  import { commonmark } from "@milkdown/kit/preset/commonmark";
  import { gfm } from "@milkdown/kit/preset/gfm";
  import { history } from "@milkdown/kit/plugin/history";
  import { listener, listenerCtx } from "@milkdown/kit/plugin/listener";

  function editor(dom: HTMLElement) {
    const MakeEditor = Editor.make()
      .config((ctx) => {
        ctx.set(rootCtx, dom);

        const listener = ctx.get(listenerCtx);
        listener.markdownUpdated((ctx, markdown, prevMarkdown) => {
          if (markdown !== prevMarkdown) {
            // handle auto-saving
          }
        });

        /* custom list block */
        ctx.set(listItemBlockConfig.key, {
          renderLabel: ({ label, listType, checked, readonly }) => {
            if (checked == null) {
              if (listType === "bullet") return "•";
              return label;
            }
            return checked
              ? '<span class="custom-checkbox">[x]</span>'
              : '<span class="custom-checkbox">[ ]</span>';
          },
        });
      })
      .use(commonmark)
      .use(gfm)
      .use(listItemBlockComponent)
      .use(history)
      .use(listener)
      .create();
  }
</script>

<div use:editor class="milkdown-container"></div>
<div class="footer-bar"></div>

<style>
  :global(html) {
    background: hsl(48, 100%, 97%);
    transition: background 0.3s ease;
  }

  :global(body) {
    font-family: "Segoe UI", Tahoma, Geneva, Verdana, sans-serif;
  }

  .footer-bar {
    height: 30px;
    background: hsl(48, 100%, 97%);
    display: flex;
    align-items: center;
    justify-content: center;
    user-select: none;
    transition: background 0.3s ease;
  }

  .milkdown-container {
    width: 100%;
    height: 100%;
    overflow: auto;
    margin: 16px 0;
    position: relative;
    color: hsl(0, 3%, 6%);
    font-size: 14px;
    line-height: 1.5em;
  }

  :global(.milkdown .editor) {
    position: absolute;
    min-height: 100%;
    top: 0;
    left: 0;
    right: 0;
    border: none;
    outline: none;
    padding: 0 16px;
  }

  /* Markdown styles */
  :global(.milkdown .editor p) {
    margin: 0;
    padding: 0;
  }

  :global(.milkdown .editor :is(h1, h2, h3, h4, h5, h6)) {
    margin: 0.6em 0;
    padding: 0;
    font-weight: bolder;
    font-size: 1.2em;
  }

  :global(.milkdown .editor :is(ol, ul)) {
    list-style: none;
    padding: 0;
    margin: 0;
    margin-left: 0em;
  }

  :global(.milkdown-list-item-block .list-item) {
    display: flex;
    flex-direction: row;
    align-items: start;
    gap: 4px;

    & > .label-wrapper {
      display: flex;
      align-items: center;
      justify-content: center;
      width: 1.5em;
      height: 1.5em;
    }
  }

  :global(.milkdown .editor code) {
    background: hsl(51, 21%, 88%);
    padding: 1px 3px;
    border-radius: 4px;
    font-family: "Consolas", Courier, monospace;
    color: hsl(5, 61%, 54%);
  }

  :global(.milkdown .editor pre) {
    background: hsl(51, 21%, 88%);
    padding: 8px;
    border-radius: 4px;
    font-family: "Consolas", Courier, monospace;
    overflow-x: auto;
    white-space: pre-wrap;

    & code {
      background: transparent;
      padding: 0;
      color: hsl(0, 3%, 6%);
    }
  }

  :global(.milkdown .editor blockquote) {
    border-left: 4px solid hsl(55, 10%, 79%);
    padding-left: 16px;
    color: hsl(0, 3%, 6%);
    margin: 0.5em 0;
    font-style: italic;
  }

  /* checkbox styling */
  :global(.custom-checkbox) {
    display: inline-block;
    overflow: visible;
    white-space: nowrap;
    font-family: "Consolas", Courier, monospace;
  }

  :global(.custom-checkbox:hover) {
    color: hsl(3, 62%, 42%);
  }

  /* scrollbar styling */
  ::-webkit-scrollbar {
    width: 6px;
  }

  ::-webkit-scrollbar-thumb {
    background: hsl(50, 3%, 42%);
  }
</style>
