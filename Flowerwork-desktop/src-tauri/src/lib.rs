/* lib.rs 后端脚本 */
use tauri::{WebviewUrl, WebviewWindowBuilder};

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

/* 窗口阴影 */
#[cfg(windows)]
fn remove_border(window: &tauri::WebviewWindow) {
    use windows_sys::Win32::Graphics::Dwm::{
        DwmSetWindowAttribute, DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE,
    };

    let Ok(hwnd) = window.hwnd() else {
        return;
    };

    let color = DWMWA_COLOR_NONE;
    unsafe {
        DwmSetWindowAttribute(
            hwnd.0 as *mut core::ffi::c_void,
            DWMWA_BORDER_COLOR as u32,
            &color as *const _ as *const core::ffi::c_void,
            std::mem::size_of_val(&color) as u32,
        );
    }
}

/* 注册 */
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_fs::init())
        .invoke_handler(tauri::generate_handler![
            get_settings,
            set_settings,
            get_diary,
            set_diary
        ])
        .setup(|app| {
            let window = WebviewWindowBuilder::new(app, "main", WebviewUrl::default())
                .title("Flowerwork")
                .inner_size(1024.0, 720.0)
                .min_inner_size(640.0, 480.0)
                .decorations(false)
                .transparent(true)
                .shadow(false) // 阴影由 CSS 画
                .build()?;

            #[cfg(windows)]
            remove_border(&window);

            let _ = &window;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
