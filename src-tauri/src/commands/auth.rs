use crate::db::Database;
use crate::models::{LoginRequest, RegisterRequest, LoginResponse, User};
use crate::utils;
use tauri::State;

#[tauri::command]
pub fn login(req: LoginRequest, db: State<'_, Database>) -> Result<LoginResponse, String> {
    let row_data = db.query_one(
        "SELECT * FROM users WHERE username = ?1",
        &[&req.username as &dyn rusqlite::ToSql],
        |r| {
            (
                r.get::<_, i64>(0).unwrap(),
                r.get::<_, String>(1).unwrap(),
                r.get::<_, String>(2).unwrap(),
                r.get::<_, String>(3).unwrap(),
                r.get::<_, Option<String>>(5).unwrap(),
                r.get::<_, Option<String>>(6).unwrap(),
                r.get::<_, i64>(7).unwrap() != 0,
                r.get::<_, Option<String>>(8).unwrap(),
            )
        },
    );

    match row_data {
        Some((id, _username, stored_hash, salt, display_name, avatar, is_admin, created_at)) => {
            // 验证密码
            let computed_hash = utils::hash_password(&req.password, &salt);
            if computed_hash != stored_hash {
                return Err("用户名或密码错误".to_string());
            }

            let user = User {
                id: Some(id),
                username: req.username,
                display_name,
                avatar,
                is_admin,
                created_at,
                last_login: Some(chrono::Local::now().to_string()),
            };

            // 更新最后登录时间
            let _ = db.execute(
                "UPDATE users SET last_login = datetime('now') WHERE id = ?1",
                &[&id as &dyn rusqlite::ToSql],
            );

            // 生成 JWT token (简化版)
            let token = utils::generate_token(id, &user.username);

            Ok(LoginResponse { token, user })
        }
        None => Err("用户名或密码错误".to_string()),
    }
}

#[tauri::command]
pub fn register(req: RegisterRequest, db: State<'_, Database>) -> Result<LoginResponse, String> {
    // 检查用户名是否已存在
    let existing = db.query_one(
        "SELECT id FROM users WHERE username = ?1",
        &[&req.username as &dyn rusqlite::ToSql],
        |r| r.get::<_, i64>(0).unwrap(),
    );
    if existing.is_some() {
        return Err("用户名已存在".to_string());
    }

    // 生成盐和密码哈希
    let salt = utils::generate_salt();
    let password_hash = utils::hash_password(&req.password, &salt);

    db.execute(
        "INSERT INTO users (username, password_hash, salt, display_name) VALUES (?1, ?2, ?3, ?4)",
        &[
            &req.username as &dyn rusqlite::ToSql,
            &password_hash,
            &salt,
            &req.display_name,
        ],
    )
    .map_err(|e| e.to_string())?;

    let user_id = db.last_insert_rowid();

    let user = User {
        id: Some(user_id),
        username: req.username,
        display_name: req.display_name,
        avatar: None,
        is_admin: false,
        created_at: Some(chrono::Local::now().to_string()),
        last_login: Some(chrono::Local::now().to_string()),
    };

    let token = utils::generate_token(user_id, &user.username);

    Ok(LoginResponse { token, user })
}

#[tauri::command]
pub fn get_current_user(token: String, db: State<'_, Database>) -> Result<Option<User>, String> {
    // 解析 token (简化版 JWT)
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() != 3 {
        return Ok(None);
    }

    // 解码 payload (base64)
    let payload = utils::decode_token_payload(parts[1]).map_err(|e| e.to_string())?;
    let user_id = payload
        .get("uid")
        .and_then(|v| v.as_str())
        .and_then(|s| s.parse::<i64>().ok());

    match user_id {
        Some(uid) => {
            Ok(db.query_one(
                "SELECT * FROM users WHERE id = ?1",
                &[&uid as &dyn rusqlite::ToSql],
                |r| User {
                    id: Some(r.get::<_, i64>(0).unwrap()),
                    username: r.get::<_, String>(1).unwrap(),
                    display_name: r.get::<_, Option<String>>(5).unwrap(),
                    avatar: r.get::<_, Option<String>>(6).unwrap(),
                    is_admin: r.get::<_, i64>(7).unwrap() != 0,
                    created_at: r.get::<_, Option<String>>(8).unwrap(),
                    last_login: r.get::<_, Option<String>>(9).unwrap(),
                },
            ))
        }
        None => Ok(None),
    }
}

#[tauri::command]
pub fn logout() -> Result<(), String> {
    // 客户端清除 token 即可
    Ok(())
}
