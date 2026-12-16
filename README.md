<p align="center">
  <br>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/icons/gosunote-logo-white.svg">
    <img src="assets/icons/gosunote-logo.svg" width="433" alt="Gosunote">
  </picture>
  <br><br>
  A lightweight, floating desktop notepad for developers.
  <br>
  Always on top, see-through, and mouse-free.
  <br><br>
  <a href="#hotkeys">Hotkeys&nbsp;&rsaquo;</a>
  &nbsp;&nbsp;
  <a href="#build-from-source">Build from source&nbsp;&rsaquo;</a>
</p>

<br>

## A ghost of a sticky note.

Gosunote (from *ゴースト / gosuto*, Japanese for "ghost") is a minimal sticky
note app for developers who want to jot down quick thoughts without breaking
their flow. It floats above your other windows, and a hotkey shows or hides it
from anywhere.

The yellow background is see-through, the black text is not. Make it more or
less opaque, or switch to a solid background.

<br>

## Markdown, without the markers.

Headings, bold, and bullet and numbered lists are styled as you type. The
markers are hidden, except on the line you are editing.

<br>

## Your notes are just files.

Gosunote saves what you write as you write it, one `.md` file per note. The
note list finds a note by typing part of its title. No cloud, no login.

| | |
|:--|:--|
| **macOS** | `~/Library/Application Support/gosunote/` |
| **Windows** | `%APPDATA%\gosunote\` |

<br>

## Hotkeys

| Action | macOS | Windows |
|:--|:--|:--|
| Show / hide (global) | `Cmd+Shift+Space` | `Ctrl+Shift+Space` |
| Transparent / solid (global) | `Cmd+Shift+O` | `Ctrl+Shift+O` |
| More / less opaque background, in transparent mode | `Cmd+Shift+↑` / `Cmd+Shift+↓` | `Ctrl+Shift+↑` / `Ctrl+Shift+↓` |
| New note | `Cmd+N` | `Ctrl+N` |
| Note list | `Cmd+P` | `Ctrl+P` |
| Delete the selected note (in the list) | `Cmd+Backspace` | `Ctrl+Backspace` |
| Undo | `Cmd+Z` | `Ctrl+Z` |
| Redo | `Cmd+Shift+Z` | `Ctrl+Y` |
| Quit | `Cmd+Q` | `Ctrl+Q` |

<br>

## Tech Specs

| | |
|:--|:--|
| **Platforms** | macOS and Windows |
| **Built with** | Rust and [GPUI](https://gpui.rs): native rendering, no webview |
| **Editor** | Multi-line, with IME support, undo / redo and scrolling |
| **Not planned for the first version** | Checklists, code highlighting |

<br>

## Build from source

```sh
git clone https://github.com/Tanimal19/gosunote.git
cd gosunote
cargo run
```

Requires the latest stable [Rust](https://rustup.rs), plus Xcode Command Line
Tools on macOS or MSVC Build Tools on Windows.

To build `target/release/Gosunote.app` on macOS, signed ad hoc for your own Mac:

```sh
scripts/bundle-macos.sh
```

<br>
<br>

<p align="center">
  <img src="assets/icons/gosunote-app-icon.svg" width="64" height="64" alt="">
  <br>
  <sub>Designed and built by <a href="https://github.com/Tanimal19">Bob Cheng</a>.</sub>
</p>
