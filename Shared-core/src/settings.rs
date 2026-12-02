/* 设置 */

use crate::data_dir;
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};

/* 设置项, 字段与前端 Settings 对应 */
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {}

/* 配置文件路径 */
fn settings_path(app: &tauri::AppHandle) -> Option<PathBuf> {
    Some(data_dir(app)?.join("settings.json"))
}

/* 读设置, 缺失或格式错误时用默认值 */
pub fn load(app: &tauri::AppHandle) -> Settings {
    settings_path(app)
        .and_then(|path| fs::read_to_string(path).ok())
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

/* 写设置 */
pub fn save(app: &tauri::AppHandle, settings: &Settings) -> Result<(), String> {
    let path = settings_path(app).ok_or("找不到数据目录")?;
    let text = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    fs::write(path, text).map_err(|e| e.to_string())
}
