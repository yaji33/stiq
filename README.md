<div align="center">
  <img src="src-tauri/icons/128x128.png" width="72" height="72" alt="Stiq" />
  <h1>Stiq</h1>
  <p>Free, open-source sticky notes for Windows 11 that tuck onto the edge of your screen.</p>
  <p>
    <a href="https://stiqnotes.com"><b>Website</b></a> ·
    <a href="https://github.com/yaji33/stiq/releases/latest"><b>Download</b></a> ·
    <a href="https://stiqnotes.com/guide"><b>Guide</b></a> ·
    <a href="https://stiqnotes.com/microsoft-sticky-notes-alternative"><b>Compare with Microsoft Sticky Notes</b></a>
  </p>
  <p>
    <a href="https://github.com/yaji33/stiq/releases"><img src="https://img.shields.io/github/v/release/yaji33/stiq?style=flat&color=ebae2f" alt="Release" /></a>
    <a href="LICENSE"><img src="https://img.shields.io/github/license/yaji33/stiq?style=flat&color=555555" alt="MIT License" /></a>
    <img src="https://img.shields.io/badge/platform-Windows%2011-0078d4?style=flat" alt="Windows 11" />
    <img src="https://img.shields.io/badge/Tauri%20v2-Rust%20%2B%20Svelte%205-24c8db?style=flat" alt="Tauri v2 Rust + Svelte 5" />
    <img src="https://img.shields.io/badge/offline--first-notes%20stay%20local-4c9a63?style=flat" alt="Offline-first, notes stay local" />
  </p>
</div>

<div align="center">
  <img src="docs/screenshots/stiq-cover.png" width="760" alt="Stiq desktop showcase with magnetized 2D sticker tabs and tactile themes" />
  <p><sub><i>Offline-first sticky notes with magnetized 2D sticker edge tabs, tactile themes, and live checklists.</i></sub></p>
</div>

<br />

<div align="center">
  <table>
    <tr>
      <td align="center"><img src="docs/screenshots/theme-origami.png" width="145" alt="Origami Fold theme" /><br /><sub><b>Origami Fold</b></sub></td>
      <td align="center"><img src="docs/screenshots/theme-frosted.png" width="145" alt="Frosted Glass theme" /><br /><sub><b>Frosted Glass</b></sub></td>
      <td align="center"><img src="docs/screenshots/theme-pixel.png" width="145" alt="Pixel Retro theme" /><br /><sub><b>Pixel Retro</b></sub></td>
      <td align="center"><img src="docs/screenshots/theme-notebook.png" width="145" alt="Notebook theme" /><br /><sub><b>Notebook</b></sub></td>
    </tr>
  </table>
</div>

## What is Stiq?

Stiq is a free, offline-first sticky notes app for Windows 11. Drag a note to the left or right edge of your screen and it folds into a small sticker. Click the sticker to open the note again. Your notes stay on your PC, with no account needed.

## Features

- **Multi-note frameless windows**: Each note opens in its own compact desktop window with remembered position and size.
- **24 curated palettes**: 17 muted light tones and 7 dark tones with verified WCAG AA contrast (`>= 4.5:1`) and smooth color crossfades.
- **13 tactile Core themes**: *Classic*, *Index Card*, *Blueprint*, *Legal Pad*, *Terminal*, *Watercolor*, *Washi Tape*, *Corkboard Pin*, *Torn Paper*, *Stickers*, and three for Christmas: *Christmas Eve*, *String Lights*, and *Gift Wrap*.
- **Cozy 2D sticker edge tabs**: Drag any note to the left or right screen edge to tuck it into a magnetized 2D sticker tab (*Stiq Mascot*, *Mochi Cat*, or classic *Paper Tab*); click to peek (hovers nudge out gently), and drag inward or right-click to undock.
- **System tray resident**: Stays out of the way in the tray with a customizable global shortcut (`Ctrl+Alt+N` by default) and optional **Launch at login**.
- **Smart live scratchpad**: Type `[] ` or click the title-bar checklist icon (`Ctrl+Enter`) for clickable checklists (plus a quick checklist drawer in the bottom bar), and end any calculation with `=` (e.g. `450 * 1.12 =`, `$1,200 - 10% =`) to evaluate inline with `Tab` or one-click insert & copy.
- **Smooth window motion**: Flicker-free open/close transitions and double-click title-bar roll-up, respecting `prefers-reduced-motion` and the in-app **Animations** setting.
- **Trash**: Deleted notes wait in Settings so you can bring them back. Stiq keeps the latest 50.
- **Color emoji support**: Color emoji font stack across all themes plus a built-in title-bar emoji picker.
- **Offline-first & crash-safe**: Zero accounts, zero telemetry. The only thing Stiq looks up is whether a new version is out, and you can turn that off. Notes and settings persist locally using atomic temp-file-and-rename writes.

## Stiq Pro

Looking for more themes, custom stickers, or app-aware workflows? See everything in **Stiq Pro** at [stiqnotes.com/pro](https://stiqnotes.com/pro), or try Stiq in your browser at [stiqnotes.com](https://stiqnotes.com):

- **15 Extra Themes**: Minimalist (*Swiss Grid*, *E-Ink Matte*, *Linen Card*), Tech (*IDE Buffer*, *PCB Trace*, *Telemetry HUD*), and Craft (*Frosted Glass*, *Origami Fold*, *Holo Foil*, *Neon Sign*, *Pixel Retro*, *Thermal Receipt*, *Cassette J-Card*, *Riso Print*, *Notebook*).
- **42 Built-In Stickers + Custom Uploads**: Cozy pets & sleek bezel stickers (*Terminal Prompt*, *Matte Vinyl*, *Sleepy Fox*, *Boba Bear*, and more) plus PNG, JPG, WebP, and SVG uploads.
- **App & Browser Tab Pinning**: Bind cheat-sheet or reference notes to specific desktop apps or active browser tabs.
- **Image Pasting & Power Tools**: Paste or drop screenshots onto notes, search instantly with Quick Switcher (`Ctrl+Alt+K`), and export 1-click Markdown backups.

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
