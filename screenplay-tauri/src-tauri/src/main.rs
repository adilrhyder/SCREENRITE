// Hides the console/terminal window that would otherwise flash open
// behind the app on Windows — but only in release builds. In a debug
// build (plain `cargo tauri dev`), the console stays visible, which is
// useful while developing: that's where Rust panics and any debug
// output show up.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // This is the entire native shell. It does not touch, parse, or
    // run any of your screenplay app's logic — it just opens the
    // window described in tauri.conf.json, pointed at dist/index.html,
    // and lets the operating system's own WebView2 engine run that
    // page exactly like a browser would, just without any browser
    // chrome around it (no address bar, tabs, or bookmarks bar).
    tauri::Builder::default()
        .run(tauri::generate_context!())
        .expect("error while running the Screenplay app");
}
