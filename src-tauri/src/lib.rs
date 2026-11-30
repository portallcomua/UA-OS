use std::{fs, path::PathBuf};

use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    Manager,
};


fn settings_file() -> PathBuf {
    let portable_dir = std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(|parent| parent.join("data")));

    if let Some(directory) = portable_dir {
        if fs::create_dir_all(&directory).is_ok() {
            return directory.join("settings.json");
        }
    }

    let fallback = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("UAOS");
    let _ = fs::create_dir_all(&fallback);
    fallback.join("settings.json")
}

#[tauri::command]
fn load_settings() -> serde_json::Value {
    let path = settings_file();
    fs::read_to_string(path)
        .ok()
        .and_then(|content| serde_json::from_str(&content).ok())
        .unwrap_or_else(|| serde_json::json!({}))
}

#[tauri::command]
fn save_settings(settings: serde_json::Value) -> Result<(), String> {
    let path = settings_file();
    let content = serde_json::to_string_pretty(&settings)
        .map_err(|error| error.to_string())?;
    fs::write(path, content).map_err(|error| error.to_string())
}

#[tauri::command]
fn system_language() -> &'static str {
    let locale = sys_locale::get_locale().unwrap_or_else(|| "en-US".to_string());
    if locale.to_lowercase().starts_with("uk") { "uk" } else { "en" }
}

#[tauri::command]
fn app_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![app_version, system_language, load_settings, save_settings])
        .setup(|app| {
            let locale = sys_locale::get_locale().unwrap_or_else(|| "en-US".to_string());
            let ukrainian = locale.to_lowercase().starts_with("uk");

            let (open_label, hide_label, quit_label) = if ukrainian {
                ("Відкрити UA OS", "Перейти до Windows", "Закрити UA OS")
            } else {
                ("Open UA OS", "Switch to Windows", "Exit UA OS")
            };

            let open = MenuItem::with_id(app, "open", open_label, true, None::<&str>)?;
            let hide = MenuItem::with_id(app, "hide", hide_label, true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", quit_label, true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&open, &hide, &quit])?;

            // Simple generated green tray glyph keeps the starter independent
            // from external icon files. A branded multi-resolution icon is
            // added with the visual identity package.
            let mut rgba = Vec::with_capacity(32 * 32 * 4);
            for _ in 0..(32 * 32) {
                rgba.extend_from_slice(&[32, 151, 96, 255]);
            }
            let tray_image = tauri::image::Image::new_owned(32, 32, rgba);

            TrayIconBuilder::new()
                .icon(tray_image)
                .menu(&menu)
                .tooltip("UA OS")
                .on_menu_event(|app, event| {
                    match event.id().as_ref() {
                        "open" => {
                            if let Some(window) = app.get_webview_window("main") {
                                let _ = window.show();
                                let _ = window.set_focus();
                            }
                        }
                        "hide" => {
                            if let Some(window) = app.get_webview_window("main") {
                                let _ = window.hide();
                            }
                        }
                        "quit" => app.exit(0),
                        _ => {}
                    }
                })
                .build(app)?;

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running UA OS");
}
