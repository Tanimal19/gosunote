import { getCurrentWindow } from "@tauri-apps/api/window";
import { WebviewWindow } from "@tauri-apps/api/webviewWindow";
import { WINDOW_CONFIG, BACKGROUNDS } from "./constants";

/**
 * Toggle the always-on-top state of the current window
 */
export async function toggleWindowStayOnTop(
  currentState: boolean
): Promise<boolean> {
  try {
    const newState = !currentState;
    await getCurrentWindow().setAlwaysOnTop(newState);
    return newState;
  } catch (error) {
    console.error("Failed to toggle always on top:", error);
    throw error;
  }
}

/**
 * Toggle window transparency by modifying background opacity
 */
export function toggleWindowTransparency(currentState: boolean): boolean {
  try {
    const newState = !currentState;
    const htmlElement = document.documentElement;

    htmlElement.style.background = newState
      ? BACKGROUNDS.TRANSPARENT
      : BACKGROUNDS.OPAQUE;

    return newState;
  } catch (error) {
    console.error("Failed to toggle transparency:", error);
    throw error;
  }
}

/**
 * Create a new note window with default configuration
 */
export async function createNewNoteWindow(): Promise<WebviewWindow> {
  const windowId = `note-${Date.now()}`;

  const newWindow = new WebviewWindow(windowId, {
    url: "/",
    title: WINDOW_CONFIG.TITLE,
    width: WINDOW_CONFIG.DEFAULT_WIDTH,
    height: WINDOW_CONFIG.DEFAULT_HEIGHT,
    resizable: true,
    minimizable: true,
    maximizable: true,
    closable: true,
    alwaysOnTop: false,
    transparent: true,
    decorations: false,
  });

  // Set up event listeners
  newWindow.once("tauri://created", () => {
    console.log("New note window created");
  });

  newWindow.once("tauri://error", (error) => {
    console.error("Error creating new note window:", error);
  });

  return newWindow;
}

/**
 * Close the current window
 */
export async function closeCurrentWindow(): Promise<void> {
  try {
    await getCurrentWindow().close();
  } catch (error) {
    console.error("Failed to close window:", error);
    throw error;
  }
}
