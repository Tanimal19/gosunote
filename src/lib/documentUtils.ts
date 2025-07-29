/**
 * Prevent default context menu to make the app feel more native
 */
function preventContextMenu(event: MouseEvent) {
  event.preventDefault();
}

/**
 * Prevent text selection on non-editable elements
 */
function preventUnwantedSelection(event: Event) {
  const target = event.target as HTMLElement;
  if (!target.matches("textarea") && !target.hasAttribute("contenteditable")) {
    event.preventDefault();
  }
}

/**
 * Set up document-level event listeners for app-like behavior
 */
export function setupDocumentBehavior() {
  document.addEventListener("contextmenu", preventContextMenu);
  document.addEventListener("selectstart", preventUnwantedSelection);

  // Return cleanup function
  return () => {
    document.removeEventListener("contextmenu", preventContextMenu);
    document.removeEventListener("selectstart", preventUnwantedSelection);
  };
}
