// Font families
export const FONTS = {
  SYSTEM: '"Segoe UI", Tahoma, Geneva, Verdana, sans-serif',
  MONOSPACE: '"Consolas", Courier, monospace',
} as const;

// Color scheme
export const COLORS = {
  BACKGROUND: "hsl(48, 100%, 97%, 75%)",
  TEXT_PRIMARY: "hsl(0, 3%, 6%)",
  TEXT_SECONDARY: "hsl(0, 0%, 20%)",
  CODE_BACKGROUND: "hsl(51, 21%, 88%)",
  CODE_TEXT: "hsl(5, 61%, 54%)",
  QUOTE_BORDER: "hsl(55, 10%, 79%)",
  SCROLLBAR_THUMB: "hsl(50, 3%, 42%)",
  BUTTON_HOVER: "hsl(49, 7%, 70%)",
  BUTTON_ACTIVE: "rgb(218, 216, 206)",
  CLOSE_BUTTON_HOVER: "hsl(5, 61%, 65%)",
} as const;

// Layout dimensions
export const LAYOUT = {
  EDITOR_PADDING: "16px",
  EDITOR_MARGIN: "16px 0",
  FONT_SIZE: "14px",
  LINE_HEIGHT: "1.5em",
  SCROLLBAR_WIDTH: "6px",
} as const;
