use crate::db::Database;
use crate::models::Artist;
use tauri::State;

#[tauri::command]
pub fn get_artist_list(
    offset: Option<i64>,
    limit: Option<i64>,
    db: State<'_, Database>,
) -> Result<Vec<Artist>, String> {
    let offset = offset.unwrap_or(0);
    let limit = limit.unwrap_or(50).min(200);
    db.query_map(
        "SELECT * FROM artists ORDER BY name ASC LIMIT ?1 OFFSET ?2",
        &[&limit as &dyn rusqlite::ToSql, &offset],
        |r| {
            Artist {
                id: Some(r.get(0).unwrap()),
                name: r.get(1).unwrap(),
                avatar: r.get(2).unwrap(),
                bio: r.get(3).unwrap(),
                created_at: r.get(4).unwrap(),
            }
        },
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_artist_detail(id: i64, db: State<'_, Database>) -> Result<Option<Artist>, String> {
    Ok(db.query_one(
        "SELECT * FROM artists WHERE id = ?1",
        &[&id as &dyn rusqlite::ToSql],
        |r| {
            Artist {
                id: Some(r.get(0).unwrap()),
                name: r.get(1).unwrap(),
                avatar: r.get(2).unwrap(),
                bio: r.get(3).unwrap(),
                created_at: r.get(4).unwrap(),
            }
        },
    ))
}

// Gallery commands are in gallery.rs
