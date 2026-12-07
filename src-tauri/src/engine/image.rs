use anyhow::Result;
use image::DynamicImage;
use std::path::Path;
use tauri::AppHandle;

/// 感知哈希去重
pub async fn dedup_by_phash(
    items: &[(i64, std::path::PathBuf)],
    _app: &AppHandle,
) -> Vec<(i64, i64)> {
    let mut hashes: Vec<(i64, u64)> = Vec::new();

    for (id, path) in items {
        if let Ok(img) = image::open(path) {
            let phash = perceptual_hash(&img);
            hashes.push((*id, phash));
        }
    }

    // 找出重复 (汉明距离小于 10)
    let mut duplicates = Vec::new();
    for i in 0..hashes.len() {
        for j in (i + 1)..hashes.len() {
            let distance = hamming_distance(hashes[i].1, hashes[j].1);
            if distance < 10 {
                duplicates.push((hashes[i].0, hashes[j].0));
            }
        }
    }

    duplicates
}

/// 感知哈希 (pHash)
fn perceptual_hash(img: &DynamicImage) -> u64 {
    // 缩小到 8x8 灰度图
    let small = img.resize_exact(8, 8, image::imageops::FilterType::Lanczos3);
    let gray = small.to_luma8();

    // 计算 DCT (简化版: 使用像素均值作为阈值)
    let mut pixels = [0u8; 64];
    for y in 0..8 {
        for x in 0..8 {
            pixels[y * 8 + x] = gray.get_pixel(x as u32, y as u32).0[0];
        }
    }

    // 计算均值 (排除 DC 分量)
    let sum: u32 = pixels[1..].iter().map(|&p| p as u32).sum();
    let avg = sum / 63;

    // 生成哈希位
    let mut hash: u64 = 0;
    for (i, &p) in pixels[1..].iter().enumerate() {
        if p as u32 > avg {
            hash |= 1 << i;
        }
    }

    hash
}

/// 汉明距离
fn hamming_distance(a: u64, b: u64) -> u32 {
    (a ^ b).count_ones()
}

/// 生成缩略图
pub fn generate_thumbnail(path: &Path) -> Result<std::path::PathBuf> {
    let img = image::open(path)?;
    let thumbnail = img.resize(200, 200, image::imageops::FilterType::Lanczos3);

    let thumb_dir = dirs::cache_dir()
        .unwrap_or_default()
        .join("yingkuguanjia/thumbnails");

    std::fs::create_dir_all(&thumb_dir)?;

    let thumb_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("thumbnail");

    let thumb_path = thumb_dir.join(format!("thumb_{}", thumb_name));

    // 根据格式保存
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("jpg");
    match ext.to_lowercase().as_str() {
        "png" => thumbnail.save(&thumb_path)?,
        _ => thumbnail.to_rgb8().save_with_format(&thumb_path, image::ImageFormat::Jpeg)?,
    }

    Ok(thumb_path)
}

/// 图片编辑 (裁剪/旋转/调整大小)
pub fn edit_image(
    path: &Path,
    operation: &str,
    params: &serde_json::Value,
) -> Result<()> {
    let mut img = image::open(path)?;

    let result = match operation {
        "resize" => {
            let w = params["width"].as_u64().unwrap_or(0) as u32;
            let h = params["height"].as_u64().unwrap_or(0) as u32;
            img.resize_exact(w, h, image::imageops::FilterType::Lanczos3)
        }
        "rotate" => {
            let angle = params["angle"].as_f64().unwrap_or(0.0);
            match angle {
                90.0 => img.rotate90(),
                180.0 => img.rotate180(),
                270.0 => img.rotate270(),
                _ => img,
            }
        }
        "crop" => {
            let x = params["x"].as_u64().unwrap_or(0) as u32;
            let y = params["y"].as_u64().unwrap_or(0) as u32;
            let w = params["width"].as_u64().unwrap_or(0) as u32;
            let h = params["height"].as_u64().unwrap_or(0) as u32;
            img.crop(x, y, w, h)
        }
        "grayscale" => {
            DynamicImage::ImageLuma8(img.to_luma8())
        }
        "invert" => {
            let rgb = img.to_rgb8();
            let mut inverted = rgb.clone();
            for pixel in inverted.pixels_mut() {
                pixel[0] = 255 - pixel[0];
                pixel[1] = 255 - pixel[1];
                pixel[2] = 255 - pixel[2];
            }
            DynamicImage::ImageRgb8(inverted)
        }
        _ => img,
    };

    result.save(path)?;
    Ok(())
}
