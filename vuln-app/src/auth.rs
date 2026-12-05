//! 認證與授權：登入、note (IDOR)、admin (cookie 偽造)。
use crate::{db::md5_hex, AppState};
use axum::{
    extract::{Path, State},
    http::{header, HeaderMap},
    response::{Html, IntoResponse, Response},
    Json,
};
use serde_json::{json, Value};

pub async fn login(
    State(st): State<AppState>,
    headers: HeaderMap,
    body: String,
) -> Response {
    let ct = headers
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    let (username, password) = if ct.contains("application/json") {
        let v: Value = serde_json::from_str(&body).unwrap_or(Value::Null);
        (
            v.get("username").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            v.get("password").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        )
    } else {
        let f: std::collections::HashMap<String, String> =
            url::form_urlencoded::parse(body.as_bytes()).into_owned().collect();
        (
            f.get("username").cloned().unwrap_or_default(),
            f.get("password").cloned().unwrap_or_default(),
        )
    };

    let conn = st.conn.lock().unwrap();
    // [VULN: A03] 登入 SQL 拼接；[VULN: A02] 無 salt MD5。
    // 修法：參數化查詢 + 改用 Argon2/bcrypt。
    let sql = format!(
        "SELECT username, role FROM users WHERE username = '{username}' AND password_hash = '{}'",
        md5_hex(&password)
    );
    let res: Result<(String, String), _> = conn.query_row(&sql, [], |r| {
        Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
    });
    drop(conn);

    match res {
        Ok((user, role)) => {
            // 直接把身分寫進 cookie（可竄改）。
            let cookie = format!("session_user={user}; session_role={role}; Path=/");
            ([(header::SET_COOKIE, cookie)], Json(json!({"ok": true, "user": user, "role": role})))
                .into_response()
        }
        Err(e) => (Json(json!({"ok": false, "error": e.to_string()}))).into_response(),
    }
}

fn cookie(headers: &HeaderMap, key: &str) -> Option<String> {
    let raw = headers.get(header::COOKIE)?.to_str().ok()?;
    for part in raw.split(';') {
        let part = part.trim();
        if let Some(rest) = part.strip_prefix(&format!("{key}=")) {
            return Some(rest.to_string());
        }
    }
    None
}

pub async fn note(State(st): State<AppState>, Path(id): Path<i64>) -> Html<String> {
    let conn = st.conn.lock().unwrap();
    // [VULN: A01] IDOR：只要知道 id 就能讀任何人的 note，含 private。
    let row: Option<(String, String, String, i64)> = conn
        .query_row(
            "SELECT owner, title, body, private FROM notes WHERE id = ?1",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .ok();
    match row {
        Some((owner, title, body, private)) => Html(format!(
            "<h2>Note #{id}</h2><p>owner: {owner}</p><h3>{title}</h3>\
             <p>{body}</p><small>private={private}</small>"
        )),
        None => Html("<p>not found</p>".into()),
    }
}

pub async fn admin(State(_st): State<AppState>, headers: HeaderMap) -> Response {
    // [VULN: A01] 只信 cookie 裡的 role，可被偽造成 admin。
    let role = cookie(&headers, "session_role").unwrap_or_default();
    if role != "admin" {
        return (axum::http::StatusCode::FORBIDDEN, "forbidden").into_response();
    }
    let flag = std::fs::read_to_string("/flag/admin.txt")
        .unwrap_or_else(|_| "(no flag file)".into());
    Html(format!("<h1>Admin</h1><p>{flag}</p>")).into_response()
}
