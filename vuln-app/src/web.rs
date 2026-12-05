//! 一般頁面：首頁、搜尋、留言、問候、檔案、上傳。
use crate::AppState;
use axum::{
    extract::{Multipart, Path, Query, State},
    http::{header, StatusCode},
    response::{Html, IntoResponse, Response},
};
use serde::Deserialize;
use std::collections::HashMap;

const UPLOAD_DIR: &str = "/data/uploads";
const FILE_DIR: &str = "/data/files";

pub async fn index(State(st): State<AppState>) -> Html<String> {
    let conn = st.conn.lock().unwrap();
    let mut stmt = conn.prepare("SELECT name, price, description FROM products").unwrap();
    let rows = stmt
        .query_map([], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?, r.get::<_, String>(2)?))
        })
        .unwrap()
        .filter_map(|r| r.ok())
        .collect::<Vec<_>>();
    let items = rows
        .iter()
        .map(|(n, p, d)| format!("<li><b>{n}</b> - ${p}<br>{d}</li>"))
        .collect::<String>();
    Html(format!(
        "<h1>vuln-web shop</h1><ul>{items}</ul>\
         <p>Try: <a href='/search?q=Laptop'>search</a>, \
         <a href='/comments'>comments</a>, <a href='/greet?name=you'>greet</a>, \
         <a href='/fetch?url=http://example.com'>fetch</a>, \
         <a href='/ping?host=127.0.0.1'>ping</a>, \
         <a href='/file?name=welcome.txt'>file</a>, <a href='/upload'>upload</a></p>"
    ))
}

#[derive(Deserialize)]
pub struct SearchQ {
    q: Option<String>,
}

pub async fn search(State(st): State<AppState>, Query(q): Query<SearchQ>) -> Html<String> {
    let q = q.q.unwrap_or_default();
    let conn = st.conn.lock().unwrap();
    // [VULN: A03] SQL 字串拼接，經典 SQLi（可 UNION 撈 users）。
    // 修法：用 rusqlite 參數化查詢 `... WHERE name LIKE ?1`，帶入 format!("%{q}%")。
    let sql = format!(
        "SELECT id, name, price, description FROM products WHERE name LIKE '%{q}%'"
    );
    let mut out = String::new();
    match conn.prepare(&sql) {
        Ok(mut stmt) => {
            let rows = stmt.query_map([], |r| {
                Ok(format!(
                    "<li>#{} {} - ${} ({})</li>",
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, i64>(2)?,
                    r.get::<_, String>(3)?
                ))
            });
            match rows {
                Ok(iter) => {
                    for r in iter.filter_map(|r| r.ok()) {
                        out.push_str(&r);
                    }
                }
                Err(e) => out = format!("<p>error: {e}</p>"),
            }
        }
        Err(e) => out = format!("<p>error: {e}</p>"),
    }
    Html(format!("<h2>Search: {q}</h2><ul>{out}</ul>"))
}

pub async fn comments_get(State(st): State<AppState>) -> Html<String> {
    let conn = st.conn.lock().unwrap();
    let mut stmt = conn.prepare("SELECT author, body FROM comments ORDER BY id").unwrap();
    let rows = stmt
        .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))
        .unwrap()
        .filter_map(|r| r.ok())
        .map(|(a, b)| format!("<li><b>{a}</b>: {b}</li>"))
        .collect::<String>();
    Html(format!(
        "<h2>Comments</h2><ul>{rows}</ul>\
         <form method='post' action='/comments'>\
         <input name='author' value='guest'>\
         <textarea name='body'></textarea>\
         <button>Post</button></form>"
    ))
}

pub async fn comments_post(State(st): State<AppState>, body: String) -> impl IntoResponse {
    let form: HashMap<String, String> = url::form_urlencoded::parse(body.as_bytes())
        .into_owned()
        .collect();
    let author = form.get("author").cloned().unwrap_or_else(|| "anon".into());
    let text = form.get("body").cloned().unwrap_or_default();
    {
        let conn = st.conn.lock().unwrap();
        // [VULN: A03] 儲存型 XSS：原樣存、原樣輸出。
        conn.execute(
            "INSERT INTO comments (author, body) VALUES (?1, ?2)",
            rusqlite::params![author, text],
        )
        .ok();
    }
    axum::response::Redirect::to("/comments")
}

#[derive(Deserialize)]
pub struct GreetQ {
    name: Option<String>,
}

pub async fn greet(Query(q): Query<GreetQ>) -> Html<String> {
    let name = q.name.unwrap_or_else(|| "guest".into());
    // [VULN: A03] 反射型 XSS：name 未轉義直接進 HTML。
    Html(format!("<h1>Hello, {name}!</h1>"))
}

#[derive(Deserialize)]
pub struct FileQ {
    name: Option<String>,
}

pub async fn file(Query(q): Query<FileQ>) -> Response {
    let name = q.name.unwrap_or_else(|| "welcome.txt".into());
    // [VULN: A01] 路徑穿越：沒有正規化，可 ../../etc/passwd。
    let path = format!("{FILE_DIR}/{name}");
    match tokio::fs::read(&path).await {
        Ok(data) => (
            StatusCode::OK,
            [(header::CONTENT_TYPE, "application/octet-stream")],
            data,
        )
            .into_response(),
        Err(e) => (StatusCode::NOT_FOUND, format!("error: {e}")).into_response(),
    }
}

pub async fn uploads(Path(name): Path<String>) -> Response {
    // [VULN: A01/A04] 直接回傳上傳檔，若上傳 html 即成儲存型 XSS。
    let path = format!("{UPLOAD_DIR}/{name}");
    match tokio::fs::read(&path).await {
        Ok(data) => (StatusCode::OK, data).into_response(),
        Err(e) => (StatusCode::NOT_FOUND, format!("error: {e}")).into_response(),
    }
}

pub async fn upload_get() -> Html<String> {
    Html(
        "<h2>Upload</h2><form method='post' action='/upload' enctype='multipart/form-data'>\
         <input type='file' name='file'><button>Upload</button></form>"
            .into(),
    )
}

pub async fn upload_post(mut mp: Multipart) -> impl IntoResponse {
    // [VULN: A04] 不檢查副檔名 / 內容型別。
    while let Ok(Some(field)) = mp.next_field().await {
        if let Some(fname) = field.file_name().map(|s| s.to_string()) {
            let data = field.bytes().await.unwrap_or_default();
            let path = format!("{UPLOAD_DIR}/{fname}");
            tokio::fs::write(&path, &data).await.ok();
            return axum::response::Redirect::to(&format!("/uploads/{fname}"));
        }
    }
    axum::response::Redirect::to("/upload")
}
