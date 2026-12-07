use crate::db::Database;
use crate::models::Tag;
use tauri::State;

#[tauri::command]
pub fn get_all_tags(db: State<'_, Database>) -> Result<Vec<Tag>, String> {
    db.query_map(
        "SELECT * FROM tags ORDER BY name ASC",
        &[],
        |r| {
            Tag {
                id: Some(r.get(0).unwrap()),
                name: r.get(1).unwrap(),
                color: r.get(2).unwrap(),
                parent_id: r.get(3).unwrap(),
                created_at: r.get(4).unwrap(),
            }
        },
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn create_tag(name: String, color: Option<String>, parent_id: Option<i64>, db: State<'_, Database>) -> Result<i64, String> {
    db.execute(
        "INSERT INTO tags (name, color, parent_id) VALUES (?1, ?2, ?3)",
        &[
            &name as &dyn rusqlite::ToSql,
            &color,
            &parent_id,
        ],
    )
    .map_err(|e| e.to_string())?;

    Ok(db.last_insert_rowid())
}

#[tauri::command]
pub fn delete_tag(id: i64, db: State<'_, Database>) -> Result<(), String> {
    db.execute("DELETE FROM tags WHERE id = ?1", &[&id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn assign_tag(media_id: i64, tag_id: i64, db: State<'_, Database>) -> Result<(), String> {
    // 获取现有标签
    let existing: Option<String> = db
        .query_one(
            "SELECT tag_ids FROM media_items WHERE id = ?1",
            &[&media_id as &dyn rusqlite::ToSql],
            |r| r.get::<_, Option<String>>(0).unwrap(),
        )
        .ok_or_else(|| "媒体项不存在".to_string())?;

    let mut tag_ids: Vec<String> = existing
        .unwrap_or_default()
        .split(',')
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .collect();

    let tag_id_str = tag_id.to_string();
    if !tag_ids.contains(&tag_id_str) {
        tag_ids.push(tag_id_str);
    }

    let new_tag_ids = tag_ids.join(",");
    db.execute(
        "UPDATE media_items SET tag_ids = ?1, updated_at = datetime('now') WHERE id = ?2",
        &[&new_tag_ids as &dyn rusqlite::ToSql, &media_id],
    )
    .map_err(|e| e.to_string())?;

    Ok(())
}

#[tauri::command]
pub fn remove_tag(media_id: i64, tag_id: i64, db: State<'_, Database>) -> Result<(), String> {
    let existing: Option<String> = db
        .query_one(
            "SELECT tag_ids FROM media_items WHERE id = ?1",
            &[&media_id as &dyn rusqlite::ToSql],
            |r| r.get::<_, Option<String>>(0).unwrap(),
        )
        .ok_or_else(|| "媒体项不存在".to_string())?;

    let tag_id_str = tag_id.to_string();
    let tag_ids: Vec<String> = existing
        .unwrap_or_default()
        .split(',')
        .filter(|s| !s.is_empty() && s != &tag_id_str)
        .map(|s| s.to_string())
        .collect();

    let new_tag_ids = tag_ids.join(",");
    db.execute(
        "UPDATE media_items SET tag_ids = ?1, updated_at = datetime('now') WHERE id = ?2",
        &[&new_tag_ids as &dyn rusqlite::ToSql, &media_id],
    )
    .map_err(|e| e.to_string())?;

    Ok(())
}
