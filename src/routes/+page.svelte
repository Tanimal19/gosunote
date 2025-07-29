<script lang="ts">
  import { Editor, rootCtx, defaultValueCtx } from "@milkdown/kit/core";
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
        ctx.set(defaultValueCtx, "type something ...");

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
              ? '<span class="custom-checkbox checked">✓</span>'
              : '<span class="custom-checkbox unchecked"></span>';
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
    background: hsl(48, 100%, 97%, 75%);
  }

  :global(body) {
    font-family: "Segoe UI", Tahoma, Geneva, Verdana, sans-serif;
  }

  .footer-bar {
    height: 30px;
    background: hsl(48, 100%, 97%, 75%);
    display: flex;
    align-items: center;
    justify-content: center;
    user-select: none;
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

  /* checkbox styling */
  :global(.custom-checkbox) {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 16px;
    height: 16px;
    border: 2px solid;
    border-radius: 3px;
  }

  :global(.custom-checkbox.checked) {
    background: hsl(55, 10%, 79%);
    border-color: hsl(55, 10%, 79%);
    color: hsl(0, 3%, 6%);
    font-weight: bold;
    font-size: 12px;
  }

  :global(.custom-checkbox.unchecked) {
    background: transparent;
    border-color: hsl(55, 10%, 50%);
  }

  :global(.custom-checkbox:hover) {
    background: hsl(55, 10%, 10%);
    border-color: hsl(55, 10%, 79%);
  }

  :global(.custom-checkbox.checked:hover) {
    background: hsl(55, 10%, 89%);
  }

  /* Modern minimal scrollbar styling */
  ::-webkit-scrollbar {
    width: 6px;
  }

  ::-webkit-scrollbar-thumb {
    background: hsl(50, 3%, 42%);
  }
</style>
