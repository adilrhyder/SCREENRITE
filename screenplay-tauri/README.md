# Screenplay — desktop shell (Windows)

This wraps your `screenplay.html` in a native Windows window using
Tauri, instead of a browser tab. The editor is unchanged; Fountain
export uses a native Save dialog in the desktop app and falls back to
browser downloads when opened in a regular browser. When autosave is
enabled, drafts are kept in local storage; after choosing a Fountain
file, desktop autosave also writes edits to that file. The status
under the author field shows save progress, with an underlined toggle
to turn autosave on or off.

What Tauri adds is the shell around it: a plain window with no address
bar, tabs, or bookmarks — and, because it's built on Rust and your
machine's own WebView2 (not a bundled copy of Chromium, like Electron
uses), the result is a few megabytes instead of 100+, and starts in
well under a second.

The Rust app passes `cargo check` on Windows. The save dialog and
autosave behavior still need an interactive run in the desktop app.
If `cargo tauri dev` reports an error, paste it back to me and I'll
help fix it.

## 1. Install Rust

Go to <https://rustup.rs>, download `rustup-init.exe`, and run it. The
default options are correct — on Windows this installs the MSVC
toolchain. If it warns that you're missing C++ build tools, it will
link you to the Visual Studio Installer; there you only need the
**"Desktop development with C++"** workload, not the full Visual
Studio IDE.

## 2. Install the Tauri command-line tool

Open PowerShell and run:

```
cargo install tauri-cli --version "^2" --locked
```

This is the only extra tool needed — there's no Node.js, npm, or any
JavaScript build step involved, since your app is already plain
HTML/CSS/JS with nothing to compile.

## 3. Generate the app icon

An icon is required before `cargo tauri build` can produce a real
installer (it's optional for `cargo tauri dev`, which just runs the
app in place). A simple placeholder image is included at
`src-tauri/icons/app-icon-source.png` — from the project's root
folder, run:

```
cargo tauri icon src-tauri/icons/app-icon-source.png
```

This generates the full `icons/` folder, including `icon.ico`, which
`tauri.conf.json` already points to. Swap in your own square image
(ideally 1024×1024) later and re-run the same command whenever you
want a different icon.

## 4. Run it

From the project's root folder:

```
cargo tauri dev
```

The first run will take a few minutes — it downloads and compiles the
Rust dependencies. After that, starting it again is fast. This opens
your screenplay app in its own window.

## 5. Build a real, shareable installer

```
cargo tauri build
```

This produces `Screenplay.exe` and an NSIS installer under
`src-tauri/target/release/bundle/nsis/`. That installer is what you'd
actually send to someone else to install the app on their own PC.

## What's deliberately not included yet

- **Native file handling.** Export > Fountain opens a native Save As
  dialog; Import opens a native picker and makes the selected file the
  active save target. Edits autosave to that file when enabled, and
  Ctrl+S saves it immediately without a dialog. With no active file,
  Ctrl+S saves the local draft; use Export to choose a file. The
  autosave toggle controls both local draft and file autosaving, and
  its setting is remembered between launches. Browser imports use the
  browser picker and do not provide a disk path.
- **A frameless window.** It currently keeps the plain Windows title
  bar (just the title, minimize/maximize/close — no menu, no toolbar).
  Removing that too, so the page's own black-on-white design goes all
  the way to the top of the window, is a small follow-up change if you
  want it; it just requires a small drag-handle region added to the
  page, since removing the OS title bar also removes the OS's usual
  way of letting you move the window.
