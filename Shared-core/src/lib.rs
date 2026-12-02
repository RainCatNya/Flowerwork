/* lib.rs - Tauri后端 */
use std::path::PathBuf;
use tauri::Manager;

pub mod diary;
pub mod settings;

/* 数据目录 */
fn data_dir(app: &tauri::AppHandle) -> Option<PathBuf> {
    let dir = app.path().app_data_dir().ok()?;
    std::fs::create_dir_all(&dir).ok()?;
    Some(dir)
}
