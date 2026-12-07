use crate::db::Database;
use crate::models::MediaItem;
use tauri::State;

#[tauri::command]
pub fn get_music_list(
    offset: Option<i64>,
    limit: Option<i64>,
    db: State<'_, Database>,
) -> Result<Vec<MediaItem>, String> {
    let offset = offset.unwrap_or(0);
    let limit = limit.unwrap_or(50).min(200);
    let rows = db
        .query(
            "SELECT * FROM media_items WHERE media_type = 'audio' ORDER BY created_at DESC LIMIT ?1 OFFSET ?2",
            &[&limit as &dyn rusqlite::ToSql, &offset],
        )
        .map_err(|e| e.to_string())?;

    use rusqlite::Row;
    Ok(rows.into_iter().map(|r| MediaItem {
        id: Some(r.get(0).unwrap()),
        title: r.get(1).unwrap(),
        file_path: r.get(2).unwrap(),
        media_type: r.get(3).unwrap(),
        file_size: r.get(4).unwrap(),
        duration: r.get(5).unwrap(),
        resolution: r.get(6).unwrap(),
        codec: r.get(7).unwrap(),
        bitrate: r.get(8).unwrap(),
        description: r.get(9).unwrap(),
        rating: r.get(10).unwrap(),
        year: r.get(11).unwrap(),
        season: r.get(12).unwrap(),
        episode: r.get(13).unwrap(),
        artist_id: r.get(14).unwrap(),
        tag_ids: r.get(15).unwrap(),
        cover_path: r.get(16).unwrap(),
        thumbnail_path: r.get(17).unwrap(),
        hash: r.get(18).unwrap(),
        created_at: r.get(19).unwrap(),
        updated_at: r.get(20).unwrap(),
    }).collect())
}

#[tauri::command]
pub fn get_music_detail(id: i64, db: State<'_, Database>) -> Result<Option<MediaItem>, String> {
    let row = db.query_one(
        "SELECT * FROM media_items WHERE id = ?1 AND media_type = 'audio'",
        &[&id as &dyn rusqlite::ToSql],
    );
    match row {
        Some(row) => {
            use rusqlite::Row;
            Ok(Some(MediaItem {
                id: Some(row.get(0).unwrap()),
                title: row.get(1).unwrap(),
                file_path: row.get(2).unwrap(),
                media_type: row.get(3).unwrap(),
                file_size: row.get(4).unwrap(),
                duration: row.get(5).unwrap(),
                resolution: row.get(6).unwrap(),
                codec: row.get(7).unwrap(),
                bitrate: row.get(8).unwrap(),
                description: row.get(9).unwrap(),
                rating: row.get(10).unwrap(),
                year: row.get(11).unwrap(),
                season: row.get(12).unwrap(),
                episode: row.get(13).unwrap(),
                artist_id: row.get(14).unwrap(),
                tag_ids: row.get(15).unwrap(),
                cover_path: row.get(16).unwrap(),
                thumbnail_path: row.get(17).unwrap(),
                hash: row.get(18).unwrap(),
                created_at: row.get(19).unwrap(),
                updated_at: row.get(20).unwrap(),
            }))
        }
        None => Ok(None),
    }
}

#[tauri::command]
pub fn import_music(
    file_path: String,
    title: Option<String>,
    db: State<'_, Database>,
) -> Result<i64, String> {
    let path = std::path::Path::new(&file_path);
    if !path.exists() {
        return Err(format!("文件不存在: {}", file_path));
    }

    let file_size = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    let title = title.unwrap_or_else(|| {
        path.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("未命名音乐")
            .to_string()
    });

    let hash = crate::utils::file_hash(path);

    db.execute(
        "INSERT INTO media_items (title, file_path, media_type, file_size, hash)
         VALUES (?1, ?2, 'audio', ?3, ?4)",
        &[
            &title as &dyn rusqlite::ToSql,
            &file_path,
            &file_size,
            &hash,
        ],
    )
    .map_err(|e| e.to_string())?;

    Ok(db.conn.last_insert_rowid())
}
