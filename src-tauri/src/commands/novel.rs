use crate::db::Database;
use crate::models::{Novel, Chapter};
use tauri::State;

#[tauri::command]
pub fn get_novel_list(
    offset: Option<i64>,
    limit: Option<i64>,
    db: State<'_, Database>,
) -> Result<Vec<Novel>, String> {
    let offset = offset.unwrap_or(0);
    let limit = limit.unwrap_or(50).min(200);
    let rows = db
        .query(
            "SELECT * FROM novels ORDER BY created_at DESC LIMIT ?1 OFFSET ?2",
            &[&limit as &dyn rusqlite::ToSql, &offset],
        )
        .map_err(|e| e.to_string())?;

    use rusqlite::Row;
    Ok(rows.into_iter().map(|r| Novel {
        id: Some(r.get(0).unwrap()),
        title: r.get(1).unwrap(),
        author: r.get(2).unwrap(),
        cover_path: r.get(3).unwrap(),
        description: r.get(4).unwrap(),
        tags: r.get(5).unwrap(),
        total_chapters: r.get(6).unwrap(),
        created_at: r.get(7).unwrap(),
        updated_at: r.get(8).unwrap(),
    }).collect())
}

#[tauri::command]
pub fn get_novel_detail(id: i64, db: State<'_, Database>) -> Result<Option<Novel>, String> {
    let row = db.query_one(
        "SELECT * FROM novels WHERE id = ?1",
        &[&id as &dyn rusqlite::ToSql],
    );
    match row {
        Some(row) => {
            use rusqlite::Row;
            Ok(Some(Novel {
                id: Some(row.get(0).unwrap()),
                title: row.get(1).unwrap(),
                author: row.get(2).unwrap(),
                cover_path: row.get(3).unwrap(),
                description: row.get(4).unwrap(),
                tags: row.get(5).unwrap(),
                total_chapters: row.get(6).unwrap(),
                created_at: row.get(7).unwrap(),
                updated_at: row.get(8).unwrap(),
            }))
        }
        None => Ok(None),
    }
}

#[tauri::command]
pub fn save_chapter(
    novel_id: i64,
    title: String,
    content: Option<String>,
    sort_order: Option<i32>,
    db: State<'_, Database>,
) -> Result<i64, String> {
    let order = sort_order.unwrap_or(0);
    db.execute(
        "INSERT INTO chapters (novel_id, title, content, sort_order)
         VALUES (?1, ?2, ?3, ?4)",
        &[
            &novel_id as &dyn rusqlite::ToSql,
            &title,
            &content,
            &order,
        ],
    )
    .map_err(|e| e.to_string())?;

    // 更新章节总数
    db.execute(
        "UPDATE novels SET total_chapters = (SELECT COUNT(*) FROM chapters WHERE novel_id = ?1), updated_at = datetime('now') WHERE id = ?1",
        &[&novel_id as &dyn rusqlite::ToSql],
    )
    .map_err(|e| e.to_string())?;

    Ok(db.conn.last_insert_rowid())
}

#[tauri::command]
pub fn get_chapters(novel_id: i64, db: State<'_, Database>) -> Result<Vec<Chapter>, String> {
    let rows = db
        .query(
            "SELECT * FROM chapters WHERE novel_id = ?1 ORDER BY sort_order",
            &[&novel_id as &dyn rusqlite::ToSql],
        )
        .map_err(|e| e.to_string())?;

    use rusqlite::Row;
    Ok(rows.into_iter().map(|r| Chapter {
        id: Some(r.get(0).unwrap()),
        novel_id: r.get(1).unwrap(),
        title: r.get(2).unwrap(),
        content: r.get(3).unwrap(),
        sort_order: r.get(4).unwrap(),
        created_at: r.get(5).unwrap(),
    }).collect())
}
