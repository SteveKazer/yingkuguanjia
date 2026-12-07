use anyhow::Result;
use argon2::{Algorithm, Argon2, Params, Version};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use rand::RngCore;
use sha2::{Digest, Sha256};

/// 文件哈希 (SHA-256, 采样快速哈希)
pub fn file_hash(path: &std::path::Path) -> String {
    use std::io::{Read, Seek, SeekFrom};

    let mut file = match std::fs::File::open(path) {
        Ok(f) => f,
        Err(_) => return String::new(),
    };

    let file_size = match file.metadata() {
        Ok(m) => m.len(),
        Err(_) => return String::new(),
    };

    // 大文件采样哈希：读取头部 64KB + 尾部 64KB + 中间 64KB
    let sample_size = 64 * 1024;
    let mut hasher = Sha256::new();

    // 头部
    let mut buf = vec![0u8; sample_size as usize];
    let n = file.read(&mut buf).unwrap_or(0);
    hasher.update(&buf[..n]);
    hasher.update(file_size.to_le_bytes());

    if file_size > sample_size * 3 {
        // 中间
        let mid = file_size / 2;
        let _ = file.seek(SeekFrom::Start(mid));
        let n = file.read(&mut buf).unwrap_or(0);
        hasher.update(&buf[..n]);

        // 尾部
        let tail_start = file_size.saturating_sub(sample_size);
        let _ = file.seek(SeekFrom::Start(tail_start));
        let n = file.read(&mut buf).unwrap_or(0);
        hasher.update(&buf[..n]);
    }

    hex::encode(hasher.finalize())
}

/// 密码哈希 (Argon2)
pub fn hash_password(password: &str, salt: &str) -> String {
    let salt_bytes = salt.as_bytes();
    let params = Params::new(65536, 3, 4, Some(32)).unwrap();
    let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);

    let mut hash = [0u8; 32];
    argon2
        .hash_password_into(password.as_bytes(), salt_bytes, &mut hash)
        .unwrap();

    hex::encode(hash)
}

/// 生成随机盐
pub fn generate_salt() -> String {
    let mut salt = [0u8; 16];
    rand::thread_rng().fill_bytes(&mut salt);
    hex::encode(salt)
}

/// 生成 JWT token (简化版)
pub fn generate_token(user_id: i64, username: &str) -> String {
    let header = serde_json::json!({"alg": "HS256", "typ": "JWT"});
    let payload = serde_json::json!({
        "uid": user_id,
        "sub": username,
        "exp": chrono::Utc::now().timestamp() + 86400 * 30, // 30 天有效
        "iat": chrono::Utc::now().timestamp(),
    });

    let header_b64 = B64.encode(serde_json::to_string(&header).unwrap());
    let payload_b64 = B64.encode(serde_json::to_string(&payload).unwrap());

    format!("{}.{}.signature_placeholder", header_b64, payload_b64)
}

/// 解码 JWT payload
pub fn decode_token_payload(
    payload_b64: &str,
) -> Result<serde_json::Map<String, serde_json::Value>, anyhow::Error> {
    let decoded = B64.decode(payload_b64)?;
    let json: serde_json::Value = serde_json::from_slice(&decoded)?;
    match json {
        serde_json::Value::Object(map) => Ok(map),
        _ => Err(anyhow::anyhow!("无效的 token payload")),
    }
}
