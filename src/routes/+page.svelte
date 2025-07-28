<script lang="ts">
  import { Editor, rootCtx, defaultValueCtx } from "@milkdown/kit/core";
  import {
    listItemBlockComponent,
    listItemBlockConfig,
  } from "@milkdown/kit/component/list-item-block";
  import { commonmark } from "@milkdown/kit/preset/commonmark";
  import { gfm } from "@milkdown/kit/preset/gfm";

  function editor(dom: HTMLElement) {
    const MakeEditor = Editor.make()
      .config((ctx) => {
        ctx.set(rootCtx, dom);
        ctx.set(
          defaultValueCtx,
          `Welcome to **Gosunote**.

## Todo List
- [x] Completed task
- [ ] Incomplete task  
- [ ] Another task

## Regular List
- Regular bullet point
- Another bullet point

Try clicking the checkboxes above!`
        );
        ctx.set(listItemBlockConfig.key, {
          renderLabel: ({ label, listType, checked, readonly }) => {
            if (checked == null) {
              if (listType === "bullet") return "•";
              return label; // e.g. '1.', '2.', ...
            }
            // Return HTML for custom styled checkboxes
            return checked
              ? '<span class="custom-checkbox checked">✓</span>'
              : '<span class="custom-checkbox unchecked"></span>';
          },
        });
      })
      .use(commonmark)
      .use(gfm)
      .use(listItemBlockComponent)
      .create();
  }
</script>

<main class="milkdown-container">
  <div use:editor class="milkdown-editor"></div>
</main>

<style>
  :global(html) {
    background: hsl(0, 3%, 6%, 60%);
  }

  :global(body) {
    font-family: "Segoe UI", Tahoma, Geneva, Verdana, sans-serif;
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
    color: hsl(55, 10%, 79%);
    overflow-y: auto;
  }

  :global(.milkdown .editor) {
    border: none;
    outline: none;
    padding: 0;
  }

  :global(.milkdown .prose) {
    max-width: none;
  }

  :global(.ProseMirror ol, .ProseMirror ul) {
    list-style: none;
    padding: 0;
    margin: 0;
    margin-left: 0;
    padding-left: 0;
  }

  :global(.milkdown-list-item-block) {
    & > .list-item {
      gap: 6px;
      display: flex;
      align-items: flex-start;
      margin: 0;
      padding: 0.1em 0;
    }

    & > .list-item > .children {
      min-width: 0;
      flex: 1;
      margin: 0;
      padding: 0;
    }
  }

  /* Custom checkbox styling */
  :global(.custom-checkbox) {
    display: inline-block;
    width: 16px;
    height: 16px;
    border: 2px solid hsl(55, 10%, 50%);
    border-radius: 3px;
    background: transparent;
    position: relative;
    transition: all 0.2s ease;
  }

  :global(.custom-checkbox.checked) {
    background: hsl(55, 10%, 79%);
    border-color: hsl(55, 10%, 79%);
    color: hsl(0, 3%, 6%);
    font-weight: bold;
    font-size: 12px;
    display: flex;
    align-items: center;
    justify-content: center;
  }

  :global(.custom-checkbox.unchecked) {
    background: transparent;
    border-color: hsl(55, 10%, 50%);
  }

  :global(.custom-checkbox:hover) {
    border-color: hsl(55, 10%, 79%);
    background: hsl(55, 10%, 10%);
  }

  :global(.custom-checkbox.checked:hover) {
    background: hsl(55, 10%, 89%);
  }

  /* Ensure content aligns with marker */
  :global(.milkdown-list-item-block .content-dom) {
    margin: 0;
    padding: 0;
  }

  :global(.milkdown-list-item-block .content-dom p) {
    margin: 0;
    padding: 0;
    line-height: 1.2;
  }
</style>
