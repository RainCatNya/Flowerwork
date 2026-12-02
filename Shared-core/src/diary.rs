/* diary.rs 日记后端脚本 */
use crate::data_dir;
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};

/* 日记条目 */
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiaryEntry {
    pub timestamp: i64,
    pub info: String, /* 标题行 */
    pub text: String,
}

/* 日记文件路径 */
fn diary_path(app: &tauri::AppHandle) -> Option<PathBuf> {
    Some(data_dir(app)?.join("diary-data.json"))
}

/* 读日记, 越往下时间越早 */
pub fn load(app: &tauri::AppHandle) -> Vec<DiaryEntry> {
    let Some(path) = diary_path(app) else {
        return Vec::new();
    };

    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(_) => {
            /* 若不存在则新建空文件 */
            let _ = fs::write(&path, "[]");
            String::from("[]")
        }
    };

    let mut entries: Vec<DiaryEntry> = serde_json::from_str(&text).unwrap_or_default();
    entries.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));
    entries
}

/* 写入 */
pub fn save(app: &tauri::AppHandle, entries: &[DiaryEntry]) -> Result<(), String> {
    let path = diary_path(app).ok_or("找不到数据目录")?;
    let text = serde_json::to_string_pretty(entries).map_err(|e| e.to_string())?;
    fs::write(path, text).map_err(|e| e.to_string())
}
