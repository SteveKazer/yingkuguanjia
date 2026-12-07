use anyhow::Result;
use std::path::Path;

/// 获取音频元数据 (简化版)
pub fn get_audio_info(path: &Path) -> Result<serde_json::Value> {
    // 使用 mutagen 或 taglib 获取音频元数据
    // 简化版：返回基本信息
    let metadata = std::fs::metadata(path)?;
    let file_name = path
        .file_stem()
        .and_then(|n| n.to_str())
        .unwrap_or("")
        .to_string();

    Ok(serde_json::json!({
        "title": file_name,
        "file_size": metadata.len(),
        "file_path": path.to_string_lossy(),
    }))
}

/// 获取音频时长 (使用 ffprobe)
pub fn get_audio_duration(path: &Path) -> Result<f64> {
    let output = std::process::Command::new("ffprobe")
        .args([
            "-v", "quiet",
            "-show_entries", "format=duration",
            "-of", "csv=p=0",
            path.to_str().unwrap_or(""),
        ])
        .output()?;

    let duration_str = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let duration: f64 = duration_str.parse().unwrap_or(0.0);

    Ok(duration)
}
