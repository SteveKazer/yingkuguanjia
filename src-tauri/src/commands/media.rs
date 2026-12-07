use crate::db::Database;
use crate::models::{MediaItem, MediaStats, ScanResult};
use crate::scanner;
use tauri::State;

#[tauri::command]
pub fn scan_media_library(
    paths: Vec<String>,
    db: State<'_, Database>,
    app: tauri::AppHandle,
) -> Result<ScanResult, String> {
    let mut result = ScanResult {
        scanned: 0,
        imported: 0,
        skipped: 0,
        errors: Vec::new(),
    };

    for path_str in paths {
        let path = std::path::Path::new(&path_str);
        if !path.exists() {
            result.errors.push(format!("路径不存在: {}", path_str));
            continue;
        }

        match scanner::scan_directory(path) {
            Ok(items) => {
                result.scanned += items.len();
                for item in items {
                    match insert_media(&db, &item) {
                        Ok(_) => result.imported += 1,
                        Err(e) => {
                            result.skipped += 1;
                            result.errors.push(format!("导入 {}: {}", item.title, e));
                        }
                    }
                }
            }
            Err(e) => result.errors.push(format!("扫描 {}: {}", path_str, e)),
        }
    }

    // 通知前端刷新
    use tauri::Emitter;
    let _ = app.emit("media-scanned", &result);

    Ok(result)
}

fn insert_media(db: &Database, item: &MediaItem) -> Result<(), String> {
    db.execute(
        "INSERT INTO media_items (title, file_path, media_type, file_size, duration, resolution, codec, bitrate, description, rating, year, season, episode, artist_id, tag_ids, cover_path, thumbnail_path, hash)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18)",
        &[
            &item.title as &dyn rusqlite::ToSql,
            &item.file_path,
            &item.media_type,
            &item.file_size,
            &item.duration,
            &item.resolution,
            &item.codec,
            &item.bitrate,
            &item.description,
            &item.rating,
            &item.year,
            &item.season,
            &item.episode,
            &item.artist_id,
            &item.tag_ids,
            &item.cover_path,
            &item.thumbnail_path,
            &item.hash,
        ],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn get_media_list(
    media_type: Option<String>,
    offset: Option<i64>,
    limit: Option<i64>,
    db: State<'_, Database>,
) -> Result<Vec<MediaItem>, String> {
    let offset = offset.unwrap_or(0);
    let limit = limit.unwrap_or(50).min(200);

    let rows = if let Some(mt) = media_type {
        db.query_map(
            "SELECT * FROM media_items WHERE media_type = ?1 ORDER BY created_at DESC LIMIT ?2 OFFSET ?3",
            &[&mt as &dyn rusqlite::ToSql, &limit, &offset],
            |r| row_to_media_item(r),
        )
        .map_err(|e| e.to_string())?
    } else {
        db.query_map(
            "SELECT * FROM media_items ORDER BY created_at DESC LIMIT ?1 OFFSET ?2",
            &[&limit, &offset],
            |r| row_to_media_item(r),
        )
        .map_err(|e| e.to_string())?
    };

    Ok(rows)
}

#[tauri::command]
pub fn get_media_detail(id: i64, db: State<'_, Database>) -> Result<Option<MediaItem>, String> {
    Ok(db.query_one(
        "SELECT * FROM media_items WHERE id = ?1",
        &[&id as &dyn rusqlite::ToSql],
        |r| row_to_media_item(r),
    ))
}

#[tauri::command]
pub fn delete_media(id: i64, db: State<'_, Database>) -> Result<(), String> {
    db.execute("DELETE FROM media_items WHERE id = ?1", &[&id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn move_media(id: i64, new_path: String, db: State<'_, Database>) -> Result<(), String> {
    db.execute(
        "UPDATE media_items SET file_path = ?1, updated_at = datetime('now') WHERE id = ?2",
        &[&new_path as &dyn rusqlite::ToSql, &id],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn search_media(query: String, db: State<'_, Database>) -> Result<Vec<MediaItem>, String> {
    let like = format!("%{}%", query);
    db.query_map(
        "SELECT * FROM media_items WHERE title LIKE ?1 OR description LIKE ?1 ORDER BY created_at DESC",
        &[&like as &dyn rusqlite::ToSql],
        |r| row_to_media_item(r),
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_media_stats(db: State<'_, Database>) -> Result<MediaStats, String> {
    let total: i64 = db
        .query_one("SELECT COUNT(*) FROM media_items", &[], |r| {
            r.get::<_, i64>(0).unwrap()
        })
        .unwrap_or(0);

    let total_size: i64 = db
        .query_one(
            "SELECT COALESCE(SUM(file_size), 0) FROM media_items",
            &[],
            |r| r.get::<_, i64>(0).unwrap(),
        )
        .unwrap_or(0);

    let mut by_type = std::collections::HashMap::new();
    let rows = db
        .query_map(
            "SELECT media_type, COUNT(*) FROM media_items GROUP BY media_type",
            &[],
            |r| {
                let mt: String = r.get(0).unwrap();
                let count: i64 = r.get(1).unwrap();
                (mt, count as usize)
            },
        )
        .map_err(|e| e.to_string())?;

    for (mt, count) in rows {
        by_type.insert(mt, count);
    }

    Ok(MediaStats {
        total: total as usize,
        by_type,
        total_size,
    })
}

fn row_to_media_item(row: &rusqlite::Row) -> MediaItem {
    MediaItem {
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
    }
}
