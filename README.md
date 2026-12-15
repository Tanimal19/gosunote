# 👻 Gosunote

> A tiny floating notepad that stays on top of your other windows.

Gosunote (from *ゴースト / gosuto*, Japanese for "ghost") is a minimal sticky note for jotting down quick thoughts, snippets, or todos without leaving what you are doing. It is written in Rust with [egui](https://github.com/emilk/egui).

## Features

- Plain-text editor (Chinese / Japanese text supported via system fonts)
- Global hotkey: **Ctrl+Shift+G** shows or hides the note from anywhere
- Transparent, frameless window
- Always on top
- Auto-save (also **Ctrl+S**)

## Build

```sh
cargo run --release
```

## Where the note is saved

| OS | Path |
|---|---|
| Windows | `%APPDATA%\gosunote\note.txt` |
| macOS | `~/Library/Application Support/gosunote/note.txt` |
| Linux | `~/.local/share/gosunote/note.txt` |

## Usage

- Drag the top bar to move the window.
- Drag the bottom-right corner to resize.

## License

MIT
