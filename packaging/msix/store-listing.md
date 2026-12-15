# Stiq: Microsoft Store submission

Copy each block into the matching Partner Center field.

## Pricing and availability

- Price: Free
- Markets: all
- Visibility: for the first release, choose the option that hides the app from
  Store search but allows the direct link, if it is offered. Test the signed
  install, then make it public.

## Properties

- Category: Productivity
- Collects, accesses or transmits personal information: Yes. Full-trust apps must
  give a privacy policy, and the URL field is hidden if you answer No.
- Privacy policy: https://stiqnotes.vercel.app/privacy
- Website: https://stiqnotes.vercel.app
- Support contact: https://github.com/yaji33/stiq/issues

## Packages

Upload `Stiq_1.1.0.0_x64.msix`. Desktop only.

## Short description

Fast, offline sticky notes for Windows 11. Tuck notes onto the edge of your screen as little stickers, click to peek, and get back to work.

## Description

Stiq is a small, fast sticky notes app that stays out of your way.

Drag a note to the left or right edge of your screen and it tucks away as a cute sticker. Click the sticker to peek at your note, then let it slide back.

Type [] to start a checklist. End a sum with = and Stiq works it out for you, right inside the note.

Pick from 10 paper-inspired themes and 24 colors, from a classic yellow note to a torn page, a blueprint or a terminal.

Everything stays on your PC. There is no account, no cloud, no tracking and no ads. Stiq works fully offline.

Good to know: your notes stay on your PC if you uninstall Stiq, so you won't lose them by accident. To remove them too, delete the com.stiq.notes folder inside your AppData Roaming folder.

## Product features

- Tuck notes onto the screen edge as stickers
- Click a sticker to peek at the note
- Checklists: type [] or press Ctrl+Enter
- Quick math: end a sum with = and press Tab
- 10 themes and 24 colors
- New note from anywhere with Ctrl+Alt+N
- Roll a note up by double-clicking its title bar
- Optional launch at login
- Fully offline, with no account and no tracking

## Keywords

sticky notes, notes, desktop notes, checklist, to-do, quick notes, offline notes

## Restricted capability: runFullTrust

Stiq is an existing Win32 desktop app built with Tauri (Rust and WebView2) and packaged as MSIX. It needs full trust to run as a normal desktop process. It uses this for frameless note windows, docking notes to the screen edge, a system tray icon and one user-configurable global shortcut. It does not run elevated, install services or drivers, or make network requests.

## Restricted capability: unvirtualizedResources

Stiq stores the user's own notes in %APPDATA%\com.stiq.notes. We ask for this capability to exclude only that one folder from file system write virtualization. Registry virtualization is unchanged, and so is the rest of AppData.

It is needed to protect user data:

1. Existing users already have notes in this folder from the version distributed outside the Store. The Store version must read and write the same files so both versions stay in sync.
2. With virtualization on, new notes would be saved in a private package location and permanently deleted on uninstall. Users would lose personal notes without warning.

The folder contains only the app's own JSON files (notes, settings and window positions). Stiq does not read or change other apps' data. We tell users in the Store description that notes are kept after uninstall and how to remove them.

## Notes for certification

No account or sign-in is needed, and the app works offline.

1. Launch Stiq. A sticky note opens on the desktop and an icon appears in the system tray.
2. Type in the note. It saves automatically.
3. Drag the note by its title bar to the left or right screen edge. It becomes a sticker. Click the sticker to open it.
4. Type "450 * 1.12 =" and press Tab to insert the result.
5. Right-click the tray icon for New note, Show all notes, Launch at login, Settings and Quit.

Closing a note does not quit the app. Use Quit Stiq in the tray menu. Launch at login is off by default and uses the startupTask extension.

## Screenshots

At least 1 is required and 4 or more are recommended. PNG, 1366 x 768 or larger. Show only the free version: do not use the website cover images, because they show Pro themes, Pro stickers and app pinning.

1. Several notes in different themes and colors
2. Notes tucked on the screen edge, one peeking
3. A checklist and a quick math result
4. The Settings window
