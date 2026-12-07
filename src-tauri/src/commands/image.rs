use crate::db::Database;
use crate::models::{MediaItem, DedupResult};
use crate::engine;
use tauri::State;

#[tauri::command]
pub fn get_image_list(
    offset: Option<i64>,
    limit: Option<i64>,
    db: State<'_, Database>,
) -> Result<Vec<MediaItem>, String> {
    let offset = offset.unwrap_or(0);
    let limit = limit.unwrap_or(50).min(200);
    db.query_map(
        "SELECT * FROM media_items WHERE media_type = 'image' ORDER BY created_at DESC LIMIT ?1 OFFSET ?2",
        &[&limit as &dyn rusqlite::ToSql, &offset],
        |r| {
            MediaItem {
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
            }
        },
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_image_detail(id: i64, db: State<'_, Database>) -> Result<Option<MediaItem>, String> {
    Ok(db.query_one(
        "SELECT * FROM media_items WHERE id = ?1 AND media_type = 'image'",
        &[&id as &dyn rusqlite::ToSql],
        |r| {
            MediaItem {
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
            }
        },
    ))
}

#[tauri::command]
pub async fn dedup_images(db: State<'_, Database>, app: tauri::AppHandle) -> Result<DedupResult, String> {
    let rows = db
        .query_map(
            "SELECT id, file_path FROM media_items WHERE media_type = 'image' ORDER BY created_at DESC",
            &[],
            |r| {
                let id: i64 = r.get(0).unwrap();
                let path: String = r.get(1).unwrap();
                (id, path)
            },
        )
        .map_err(|e| e.to_string())?;

    let mut items: Vec<(i64, std::path::PathBuf)> = Vec::new();
    for (id, path) in rows {
        items.push((id, std::path::PathBuf::from(path)));
    }

    // 使用感知哈希去重
    let duplicates = engine::image::dedup_by_phash(&items, &app).await;

    Ok(DedupResult {
        duplicates_found: duplicates.len(),
        duplicates,
    })
}

#[tauri::command]
pub fn import_image(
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
            .unwrap_or("未命名图片")
            .to_string()
    });

    // 生成缩略图
    let thumbnail_path = engine::image::generate_thumbnail(path).ok();

    let hash = crate::utils::file_hash(path);

    db.execute(
        "INSERT INTO media_items (title, file_path, media_type, file_size, hash, thumbnail_path)
         VALUES (?1, ?2, 'image', ?3, ?4, ?5)",
        &[
            &title as &dyn rusqlite::ToSql,
            &file_path,
            &file_size,
            &hash,
            &thumbnail_path.map(|p| p.to_string_lossy().to_string()),
        ],
    )
    .map_err(|e| e.to_string())?;

    Ok(db.last_insert_rowid())
}

#[tauri::command]
pub async fn export_image(
    media_id: i64,
    output_path: String,
    db: State<'_, Database>,
) -> Result<String, String> {
    let src_path: String = db
        .query_one(
            "SELECT file_path FROM media_items WHERE id = ?1 AND media_type = 'image'",
            &[&media_id as &dyn rusqlite::ToSql],
            |r| r.get::<_, String>(0).unwrap(),
        )
        .ok_or_else(|| "图片不存在".to_string())?;

    std::fs::copy(&src_path, &output_path)
        .map_err(|e| format!("导出失败: {}", e))?;

    Ok(output_path)
}
