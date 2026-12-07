use crate::db::Database;
use crate::models::Favorite;
use tauri::State;

#[tauri::command]
pub fn get_favorites(user_id: i64, db: State<'_, Database>) -> Result<Vec<Favorite>, String> {
    db.query_map(
        "SELECT * FROM favorites WHERE user_id = ?1 ORDER BY created_at DESC",
        &[&user_id as &dyn rusqlite::ToSql],
        |r| {
            Favorite {
                id: Some(r.get(0).unwrap()),
                user_id: r.get(1).unwrap(),
                media_id: r.get(2).unwrap(),
                created_at: r.get(3).unwrap(),
            }
        },
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn add_favorite(user_id: i64, media_id: i64, db: State<'_, Database>) -> Result<(), String> {
    db.execute(
        "INSERT OR IGNORE INTO favorites (user_id, media_id) VALUES (?1, ?2)",
        &[&user_id as &dyn rusqlite::ToSql, &media_id],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn remove_favorite(user_id: i64, media_id: i64, db: State<'_, Database>) -> Result<(), String> {
    db.execute(
        "DELETE FROM favorites WHERE user_id = ?1 AND media_id = ?2",
        &[&user_id as &dyn rusqlite::ToSql, &media_id],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}
