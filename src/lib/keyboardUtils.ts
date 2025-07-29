/**
 * Keyboard shortcut handler configuration
 */
export interface KeyboardShortcut {
  key: string;
  ctrlKey?: boolean;
  shiftKey?: boolean;
  altKey?: boolean;
  handler: () => void | Promise<void>;
}

/**
 * Check if a keyboard event matches the given shortcut configuration
 */
function matchesShortcut(
  event: KeyboardEvent,
  shortcut: KeyboardShortcut
): boolean {
  return (
    event.key === shortcut.key &&
    !!event.ctrlKey === !!shortcut.ctrlKey &&
    !!event.shiftKey === !!shortcut.shiftKey &&
    !!event.altKey === !!shortcut.altKey
  );
}

/**
 * Create a keyboard event handler for multiple shortcuts
 */
export function createKeyboardHandler(shortcuts: KeyboardShortcut[]) {
  return (event: KeyboardEvent) => {
    for (const shortcut of shortcuts) {
      if (matchesShortcut(event, shortcut)) {
        event.preventDefault();
        shortcut.handler();
        break;
      }
    }
  };
}

/**
 * Set up global keyboard listeners with cleanup
 */
export function setupKeyboardListeners(shortcuts: KeyboardShortcut[]) {
  const handler = createKeyboardHandler(shortcuts);

  document.addEventListener("keydown", handler);

  // Return cleanup function
  return () => {
    document.removeEventListener("keydown", handler);
  };
}
