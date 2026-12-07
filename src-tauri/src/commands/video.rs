use std::path::PathBuf;

use crate::db::Database;
use crate::models::{MediaItem, TranscodeRequest, TranscodeResult, DedupResult};
use crate::engine;
use tauri::State;

#[tauri::command]
pub fn get_video_list(
    offset: Option<i64>,
    limit: Option<i64>,
    db: State<'_, Database>,
) -> Result<Vec<MediaItem>, String> {
    let offset = offset.unwrap_or(0);
    let limit = limit.unwrap_or(50).min(200);
    db.query_map(
        "SELECT * FROM media_items WHERE media_type = 'video' ORDER BY created_at DESC LIMIT ?1 OFFSET ?2",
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
pub fn get_video_detail(id: i64, db: State<'_, Database>) -> Result<Option<MediaItem>, String> {
    Ok(db.query_one(
        "SELECT * FROM media_items WHERE id = ?1 AND media_type = 'video'",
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
pub async fn transcode_video(
    app: tauri::AppHandle,
    db: State<'_, Database>,
    request: TranscodeRequest,
) -> Result<TranscodeResult, String> {
    let file_path: String = db
        .query_one(
            "SELECT file_path FROM media_items WHERE id = ?1",
            &[&request.media_id as &dyn rusqlite::ToSql],
            |r| r.get::<_, String>(0).unwrap(),
        )
        .ok_or_else(|| "媒体项不存在".to_string())?;

    let input_path = std::path::Path::new(&file_path);

    if !input_path.exists() {
        return Ok(TranscodeResult {
            success: false,
            output_path: None,
            message: format!("文件不存在: {}", file_path),
        });
    }

    let output_dir = std::env::temp_dir().join("yingkuguanjia-transcode");
    std::fs::create_dir_all(&output_dir).map_err(|e| e.to_string())?;

    let output_path = output_dir.join(format!(
        "transcode_{}_{}.{}",
        request.media_id,
        chrono::Local::now().format("%Y%m%d%H%M%S"),
        request.output_format
    ));

    match engine::video::transcode(
        input_path,
        &output_path,
        request.resolution.as_deref(),
        request.codec.as_deref(),
        request.bitrate,
        &app,
    )
    .await
    {
        Ok(path) => Ok(TranscodeResult {
            success: true,
            output_path: Some(path.to_string_lossy().to_string()),
            message: "转码完成".to_string(),
        }),
        Err(e) => Ok(TranscodeResult {
            success: false,
            output_path: None,
            message: e.to_string(),
        }),
    }
}

#[tauri::command]
pub async fn generate_subtitle(
    app: tauri::AppHandle,
    media_id: i64,
    db: State<'_, Database>,
) -> Result<String, String> {
    let (file_path, title): (String, String) = db
        .query_one(
            "SELECT file_path, title FROM media_items WHERE id = ?1",
            &[&media_id as &dyn rusqlite::ToSql],
            |r| {
                (
                    r.get::<_, String>(0).unwrap(),
                    r.get::<_, String>(1).unwrap(),
                )
            },
        )
        .ok_or_else(|| "媒体项不存在".to_string())?;

    let output_path = engine::video::generate_subtitle(
        std::path::Path::new(&file_path),
        &title,
        &app,
    )
    .await
    .map_err(|e| e.to_string())?;

    Ok(output_path.to_string_lossy().to_string())
}

#[tauri::command]
pub fn dedup_videos(db: State<'_, Database>) -> Result<DedupResult, String> {
    // 基于文件哈希去重
    let rows = db
        .query_map(
            "SELECT id, hash FROM media_items WHERE media_type = 'video' AND hash IS NOT NULL ORDER BY hash",
            &[],
            |r| {
                let id: i64 = r.get(0).unwrap();
                let hash: String = r.get(1).unwrap();
                (id, hash)
            },
        )
        .map_err(|e| e.to_string())?;

    let mut duplicates = Vec::new();
    let mut hash_groups: std::collections::HashMap<String, Vec<i64>> = std::collections::HashMap::new();

    for (id, hash) in rows {
        hash_groups.entry(hash).or_default().push(id);
    }

    for (_hash, ids) in &hash_groups {
        if ids.len() > 1 {
            for i in 1..ids.len() {
                duplicates.push((ids[0], ids[i]));
            }
        }
    }

    Ok(DedupResult {
        duplicates_found: duplicates.len(),
        duplicates,
    })
}

#[tauri::command]
pub fn import_video(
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
            .unwrap_or("未命名视频")
            .to_string()
    });

    // 计算哈希
    let hash = crate::utils::file_hash(path);

    db.execute(
        "INSERT INTO media_items (title, file_path, media_type, file_size, hash)
         VALUES (?1, ?2, 'video', ?3, ?4)",
        &[
            &title as &dyn rusqlite::ToSql,
            &file_path,
            &file_size,
            &hash,
        ],
    )
    .map_err(|e| e.to_string())?;

    let id = db.last_insert_rowid();
    Ok(id)
}
