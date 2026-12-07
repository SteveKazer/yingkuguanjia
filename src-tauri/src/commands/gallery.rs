use crate::db::Database;
use crate::models::Gallery;
use tauri::State;

#[tauri::command]
pub fn get_gallery_list(
    offset: Option<i64>,
    limit: Option<i64>,
    db: State<'_, Database>,
) -> Result<Vec<Gallery>, String> {
    let offset = offset.unwrap_or(0);
    let limit = limit.unwrap_or(50).min(200);
    db.query_map(
        "SELECT * FROM galleries ORDER BY created_at DESC LIMIT ?1 OFFSET ?2",
        &[&limit as &dyn rusqlite::ToSql, &offset],
        |r| {
            Gallery {
                id: Some(r.get(0).unwrap()),
                title: r.get(1).unwrap(),
                description: r.get(2).unwrap(),
                cover_path: r.get(3).unwrap(),
                created_at: r.get(4).unwrap(),
            }
        },
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_gallery_detail(id: i64, db: State<'_, Database>) -> Result<Option<Gallery>, String> {
    Ok(db.query_one(
        "SELECT * FROM galleries WHERE id = ?1",
        &[&id as &dyn rusqlite::ToSql],
        |r| {
            Gallery {
                id: Some(r.get(0).unwrap()),
                title: r.get(1).unwrap(),
                description: r.get(2).unwrap(),
                cover_path: r.get(3).unwrap(),
                created_at: r.get(4).unwrap(),
            }
        },
    ))
}
