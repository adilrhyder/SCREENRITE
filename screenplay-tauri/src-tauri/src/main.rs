// Hides the console/terminal window that would otherwise flash open
// behind the app on Windows — but only in release builds. In a debug
// build (plain `cargo tauri dev`), the console stays visible, which is
// useful while developing: that's where Rust panics and any debug
// output show up.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::{
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
    sync::Mutex,
};

use tauri::{Manager, State};
use tauri_plugin_dialog::DialogExt;

struct SaveState {
    current_file: Mutex<Option<PathBuf>>,
    path_record: PathBuf,
}

fn remember_file(state: &SaveState, path: &Path) -> Result<(), String> {
    let path_text = path
        .to_str()
        .ok_or_else(|| "The selected file path cannot be stored.".to_string())?;
    let parent = state
        .path_record
        .parent()
        .ok_or_else(|| "Could not determine the app settings directory.".to_string())?;

    fs::create_dir_all(parent)
        .map_err(|error| format!("Could not create the app settings directory: {error}"))?;
    fs::write(&state.path_record, path_text)
        .map_err(|error| format!("Could not remember the screenplay file: {error}"))?;

    let mut current_file = state
        .current_file
        .lock()
        .map_err(|error| format!("Could not update the screenplay file: {error}"))?;
    *current_file = Some(path.to_path_buf());
    Ok(())
}

#[tauri::command]
async fn save_fountain_file(
    app: tauri::AppHandle,
    state: State<'_, SaveState>,
    suggested_name: String,
    contents: String,
) -> Result<bool, String> {
    let Some(file_path) = app
        .dialog()
        .file()
        .set_title("Export Fountain screenplay")
        .set_file_name(suggested_name)
        .add_filter("Fountain screenplay", &["fountain"])
        .blocking_save_file()
    else {
        return Ok(false);
    };

    let path = file_path.into_path().map_err(|error| error.to_string())?;
    fs::write(&path, contents)
        .map_err(|error| format!("Could not save {}: {error}", path.display()))?;
    remember_file(&state, &path)?;
    Ok(true)
}

#[tauri::command]
async fn import_fountain_file(
    app: tauri::AppHandle,
    state: State<'_, SaveState>,
) -> Result<Option<String>, String> {
    let Some(file_path) = app
        .dialog()
        .file()
        .add_filter("Screenplay files", &["fountain", "txt"])
        .blocking_pick_file()
    else {
        return Ok(None);
    };

    let path = file_path.into_path().map_err(|error| error.to_string())?;
    let contents = fs::read_to_string(&path)
        .map_err(|error| format!("Could not open {}: {error}", path.display()))?;
    remember_file(&state, &path)?;
    Ok(Some(contents))
}

#[tauri::command]
async fn autosave_fountain_file(
    state: State<'_, SaveState>,
    contents: String,
) -> Result<bool, String> {
    let current_file = state
        .current_file
        .lock()
        .map_err(|error| format!("Could not read the screenplay file: {error}"))?
        .clone();
    let Some(path) = current_file else {
        return Ok(false);
    };

    fs::write(&path, contents)
        .map_err(|error| format!("Could not autosave {}: {error}", path.display()))?;
    Ok(true)
}

fn main() {
    // The native shell runs the editor in WebView2 and exposes only the
    // native file operations needed for Fountain save and autosave.
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            save_fountain_file,
            import_fountain_file,
            autosave_fountain_file
        ])
        .setup(|app| {
            let path_record = app.path().app_config_dir()?.join("last-fountain-file");
            let current_file = match fs::read_to_string(&path_record) {
                Ok(path) if !path.trim().is_empty() => Some(PathBuf::from(path)),
                Ok(_) => None,
                Err(error) if error.kind() == ErrorKind::NotFound => None,
                Err(error) => return Err(error.into()),
            };

            app.manage(SaveState {
                current_file: Mutex::new(current_file),
                path_record,
            });
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running the ScreenRite app");
}
