# 👻 Gosunote

> A lightweight, floating desktop notepad for developers — always on top, see-through, and mouse-free.

Gosunote (from *ゴースト / gosuto*, Japanese for "ghost") is a minimal sticky note app for developers who want to jot down quick thoughts **without breaking their flow**.

It is being rewritten in pure Rust with [GPUI](https://gpui.rs): native rendering, no webview. Targets macOS and Windows.

---

## ✨ Features

- [x] **Always on top**, borderless window
- [x] **Transparent background** (sticky-note yellow with adjustable opacity, 50% by default; opaque black text), switchable to a solid background
- [x] **Global hotkeys** to show / hide the note and toggle transparency
- [x] **Multi-line text editor** with IME support, undo / redo and scrolling
- [x] **Basic Markdown**: headings, bold, bullet and numbered lists
  - Markers are hidden, except on the line being edited
- [x] **Multiple notes** with a filterable list
- [x] **Auto-save** to local `.md` files, one per note (no cloud, no login)
  - macOS: `~/Library/Application Support/gosunote/`
  - Windows: `%APPDATA%\gosunote\`

Not planned for the first version: checklists, code highlighting.

## ⌨️ Hotkeys

| Action | macOS | Windows |
|---|---|---|
| Show / hide (global) | `Cmd+Shift+Space` | `Ctrl+Shift+Space` |
| Transparent / solid (global) | `Cmd+Shift+O` | `Ctrl+Shift+O` |
| More / less opaque background, in transparent mode | `Cmd+Shift+↑` / `Cmd+Shift+↓` | `Ctrl+Shift+↑` / `Ctrl+Shift+↓` |
| New note | `Cmd+N` | `Ctrl+N` |
| Note list | `Cmd+P` | `Ctrl+P` |
| Delete the selected note (in the list) | `Cmd+Backspace` | `Ctrl+Backspace` |
| Undo | `Cmd+Z` | `Ctrl+Z` |
| Redo | `Cmd+Shift+Z` | `Ctrl+Y` |
| Quit | `Cmd+Q` | `Ctrl+Q` |

## 🛠️ Development

Requires the latest stable [Rust](https://rustup.rs), plus Xcode Command Line Tools on macOS or MSVC Build Tools on Windows.

```sh
cargo run
```
