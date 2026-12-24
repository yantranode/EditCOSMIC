<p align="center">
  <img src="res/io.github.editcosmic.EditCOSMIC.svg" width="96" height="96" alt="EditCOSMIC icon" />
</p>

<h1 align="center">EditCOSMIC</h1>

<p align="center">
  A fast, lightweight, native plain-text and code editor for <strong>Pop!_OS COSMIC</strong>, inspired by <strong>CotEditor</strong> (macOS) and written in Rust with <code>libcosmic</code>.
</p>

<p align="center">
  <a href="LICENSE"><img alt="License: MPL-2.0" src="https://img.shields.io/badge/license-MPL--2.0-blue.svg" /></a>
  <img alt="Built with Rust" src="https://img.shields.io/badge/built%20with-Rust-orange.svg" />
  <img alt="Desktop: Pop!_OS COSMIC" src="https://img.shields.io/badge/desktop-Pop!__OS%20COSMIC-48b9c7.svg" />
</p>

---

## Screenshots

| Editor (Nord Theme) |
| :---: |
| ![EditCOSMIC running with the Nord theme](res/screenshots/editor-nord.png) |

| Settings & 12 Themes | Compact Menu |
| :---: | :---: |
| ![EditCOSMIC Settings with 12 live theme previews](res/screenshots/settings-themes.png) | ![EditCOSMIC overflow menu](res/screenshots/menu.png) |

---

## Design Philosophy

Clean, distraction-free, instant-launch plain-text editing—not a bloated IDE. Inspired by CotEditor:

- Edge-to-edge paper canvas with whisper-thin hairline dividers and zero boxy chrome
- Single quiet unified title/toolbar (`+`, Open, `⋯` overflow menu on the left; centered document title; Find, Line Numbers, Word Wrap, Inspector, Settings, and Save icon toggles on the right)
- Slim auto-hiding `28px` tab bar (hidden automatically when only one file is open)
- Top-sliding compact Find & Replace strip
- Collapsible right-side Document Inspector panel (`Ctrl+I`)
- Ultra-slim `24px` bottom status bar with flat inline controls

## Features

- **12 Curated Themes**: Choose from **System** (follows Pop!_OS COSMIC light/dark automatically), **Paper**, **Sepia**, **Solarized Light**, **Gruvbox Light**, **One Light**, **Graphite**, **Nord**, **Dracula**, **Gruvbox Dark**, **Solarized Dark**, and **Monokai**—complete with live swatch previews and matching `two-face` / `syntect` syntax palettes.
- **Persistent Settings (`Ctrl+,`)**: Saved to `~/.config/editcosmic/settings.json` (or `$XDG_CONFIG_HOME/editcosmic/settings.json`):
  - *Appearance*: Theme swatch grid, font size (`9–32 px`), line spacing (`Compact`, `Normal`, `Relaxed`, `Double`), line numbers, active-line highlight, status bar visibility.
  - *Editing*: Soft word wrap, auto-indent on Enter, bracket matching, auto-close brackets & quotes (`()`, `[]`, `{}`, `""`, `''`), indent style (Spaces vs Tabs), tab width (`2`, `4`, `8`).
  - *Files*: Default line ending (`LF` / `CRLF`), trim trailing whitespace on save, ensure final newline on save, confirm before closing unsaved files.
- **Multi-File Tabs & Native Dialogs**: Unsaved-change dot indicator (`•`), unsaved-changes confirmation dialog, and XDG Portal Open (multi-file) / Save dialogs.
- **Smooth Editing**: Viewport-culled line number gutter (click any line number to jump), undo/redo snapshot stack with word coalescing, bracket matching, auto-indent, and font zoom.
- **Lightweight Syntax Highlighting**: Snapshot-cached pure-Rust `syntect` highlighting (via `two-face`) for **Plain Text**, **Markdown**, **JSON**, **TOML**, **YAML**, **Python**, **Rust**, **Bash**, **HTML**, **CSS**, and **JavaScript** (auto-detected by extension, filename, and shebang).
- **Find & Replace**: Literal and Regex search (`Aa` case sensitivity, `.*` regex), live in-editor match highlighting, wrap-around Next/Previous navigation, and Replace / Replace All (with regex capture groups).
- **Pop!_OS Desktop Integration**: Includes a `.desktop` file with text/code MIME associations for COSMIC Files **Open With**, a custom SVG icon, and a `justfile` for one-command release installation.

## Keyboard Shortcuts

| Action | Shortcut |
| --- | --- |
| New Tab | `Ctrl+N` |
| Open File(s) | `Ctrl+O` |
| Save | `Ctrl+S` |
| Save As | `Ctrl+Shift+S` |
| Close Tab | `Ctrl+W` |
| Next / Previous Tab | `Ctrl+Tab` / `Ctrl+Shift+Tab` |
| Undo / Redo | `Ctrl+Z` / `Ctrl+Y` (`Ctrl+Shift+Z`) |
| Find / Find & Replace | `Ctrl+F` / `Ctrl+H` |
| Find Next / Previous | `F3` / `Shift+F3` |
| Toggle Word Wrap | `Alt+Z` |
| Toggle Document Inspector | `Ctrl+I` |
| Settings | `Ctrl+,` |
| Zoom In / Out / Reset | `Ctrl+=` / `Ctrl+-` / `Ctrl+0` |
| Close Find / Settings / Cancel Dialog | `Esc` |
| Quit | `Ctrl+Q` |

## Build & Install on Pop!_OS

### Prerequisites

- Rust toolchain (`cargo` / `rustc`)
- System dev headers: `libwayland-dev` and `libxkbcommon-dev`
- [`just`](https://github.com/casey/just) (optional—or run the `cargo` commands directly)

```bash
sudo apt install libwayland-dev libxkbcommon-dev just
```

### Install

```bash
git clone https://github.com/yantranode/EditCOSMIC.git
cd EditCOSMIC
just install
```

This builds the stripped release binary and installs:
- `~/.local/bin/editcosmic`
- `~/.local/share/applications/io.github.editcosmic.EditCOSMIC.desktop`
- `~/.local/share/icons/hicolor/scalable/apps/io.github.editcosmic.EditCOSMIC.svg`

> Make sure `~/.local/bin` is on your `PATH` so COSMIC Launcher can launch `editcosmic`.

### Run Tests

```bash
just test
```

### Open Files from Terminal

```bash
editcosmic README.md src/main.rs
```

### Uninstall

```bash
just uninstall
```

## License

Licensed under the [Mozilla Public License 2.0 (MPL-2.0)](LICENSE).
