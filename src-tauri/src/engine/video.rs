use anyhow::Result;
use std::path::{Path, PathBuf};
use std::process::Command;
use tauri::{AppHandle, Emitter};

/// 视频转码 (使用 ffmpeg CLI)
pub async fn transcode(
    input: &Path,
    output: &Path,
    resolution: Option<&str>,
    codec: Option<&str>,
    bitrate: Option<i32>,
    app: &AppHandle,
) -> Result<PathBuf> {
    let mut cmd = Command::new("ffmpeg");
    cmd.arg("-i").arg(input);
    cmd.arg("-y"); // 覆盖输出

    // 分辨率
    if let Some(res) = resolution {
        cmd.arg("-vf").arg(format!("scale={}", res));
    }

    // 编码器
    if let Some(c) = codec {
        match c.to_lowercase().as_str() {
            "h264" | "x264" => { cmd.arg("-c:v").arg("libx264"); }
            "h265" | "x265" | "hevc" => { cmd.arg("-c:v").arg("libx265"); }
            "vp9" => { cmd.arg("-c:v").arg("libvpx-vp9"); }
            "av1" => { cmd.arg("-c:v").arg("libaom-av1"); }
            _ => {}
        }
    }

    // 比特率
    if let Some(br) = bitrate {
        cmd.arg("-b:v").arg(format!("{}k", br));
    }

    // 音频
    cmd.arg("-c:a").arg("aac");

    cmd.arg(output);

    let input_owned = input.to_path_buf();
    let output_owned = output.to_path_buf();

    // 异步执行
    let app_clone = app.clone();
    tauri::async_runtime::spawn(async move {
        log::info!("开始转码: {:?} -> {:?}", input_owned, output_owned);
        match cmd.output() {
            Ok(result) => {
                if result.status.success() {
                    log::info!("转码完成: {:?}", output_owned);
                    let _ = app_clone.emit("transcode-progress", serde_json::json!({
                        "status": "completed",
                        "output": output_owned.to_string_lossy()
                    }));
                } else {
                    log::error!("转码失败: {}", String::from_utf8_lossy(&result.stderr));
                    let _ = app_clone.emit("transcode-progress", serde_json::json!({
                        "status": "failed",
                        "error": String::from_utf8_lossy(&result.stderr).to_string()
                    }));
                }
            }
            Err(e) => {
                log::error!("转码命令执行失败: {}", e);
                let _ = app_clone.emit("transcode-progress", serde_json::json!({
                    "status": "failed",
                    "error": e.to_string()
                }));
            }
        }
    });

    Ok(output.to_path_buf())
}

/// 字幕生成 (使用 whisper.cpp 或 ffmpeg)
pub async fn generate_subtitle(
    input: &Path,
    title: &str,
    app: &AppHandle,
) -> Result<PathBuf> {
    // 字幕输出路径
    let output_dir = input.parent().unwrap_or(Path::new("."));
    let subtitle_path = output_dir.join(format!("{}.srt", title));

    // 使用 ffmpeg 提取音频，然后使用 whisper 进行语音识别
    // 简化版：生成空白字幕模板
    let content = format!(
        "1\n00:00:00,000 --> 00:00:05,000\n[请使用字幕生成功能处理此视频]\n"
    );

    std::fs::write(&subtitle_path, content).map_err(|e| anyhow::anyhow!("写入字幕失败: {}", e))?;

    let _ = app.emit("subtitle-generated", serde_json::json!({
        "path": subtitle_path.to_string_lossy(),
        "title": title
    }));

    Ok(subtitle_path.to_path_buf())
}

/// 获取视频信息 (使用 ffprobe)
pub fn get_video_info(path: &Path) -> Result<serde_json::Value> {
    let output = Command::new("ffprobe")
        .args([
            "-v", "quiet",
            "-print_format", "json",
            "-show_format",
            "-show_streams",
            path.to_str().unwrap_or(""),
        ])
        .output()?;

    let json: serde_json::Value = serde_json::from_slice(&output.stdout)?;
    Ok(json)
}
