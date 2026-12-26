# ScreenRite — desktop shell (Windows)

This wraps your `screenplay.html` in a native Windows window using
Tauri, instead of a browser tab. The editor is unchanged; Fountain
export uses a native Save dialog in the desktop app and falls back to
browser downloads when opened in a regular browser. When autosave is
enabled, drafts are kept in local storage; after choosing a Fountain
file, desktop autosave also writes edits to that file. Save progress
appears under the Import/Export actions, with an underlined toggle
below it to turn autosave on or off.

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
app in place). The project-root `Logo.png` is used for both the app
icon and the centered header logo. From the `screenplay-tauri` folder,
run:

```
cargo tauri icon dist/Logo.png
```

This generates the full `icons/` folder, including `icon.ico`, which
`tauri.conf.json` already points to. Re-run the command whenever you
replace `Logo.png`.

## 4. Run it

From the project's root folder:

```
cargo tauri dev
```

The first run will take a few minutes — it downloads and compiles the
Rust dependencies. After that, starting it again is fast. This opens
ScreenRite in its own window.

## 5. Build a real, shareable installer

```
cargo tauri build
```

This produces `ScreenRite.exe` and an NSIS installer under
`src-tauri/target/release/bundle/nsis/`. That installer is what you'd
actually send to someone else to install the app on their own PC.

## Current behavior and future work

- **Wiki Tabs and references.** Wiki under Index switches from the
  screenplay editor to named, plain-text Tabs; enter a unique name in the
  New Tab field and press Enter to create one. Click the selected Tab's
  name to rename it inline; press Enter to apply or Escape to cancel. A
  duplicate name resets to the original name so you can try again. Each
  element can contain multiple paragraphs separated by blank lines; use
  Add Element to create a separate numbered element. In
  Script, select text within one screenplay element and choose Reference
  to link it to a Wiki element using `TabName:Index`; click linked text
  to open that element in Wiki. Wiki data and screenplay references are
  stored in a ScreenRite-marked Fountain boneyard section at the end of
  the same file and restored when imported. Browser drafts also keep
  Wiki data and references locally.
- **Native file handling.** New opens a native Save As dialog and
  creates an empty `.fountain` file; that file becomes the active save
  target. Export > Fountain also opens a native Save As dialog, while
  Import opens a native picker and makes the selected file active.
  Screenplay and Wiki edits autosave to the active file when enabled,
  and Ctrl+S saves it immediately without a dialog. With no active file,
  Ctrl+S saves the local draft; use New or Export to choose a file. The
  autosave toggle controls both local draft and file autosaving, and its
  setting is remembered between launches. Browser imports use the
  browser picker and do not provide a disk path.
- **Script drafts.** Use the Draft menu beneath the author field to
  switch between saved drafts or create a new copy of the current
  script. All drafts are kept in the same Fountain file; the active
  script remains standard Fountain text and the other drafts are
  stored in a Fountain boneyard block.
- **A frameless window.** It currently keeps the plain Windows title
  bar (just the title, minimize/maximize/close — no menu, no toolbar).
  Removing that too, so the page's own black-on-white design goes all
  the way to the top of the window, is a small follow-up change if you
  want it; it just requires a small drag-handle region added to the
  page, since removing the OS title bar also removes the OS's usual
  way of letting you move the window.

## Publish the browser version with GitHub Pages

The browser version uses the same frontend as the desktop app. It hides
the desktop-only New button, while browser import, Fountain downloads,
printing to PDF, and local draft autosave remain available. Drafts are
stored in each user's browser and are not uploaded to a server.
The Gulzar Urdu font is bundled in `dist/fonts` under the SIL Open Font
License, so Urdu rendering does not require network access or a
system-wide font installation. Keep its `OFL.txt` alongside the font
when redistributing the app.

The repository includes a GitHub Actions workflow that publishes
`screenplay-tauri/dist` whenever `main` is updated:

1. Push or merge the version you want to publish into `main`.
2. In the GitHub repository, open **Settings → Pages** and set the
   build and deployment source to **GitHub Actions**.
3. Open the **Actions** tab and wait for **Deploy ScreenRite to GitHub
   Pages** to finish. Its deployment summary shows the site URL.

The browser tab icon is `dist/Logo.png`, referenced by `dist/index.html`.
The workflow uploads the whole `dist` folder, so no additional Actions
step is needed; keep the icon filename and capitalization unchanged.

The site will be available at
`https://<GitHub-username>.github.io/SCREENRITE/`. No separate repository
or backend is required.
