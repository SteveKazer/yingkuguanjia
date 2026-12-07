use crate::db::Database;
use crate::models::Article;
use tauri::State;

#[tauri::command]
pub fn get_article_list(
    offset: Option<i64>,
    limit: Option<i64>,
    db: State<'_, Database>,
) -> Result<Vec<Article>, String> {
    let offset = offset.unwrap_or(0);
    let limit = limit.unwrap_or(50).min(200);
    let rows = db
        .query(
            "SELECT * FROM articles ORDER BY created_at DESC LIMIT ?1 OFFSET ?2",
            &[&limit as &dyn rusqlite::ToSql, &offset],
        )
        .map_err(|e| e.to_string())?;

    use rusqlite::Row;
    Ok(rows.into_iter().map(|r| Article {
        id: Some(r.get(0).unwrap()),
        title: r.get(1).unwrap(),
        content: r.get(2).unwrap(),
        author: r.get(3).unwrap(),
        cover_path: r.get(4).unwrap(),
        tags: r.get(5).unwrap(),
        word_count: r.get(6).unwrap(),
        created_at: r.get(7).unwrap(),
        updated_at: r.get(8).unwrap(),
    }).collect())
}

#[tauri::command]
pub fn get_article_detail(id: i64, db: State<'_, Database>) -> Result<Option<Article>, String> {
    let row = db.query_one(
        "SELECT * FROM articles WHERE id = ?1",
        &[&id as &dyn rusqlite::ToSql],
    );
    match row {
        Some(row) => {
            use rusqlite::Row;
            Ok(Some(Article {
                id: Some(row.get(0).unwrap()),
                title: row.get(1).unwrap(),
                content: row.get(2).unwrap(),
                author: row.get(3).unwrap(),
                cover_path: row.get(4).unwrap(),
                tags: row.get(5).unwrap(),
                word_count: row.get(6).unwrap(),
                created_at: row.get(7).unwrap(),
                updated_at: row.get(8).unwrap(),
            }))
        }
        None => Ok(None),
    }
}

#[tauri::command]
pub fn import_article(
    title: String,
    content: String,
    author: Option<String>,
    tags: Option<String>,
    db: State<'_, Database>,
) -> Result<i64, String> {
    let word_count = content.chars().count() as i64;
    db.execute(
        "INSERT INTO articles (title, content, author, tags, word_count)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        &[
            &title as &dyn rusqlite::ToSql,
            &content,
            &author,
            &tags,
            &word_count,
        ],
    )
    .map_err(|e| e.to_string())?;

    Ok(db.conn.last_insert_rowid())
}
