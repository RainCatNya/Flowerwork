/* lib.rs 后端脚本 */

/*　设置 */
#[tauri::command]
fn get_settings(app: tauri::AppHandle) -> flowerwork_core::settings::Settings {
    flowerwork_core::settings::load(&app)
}
#[tauri::command]
fn set_settings(
    app: tauri::AppHandle,
    settings: flowerwork_core::settings::Settings,
) -> Result<(), String> {
    flowerwork_core::settings::save(&app, &settings)
}

/* 日记 */
#[tauri::command]
fn get_diary(app: tauri::AppHandle) -> Vec<flowerwork_core::diary::DiaryEntry> {
    flowerwork_core::diary::load(&app)
}
#[tauri::command]
fn set_diary(
    app: tauri::AppHandle,
    entries: Vec<flowerwork_core::diary::DiaryEntry>,
) -> Result<(), String> {
    flowerwork_core::diary::save(&app, &entries)
}

/* 注册 */
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            get_settings,
            set_settings,
            get_diary,
            set_diary
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
