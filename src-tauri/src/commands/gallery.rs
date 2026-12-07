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
    let rows = db
        .query(
            "SELECT * FROM galleries ORDER BY created_at DESC LIMIT ?1 OFFSET ?2",
            &[&limit as &dyn rusqlite::ToSql, &offset],
        )
        .map_err(|e| e.to_string())?;

    use rusqlite::Row;
    Ok(rows.into_iter().map(|r| Gallery {
        id: Some(r.get(0).unwrap()),
        title: r.get(1).unwrap(),
        description: r.get(2).unwrap(),
        cover_path: r.get(3).unwrap(),
        created_at: r.get(4).unwrap(),
    }).collect())
}

#[tauri::command]
pub fn get_gallery_detail(id: i64, db: State<'_, Database>) -> Result<Option<Gallery>, String> {
    let row = db.query_one(
        "SELECT * FROM galleries WHERE id = ?1",
        &[&id as &dyn rusqlite::ToSql],
    );
    match row {
        Some(row) => {
            use rusqlite::Row;
            Ok(Some(Gallery {
                id: Some(row.get(0).unwrap()),
                title: row.get(1).unwrap(),
                description: row.get(2).unwrap(),
                cover_path: row.get(3).unwrap(),
                created_at: row.get(4).unwrap(),
            }))
        }
        None => Ok(None),
    }
}
