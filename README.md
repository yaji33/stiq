<div align="center">
  <img src="https://stiqnotes.com/favicon-192.png?v=2" width="72" height="72" alt="Stiq" />
  <h1>Stiq</h1>
  <p>Free sticky notes that tuck onto the edge of your screen. For Windows 11 and Mac (beta).</p>
  <p>
    <a href="https://stiqnotes.com"><b>Download</b></a> ·
    <a href="https://stiqnotes.com/guide"><b>Guide</b></a> ·
    <a href="https://stiqnotes.com/pro"><b>Pro</b></a> ·
    <a href="https://stiqnotes.com/microsoft-sticky-notes-alternative"><b>Compare with Microsoft Sticky Notes</b></a>
  </p>
  <p>
    <a href="LICENSE"><img src="https://img.shields.io/github/license/yaji33/stiq?style=flat&color=555555" alt="MIT License" /></a>
    <img src="https://img.shields.io/badge/platform-Windows%2011%20%7C%20Mac%20(beta)-0078d4?style=flat" alt="Windows 11 and Mac (beta)" />
    <img src="https://img.shields.io/badge/Tauri%20v2-Rust%20%2B%20Svelte%205-24c8db?style=flat" alt="Tauri v2, Rust and Svelte 5" />
  </p>
  <a href="https://stiqnotes.com"><img src="https://stiqnotes.com/assets/share.png?v=2" width="760" alt="Stiq: sticky notes that tuck away" /></a>
</div>

## What is Stiq?

Drag a note to the left or right edge of your screen and it folds into a small sticker. Click the sticker to open it again. Your notes stay on your computer, with no account and no cloud.

## Get Stiq

- **Windows 11:** [stiqnotes.com](https://stiqnotes.com)
- **Mac (beta):** [stiqnotes.com/mac](https://stiqnotes.com/mac)

Stiq is new and isn't code-signed yet, so Windows or Chrome may show a warning.

## Free

- Unlimited notes, each in its own small window
- 13 themes, 24 colors and 10 stickers
- Checklists: type `[] ` or press `Ctrl+Enter`
- Math: type `450 * 1.12 =` and press `Tab`
- Trash, so deleted notes can come back
- Works offline. No tracking. It checks for new versions, and you can turn that off.

## Pro, $6 once

- All 28 themes and all 42 stickers, plus your own
- Pin notes to an app or browser tab
- Pictures on notes, Quick Switcher and Markdown export

Try it free for 7 days inside the app, no card needed. [See Stiq Pro](https://stiqnotes.com/pro).

## About this repo

This is Stiq Core, the open-source version of Stiq for Windows. It's at version 0.2.2. The app on the website is newer and also includes the Pro features, the trial and the Mac beta, which aren't in this repo.

The shortcuts and file locations below are for Stiq Core.

## Controls & Shortcuts

| Action | Control |
| :--- | :--- |
| Create and focus a new note | `Ctrl+Alt+N` *(customizable in Settings)* |
| Show or hide all notes | Off until you pick a shortcut in Settings *(edge stickers stay put)* |
| Roll up / expand a note | Double-click the note title bar |
| Toggle / insert `- [ ]` checklist item | Title-bar checklist icon or `Ctrl+Enter` *(or click `[ ]` / bottom checklist pill)* |
| Insert inline calculation result (`... =`) | `Tab` *(or click the `= result` chip in the bottom bar)* |
| Move a note | Drag the note title bar |
| Dock / peek a note at the screen edge | Drag to left/right edge; click tab to peek (hover nudges) |
| Show all notes | Left-click the tray icon |
| Tray menu | Right-click tray icon (*New note*, *Show all notes*, *Launch at login*, *Settings*, *Quit Stiq*) |
| Delete a note | Click the trash icon twice within 3 seconds (`Delete?`) |
| Bring back a deleted note | Settings, then **Trash** *(keeps the latest 50)* |
| Close open picker popover | Press `Esc` or click outside |

## Data Storage

All data stays local on your machine under `%APPDATA%\com.stiq.notes\`:

- `notes/<id>.json`: Each note's text, color, theme, and cozy sticker
- `trash/<id>.json`: Deleted notes you can still bring back
- `settings.json`: Default color/theme, font size, always-on-top, animations, launch at login, and global shortcut

Writes go to a `.tmp` file first and atomically replace the target so crashes cannot corrupt saved notes.

## Development & Building from Source

### Prerequisites (Windows 11)

- **Node.js** and **pnpm**
- **Rust** (edition 2024 / `rustc 1.85+`)
- **Visual Studio C++ Build Tools** (MSVC linker & Windows SDK)
- **Microsoft Edge WebView2 Runtime** (pre-installed on Windows 11)

### Commands

```bash
# Install dependencies
pnpm install

# Run in development mode (Vite + Tauri)
pnpm tauri dev

# Type-check frontend
pnpm check

# Check and test Rust backend
cd src-tauri && cargo check && cargo test

# Build release executable and Windows installers
pnpm tauri build
```

Release artifacts are written to:

- Standalone binary: `src-tauri/target/release/stiq.exe`
- Windows installers: `src-tauri/target/release/bundle/`

## Tech Stack

- **Desktop shell:** Tauri v2, Rust (edition 2024)
- **Frontend:** SvelteKit (Svelte 5 runes, static adapter), TypeScript, Tailwind CSS v4

## Contributing

Bug reports, ideas and fixes are welcome. Start with [CONTRIBUTING.md](CONTRIBUTING.md).

## License

Released under the [MIT License](LICENSE).
