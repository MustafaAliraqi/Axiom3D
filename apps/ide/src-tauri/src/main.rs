#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::{fs, path::{Path, PathBuf}};
use tauri::{AppHandle, Manager};

fn project_path(app: &AppHandle, name: &str) -> Result<PathBuf, String> {
    let path = Path::new(name);
    let valid = path.components().count() == 1
        && path.file_name().and_then(|v| v.to_str()) == Some(name)
        && name.ends_with(".axiom.json")
        && name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'));
    if !valid {
        return Err("Project name must be a simple .axiom.json filename.".into());
    }
    let root = app.path().app_data_dir().map_err(|e| e.to_string())?.join("projects");
    fs::create_dir_all(&root).map_err(|e| e.to_string())?;
    Ok(root.join(name))
}

#[tauri::command]
fn save_scene(app: AppHandle, name: String, scene: serde_json::Value) -> Result<String, String> {
    let target = project_path(&app, &name)?;
    let bytes = serde_json::to_vec_pretty(&scene).map_err(|e| e.to_string())?;
    let temporary = target.with_extension("axiom.json.tmp");
    fs::write(&temporary, bytes).map_err(|e| e.to_string())?;
    if target.exists() {
        fs::remove_file(&target).map_err(|e| e.to_string())?;
    }
    fs::rename(&temporary, &target).map_err(|e| e.to_string())?;
    Ok(target.to_string_lossy().into_owned())
}

#[tauri::command]
fn load_scene(app: AppHandle, name: String) -> Result<serde_json::Value, String> {
    let target = project_path(&app, &name)?;
    let bytes = fs::read(target).map_err(|e| e.to_string())?;
    serde_json::from_slice(&bytes).map_err(|e| e.to_string())
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![save_scene, load_scene])
        .run(tauri::generate_context!())
        .expect("failed to launch Axiom3D desktop shell");
}
