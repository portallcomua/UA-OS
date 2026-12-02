use std::{fs, path::{Path, PathBuf}, process::Command};
use serde::Serialize;
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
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
    fs::read_to_string(settings_file())
        .ok()
        .and_then(|content| serde_json::from_str(&content).ok())
        .unwrap_or_else(|| serde_json::json!({}))
}

#[tauri::command]
fn save_settings(settings: serde_json::Value) -> Result<(), String> {
    let mut merged = load_settings();
    if let (Some(existing), Some(incoming)) = (merged.as_object_mut(), settings.as_object()) {
        for (key, value) in incoming { existing.insert(key.clone(), value.clone()); }
    } else {
        merged = settings;
    }
    let content = serde_json::to_string_pretty(&merged).map_err(|e| e.to_string())?;
    fs::write(settings_file(), content).map_err(|e| e.to_string())
}

#[tauri::command]
fn system_language() -> &'static str {
    let locale = sys_locale::get_locale().unwrap_or_else(|| "en-US".to_string());
    if locale.to_lowercase().starts_with("uk") { "uk" } else { "en" }
}

#[tauri::command]
fn get_startup() -> bool {
    Command::new("reg.exe")
        .args(["query", "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Run", "/v", "UAOS"])
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false)
}

#[tauri::command]
fn set_startup(enabled: bool) -> Result<(), String> {
    let executable = std::env::current_exe().map_err(|e| e.to_string())?;
    let key = "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Run";
    let mut command = Command::new("reg.exe");
    if enabled {
        command.args(["add", key, "/v", "UAOS", "/t", "REG_SZ", "/d"])
            .arg(executable.to_string_lossy().to_string()).arg("/f");
    } else {
        command.args(["delete", key, "/v", "UAOS", "/f"]);
    }
    let output = command.output().map_err(|e| e.to_string())?;
    if output.status.success() { Ok(()) }
    else if !enabled { Ok(()) }
    else { Err(String::from_utf8_lossy(&output.stderr).to_string()) }
}

#[tauri::command]
fn create_desktop_shortcut() -> Result<(), String> {
    let executable = std::env::current_exe().map_err(|e| e.to_string())?;
    let desktop = std::env::var_os("USERPROFILE").map(PathBuf::from)
        .ok_or("Cannot locate the Windows user profile")?.join("Desktop");
    fs::create_dir_all(&desktop).map_err(|e| e.to_string())?;
    let shortcut = desktop.join("UA OS.lnk");
    let script = "$s=(New-Object -ComObject WScript.Shell).CreateShortcut($args[0]);$s.TargetPath=$args[1];$s.WorkingDirectory=[IO.Path]::GetDirectoryName($args[1]);$s.Description='UA OS portable workspace';$s.Save()";
    let output = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", script, shortcut.to_string_lossy().as_ref(), executable.to_string_lossy().as_ref()])
        .output().map_err(|e| e.to_string())?;
    if output.status.success() { Ok(()) } else { Err(String::from_utf8_lossy(&output.stderr).to_string()) }
}

#[tauri::command]
fn app_version() -> &'static str { env!("CARGO_PKG_VERSION") }

#[derive(Serialize)]
struct FileEntry {
    name: String,
    path: String,
    is_dir: bool,
    size: u64,
    modified: Option<u64>,
}

#[derive(Serialize)]
struct DirectoryListing {
    path: String,
    parent: Option<String>,
    entries: Vec<FileEntry>,
}

fn home_path() -> PathBuf {
    std::env::var_os("USERPROFILE")
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")))
}

#[tauri::command]
fn home_directory() -> String { home_path().to_string_lossy().to_string() }

#[tauri::command]
fn list_directory(path: Option<String>) -> Result<DirectoryListing, String> {
    let requested = path.map(PathBuf::from).unwrap_or_else(home_path);
    let canonical = requested.canonicalize().map_err(|e| format!("Cannot open folder: {e}"))?;
    if !canonical.is_dir() { return Err("The selected path is not a folder".into()); }
    let mut entries = Vec::new();
    for item in fs::read_dir(&canonical).map_err(|e| format!("Cannot read folder: {e}"))? {
        let item = item.map_err(|e| e.to_string())?;
        let meta = item.metadata().map_err(|e| e.to_string())?;
        let modified = meta.modified().ok()
            .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|duration| duration.as_secs());
        entries.push(FileEntry {
            name: item.file_name().to_string_lossy().to_string(),
            path: item.path().to_string_lossy().to_string(),
            is_dir: meta.is_dir(),
            size: if meta.is_file() { meta.len() } else { 0 },
            modified,
        });
    }
    entries.sort_by(|a, b| b.is_dir.cmp(&a.is_dir).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase())));
    Ok(DirectoryListing {
        path: canonical.to_string_lossy().to_string(),
        parent: canonical.parent().map(|p| p.to_string_lossy().to_string()),
        entries,
    })
}

#[tauri::command]
fn create_directory(parent: String, name: String) -> Result<(), String> {
    let clean = name.trim();
    if clean.is_empty() || clean.chars().any(|ch| matches!(ch, '\\' | '/' | ':')) || clean == "." || clean == ".." {
        return Err("Enter a valid folder name".into());
    }
    let base = PathBuf::from(parent).canonicalize().map_err(|e| e.to_string())?;
    if !base.is_dir() { return Err("The parent path is not a folder".into()); }
    fs::create_dir(base.join(clean)).map_err(|e| e.to_string())
}

fn copy_recursive(source: &Path, target: &Path) -> Result<(), String> {
    if source.is_dir() {
        fs::create_dir_all(target).map_err(|e| e.to_string())?;
        for item in fs::read_dir(source).map_err(|e| e.to_string())? {
            let item = item.map_err(|e| e.to_string())?;
            copy_recursive(&item.path(), &target.join(item.file_name()))?;
        }
    } else {
        if let Some(parent) = target.parent() { fs::create_dir_all(parent).map_err(|e| e.to_string())?; }
        fs::copy(source, target).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
fn copy_path(path: String, destination: String) -> Result<(), String> {
    let source = PathBuf::from(path).canonicalize().map_err(|e| e.to_string())?;
    let dest = PathBuf::from(destination).canonicalize().map_err(|e| e.to_string())?;
    if !dest.is_dir() { return Err("Destination must be an existing folder".into()); }
    if dest.starts_with(&source) { return Err("Cannot copy a folder into itself".into()); }
    let target = dest.join(source.file_name().ok_or("Invalid source name")?);
    if target.exists() { return Err("An item with that name already exists".into()); }
    copy_recursive(&source, &target)
}

#[tauri::command]
fn move_path(path: String, destination: String) -> Result<(), String> {
    let source = PathBuf::from(path).canonicalize().map_err(|e| e.to_string())?;
    let dest = PathBuf::from(destination).canonicalize().map_err(|e| e.to_string())?;
    if !dest.is_dir() { return Err("Destination must be an existing folder".into()); }
    if dest.starts_with(&source) { return Err("Cannot move a folder into itself".into()); }
    let target = dest.join(source.file_name().ok_or("Invalid source name")?);
    if target.exists() { return Err("An item with that name already exists".into()); }
    match fs::rename(&source, &target) {
        Ok(()) => Ok(()),
        Err(_) => { copy_recursive(&source, &target)?; if source.is_dir() { fs::remove_dir_all(source).map_err(|e| e.to_string()) } else { fs::remove_file(source).map_err(|e| e.to_string()) } }
    }
}

#[tauri::command]
fn recycle_path(path: String) -> Result<(), String> {
    let target = PathBuf::from(path).canonicalize().map_err(|e| e.to_string())?;
    trash::delete(target).map_err(|e| e.to_string())
}

#[tauri::command]
fn rename_path(path: String, new_name: String) -> Result<(), String> {
    let source = PathBuf::from(path).canonicalize().map_err(|e| e.to_string())?;
    let name = new_name.trim();
    if name.is_empty() || name == "." || name == ".." || name.chars().any(|c| matches!(c, '\\' | '/' | ':')) {
        return Err("Enter a valid new name".into());
    }
    let target = source.parent().ok_or("Invalid source path")?.join(name);
    if target.exists() { return Err("An item with that name already exists".into()); }
    fs::rename(source, target).map_err(|e| e.to_string())
}

#[tauri::command]
fn open_path(path: String) -> Result<(), String> {
    let target = PathBuf::from(path);
    if !target.exists() { return Err("The selected item no longer exists".into()); }
    Command::new("explorer.exe").arg(target).spawn().map(|_| ()).map_err(|e| e.to_string())
}

#[tauri::command]
fn reveal_path(path: String) -> Result<(), String> {
    let target = PathBuf::from(path);
    if !target.exists() { return Err("The selected item no longer exists".into()); }
    if target.is_file() {
        Command::new("explorer.exe").arg("/select,").arg(target).spawn().map(|_| ()).map_err(|e| e.to_string())
    } else {
        open_path(target.to_string_lossy().to_string())
    }
}


fn set_registry_value(key: &str, name: Option<&str>, value: &str) -> Result<(), String> {
    let mut command = Command::new("reg.exe");
    command.args(["add", key]);
    if let Some(value_name) = name { command.args(["/v", value_name]); } else { command.arg("/ve"); }
    let output = command.args(["/t", "REG_SZ", "/d", value, "/f"]).output().map_err(|e| e.to_string())?;
    if output.status.success() { Ok(()) } else { Err(String::from_utf8_lossy(&output.stderr).to_string()) }
}

#[tauri::command]
fn install_context_menu() -> Result<(), String> {
    let executable = std::env::current_exe().map_err(|e| e.to_string())?;
    let command = format!("\\\"{}\\\" --open \\"%1\\"", executable.to_string_lossy());
    let background_command = format!("\\\"{}\\\" --open \\"%V\\"", executable.to_string_lossy());
    let items = [
        ("HKCU\\Software\\Classes\\*\\shell\\UAOS", "Open in UA OS", command.as_str()),
        ("HKCU\\Software\\Classes\\Directory\\shell\\UAOS", "Open in UA OS", command.as_str()),
        ("HKCU\\Software\\Classes\\Directory\\Background\\shell\\UAOS", "Open in UA OS", background_command.as_str()),
    ];
    for (key, label, launch) in items {
        set_registry_value(key, None, label)?;
        set_registry_value(key, Some("Icon"), &executable.to_string_lossy())?;
        set_registry_value(&format!("{}\\command", key), None, launch)?;
    }
    Ok(())
}

#[tauri::command]
fn remove_context_menu() -> Result<(), String> {
    for key in [
        "HKCU\\Software\\Classes\\*\\shell\\UAOS",
        "HKCU\\Software\\Classes\\Directory\\shell\\UAOS",
        "HKCU\\Software\\Classes\\Directory\\Background\\shell\\UAOS",
    ] {
        let _ = Command::new("reg.exe").args(["delete", key, "/f"]).output();
    }
    Ok(())
}

#[tauri::command]
fn get_open_argument() -> Option<String> {
    let mut args = std::env::args().skip(1);
    while let Some(argument) = args.next() {
        if argument == "--open" { return args.next(); }
    }
    None
}

#[tauri::command]
fn switch_to_windows(app: tauri::AppHandle) -> Result<(), String> {
    let window = app.get_webview_window("main").ok_or_else(|| "UA OS window was not found".to_string())?;
    window.hide().map_err(|e| format!("Cannot switch to Windows: {e}"))
}

#[tauri::command]
fn launch_program(path: String) -> Result<(), String> {
    let target = PathBuf::from(path);
    if !target.is_file() { return Err("The selected executable does not exist".into()); }
    if target.extension().and_then(|v| v.to_str()).map(|v| v.eq_ignore_ascii_case("exe")) != Some(true) {
        return Err("Only Windows .exe programs can be launched".into());
    }
    Command::new(target).spawn().map(|_| ()).map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            app_version, system_language, load_settings, save_settings, get_startup, set_startup, create_desktop_shortcut, install_context_menu, remove_context_menu, get_open_argument,
            home_directory, list_directory, create_directory, copy_path, move_path, rename_path, recycle_path, open_path, reveal_path, launch_program, switch_to_windows
        ])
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
            let mut rgba = Vec::with_capacity(32 * 32 * 4);
            for _ in 0..(32 * 32) { rgba.extend_from_slice(&[32, 151, 96, 255]); }
            let tray_image = tauri::image::Image::new_owned(rgba, 32, 32);
            TrayIconBuilder::new()
                .icon(tray_image)
                .menu(&menu)
                .tooltip("UA OS")
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event {
                        let app = tray.app_handle();
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                    }
                })
                .on_menu_event(|app, event| match event.id().as_ref() {
                    "open" => if let Some(window) = app.get_webview_window("main") {
                        let _ = window.show(); let _ = window.set_focus();
                    },
                    "hide" => if let Some(window) = app.get_webview_window("main") { let _ = window.hide(); },
                    "quit" => app.exit(0),
                    _ => {}
                })
                .build(app)?;
            let marker = settings_file().parent().unwrap_or_else(|| Path::new(".")).join("first-run-shortcut-created");
            if !marker.exists() {
                if create_desktop_shortcut().is_ok() {
                    let _ = fs::write(marker, b"created");
                }
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running UA OS");
}
