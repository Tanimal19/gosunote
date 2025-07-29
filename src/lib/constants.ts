// Window configuration constants
export const WINDOW_CONFIG = {
  DEFAULT_WIDTH: 320,
  DEFAULT_HEIGHT: 400,
  TITLE: "Gosunote",
} as const;

// Keyboard shortcuts
export const KEYBOARD_SHORTCUTS = {
  TOGGLE_STAY_ON_TOP: "Ctrl+Shift+P",
  TOGGLE_TRANSPARENCY: "Ctrl+Shift+T",
} as const;

// Background colors with transparency
export const BACKGROUNDS = {
  TRANSPARENT: "hsl(48, 100%, 97%, 60%)",
  OPAQUE: "hsl(48, 100%, 97%, 100%)",
  TITLEBAR: "hsl(48, 100%, 97%)",
} as const;

// Button dimensions
export const BUTTON_DIMENSIONS = {
  WIDTH: 30,
  HEIGHT: 30,
  TITLEBAR_HEIGHT: 30,
} as const;
