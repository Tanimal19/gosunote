import { Editor, rootCtx } from "@milkdown/kit/core";
import {
  listItemBlockComponent,
  listItemBlockConfig,
} from "@milkdown/kit/component/list-item-block";
import { commonmark } from "@milkdown/kit/preset/commonmark";
import { gfm } from "@milkdown/kit/preset/gfm";
import { history } from "@milkdown/kit/plugin/history";
import { listener, listenerCtx } from "@milkdown/kit/plugin/listener";

/**
 * Configuration for the Milkdown editor
 */
export interface EditorConfig {
  onMarkdownUpdate?: (markdown: string, prevMarkdown: string) => void;
}

/**
 * Custom list item renderer for checkboxes and bullets
 */
function createListItemRenderer() {
  return {
    renderLabel: ({ label, listType, checked, readonly }: any) => {
      if (checked == null) {
        if (listType === "bullet") return "•";
        return label;
      }
      return checked
        ? '<span class="custom-checkbox">[x]</span>'
        : '<span class="custom-checkbox">[ ]</span>';
    },
  };
}

/**
 * Create and configure a Milkdown editor instance
 */
export function createEditor(dom: HTMLElement, config: EditorConfig = {}) {
  return Editor.make()
    .config((ctx) => {
      // Set the root DOM element
      ctx.set(rootCtx, dom);

      // Set up markdown update listener
      if (config.onMarkdownUpdate) {
        const listenerInstance = ctx.get(listenerCtx);
        listenerInstance.markdownUpdated((ctx, markdown, prevMarkdown) => {
          if (markdown !== prevMarkdown) {
            config.onMarkdownUpdate!(markdown, prevMarkdown);
          }
        });
      }

      // Configure custom list item rendering
      ctx.set(listItemBlockConfig.key, createListItemRenderer());
    })
    .use(commonmark)
    .use(gfm)
    .use(listItemBlockComponent)
    .use(history)
    .use(listener)
    .create();
}
