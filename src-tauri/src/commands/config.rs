use crate::db::Database;
use tauri::State;

#[tauri::command]
pub fn get_config(key: String, db: State<'_, Database>) -> Result<Option<String>, String> {
    let row = db.query_one(
        "SELECT value FROM config WHERE key = ?1",
        &[&key as &dyn rusqlite::ToSql],
    );
    match row {
        Some(row) => Ok(Some(row.get(0).unwrap())),
        None => Ok(None),
    }
}

#[tauri::command]
pub fn set_config(key: String, value: String, db: State<'_, Database>) -> Result<(), String> {
    db.execute(
        "INSERT OR REPLACE INTO config (key, value) VALUES (?1, ?2)",
        &[&key as &dyn rusqlite::ToSql, &value],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}
