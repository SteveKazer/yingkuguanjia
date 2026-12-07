use tauri::State;

#[tauri::command]
pub fn open_file(path: String, app: tauri::AppHandle) -> Result<(), String> {
    app.shell()
        .open(path, None)
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn open_folder(path: String, app: tauri::AppHandle) -> Result<(), String> {
    // 打开文件所在目录
    let dir = std::path::Path::new(&path)
        .parent()
        .unwrap_or(std::path::Path::new("."))
        .to_string_lossy()
        .to_string();

    app.shell()
        .open(dir, None)
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn get_app_version(app: tauri::AppHandle) -> Result<String, String> {
    let version = app.package_info().version.to_string();
    Ok(version)
}

#[tauri::command]
pub async fn check_update(app: tauri::AppHandle) -> Result<bool, String> {
    use tauri_plugin_updater::UpdaterExt;
    match app.updater() {
        Ok(updater) => {
            match updater.check().await {
                Ok(Some(_update)) => Ok(true),
                Ok(None) => Ok(false),
                Err(e) => Err(format!("检查更新失败: {}", e)),
            }
        }
        Err(e) => Err(format!("初始化更新器失败: {}", e)),
    }
}
