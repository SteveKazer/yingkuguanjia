use crate::db::Database;
use tauri::State;

#[tauri::command]
pub fn check_license(db: State<'_, Database>) -> Result<bool, String> {
    let count: i64 = db
        .query_one(
            "SELECT COUNT(*) FROM licenses WHERE expires_at IS NULL OR expires_at > datetime('now')",
            &[],
            |r| r.get::<_, i64>(0).unwrap(),
        )
        .unwrap_or(0);
    Ok(count > 0)
}

#[tauri::command]
pub fn activate_license(license_key: String, db: State<'_, Database>) -> Result<bool, String> {
    // 简化版许可证验证
    // 实际应用中应包含更复杂的验证逻辑
    if license_key.len() < 16 {
        return Err("许可证密钥无效".to_string());
    }

    // 验证密钥格式 (示例: XXXX-XXXX-XXXX-XXXX)
    let parts: Vec<&str> = license_key.split('-').collect();
    if parts.len() != 4 {
        return Err("许可证密钥格式错误".to_string());
    }

    // 验证通过，保存许可证
    db.execute(
        "INSERT INTO licenses (license_key) VALUES (?1)",
        &[&license_key as &dyn rusqlite::ToSql],
    )
    .map_err(|e| e.to_string())?;

    Ok(true)
}
