use crate::db::Database;
use crate::models::HistoryItem;
use tauri::State;

#[tauri::command]
pub fn get_history(user_id: i64, limit: Option<i64>, db: State<'_, Database>) -> Result<Vec<HistoryItem>, String> {
    let limit = limit.unwrap_or(100).min(500);
    let rows = db
        .query(
            "SELECT * FROM history WHERE user_id = ?1 ORDER BY created_at DESC LIMIT ?2",
            &[&user_id as &dyn rusqlite::ToSql, &limit],
        )
        .map_err(|e| e.to_string())?;

    use rusqlite::Row;
    Ok(rows.into_iter().map(|r| HistoryItem {
        id: Some(r.get(0).unwrap()),
        user_id: r.get(1).unwrap(),
        media_id: r.get(2).unwrap(),
        action: r.get(3).unwrap(),
        created_at: r.get(4).unwrap(),
    }).collect())
}

#[tauri::command]
pub fn add_history(user_id: i64, media_id: i64, action: String, db: State<'_, Database>) -> Result<(), String> {
    db.execute(
        "INSERT INTO history (user_id, media_id, action) VALUES (?1, ?2, ?3)",
        &[
            &user_id as &dyn rusqlite::ToSql,
            &media_id,
            &action,
        ],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn clear_history(user_id: i64, db: State<'_, Database>) -> Result<(), String> {
    db.execute(
        "DELETE FROM history WHERE user_id = ?1",
        &[&user_id as &dyn rusqlite::ToSql],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}
