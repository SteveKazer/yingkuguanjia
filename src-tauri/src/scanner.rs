use crate::models::MediaItem;
use std::path::Path;
use walkdir::WalkDir;

pub fn scan_directory(dir: &Path) -> anyhow::Result<Vec<MediaItem>> {
    let mut items = Vec::new();

    for entry in WalkDir::new(dir).into_iter().filter_map(|e| e.ok()) {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }

        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        let media_type = match ext.to_lowercase().as_str() {
            "mp4" | "mkv" | "avi" | "mov" | "wmv" | "flv" | "webm" | "m4v" | "mpg" | "mpeg"
            | "ts" | "m2ts" => "video",
            "jpg" | "jpeg" | "png" | "gif" | "bmp" | "webp" | "tiff" | "tif" | "svg" | "ico"
            | "heic" => "image",
            "mp3" | "flac" | "wav" | "aac" | "ogg" | "m4a" | "wma" | "opus" | "aiff" | "alac" => {
                "audio"
            }
            _ => continue,
        };

        let file_size = entry.metadata().map(|m| m.len()).unwrap_or(0);
        let title = path
            .file_stem()
            .and_then(|n| n.to_str())
            .unwrap_or("未命名")
            .to_string();

        let hash = crate::utils::file_hash(path);

        items.push(MediaItem {
            id: None,
            title,
            file_path: path.to_string_lossy().to_string(),
            media_type: media_type.to_string(),
            file_size: file_size as i64,
            duration: 0.0,
            resolution: None,
            codec: None,
            bitrate: 0,
            description: None,
            rating: 0.0,
            year: None,
            season: None,
            episode: None,
            artist_id: None,
            tag_ids: None,
            cover_path: None,
            thumbnail_path: None,
            hash: Some(hash),
            created_at: None,
            updated_at: None,
        });
    }

    Ok(items)
}
