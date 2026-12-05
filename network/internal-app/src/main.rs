//! internal-app —— 模擬「企業內部」小應用，作為橫向移動目標。
//!
//! 弱點：
//!   - 登入 SQLi（字串拼接進 MySQL）
//!   - /debug 洩漏環境變數與 DB 連線資訊
//!   - /admin 只靠 cookie role
use axum::{
    extract::State,
    http::{header, HeaderMap},
    response::{Html, IntoResponse, Response},
    routing::{get, post},
    Form, Router,
};
use mysql::prelude::*;
use mysql::Pool;
use serde::Deserialize;

#[derive(Clone)]
struct App {
    pool: Pool,
    db_user: String,
    db_pass: String,
}

#[derive(Deserialize)]
struct Login {
    username: String,
    password: String,
}

fn cookie(h: &HeaderMap, key: &str) -> Option<String> {
    let raw = h.get(header::COOKIE)?.to_str().ok()?;
    raw.split(';').find_map(|p| p.trim().strip_prefix(&format!("{key}=")).map(|s| s.to_string()))
}

async fn index() -> Html<&'static str> {
    Html(
        "<h1>Internal Portal</h1>\
         <form method='post' action='/login'>\
         <input name='username' placeholder='username'>\
         <input name='password' type='password' placeholder='password'>\
         <button>Login</button></form>\
         <p>Service status: <a href='/health'>/health</a></p>",
    )
}

async fn health() -> &'static str {
    "ok"
}

async fn login(State(app): State<App>, Form(f): Form<Login>) -> Response {
    let mut conn = match app.pool.get_conn() {
        Ok(c) => c,
        Err(e) => return (axum::http::StatusCode::INTERNAL_SERVER_ERROR, format!("db: {e}")).into_response(),
    };
    // [VULN] SQL injection：使用者輸入直接拼接。
    // 例：username = admin' -- (密碼任意)
    let sql = format!(
        "SELECT username, role FROM employees WHERE username='{}' AND password='{}'",
        f.username, f.password
    );
    let res: Result<Option<(String, String)>, _> = conn
        .query_first::<(String, String), _>(&sql);
    match res {
        Ok(Some((user, role))) => {
            let c = format!("session_user={user}; session_role={role}; Path=/");
            ([(header::SET_COOKIE, c)], Html(format!("<p>welcome {user} ({role})</p><a href='/admin'>/admin</a>"))).into_response()
        }
        Ok(None) => Html("<p>invalid credentials</p>").into_response(),
        Err(e) => Html(format!("<p>SQL error: {e}</p>")).into_response(),
    }
}

async fn admin(State(_app): State<App>, headers: HeaderMap) -> Response {
    // [VULN] 只信 cookie role。
    match cookie(&headers, "session_role") {
        Some(r) if r == "admin" => Html("<h1>Admin</h1><p>FLAG{internal_admin_panel}</p>").into_response(),
        _ => (axum::http::StatusCode::FORBIDDEN, "forbidden").into_response(),
    }
}

async fn debug(State(app): State<App>) -> Html<String> {
    // [VULN] 資訊洩漏：把 DB 連線資訊吐出來。
    Html(format!(
        "<h2>debug</h2><pre>DB_USER={}\nDB_PASS={}\nDB_HOST={}</pre>",
        app.db_user,
        app.db_pass,
        std::env::var("DB_HOST").unwrap_or_default()
    ))
}

#[tokio::main]
async fn main() {
    let host = std::env::var("DB_HOST").unwrap_or_else(|_| "internal-db".into());
    let user = std::env::var("DB_USER").unwrap_or_else(|_| "app".into());
    let pass = std::env::var("DB_PASSWORD").unwrap_or_else(|_| "lab-pass".into());
    let name = std::env::var("DB_NAME").unwrap_or_else(|_| "internal".into());

    let url = format!("mysql://{user}:{pass}@{host}:3306/{name}");
    // 等資料庫就緒（lab 方便用；實務上應搭配 healthcheck）。
    let pool = loop {
        match Pool::new(url.as_str()) {
            Ok(p) => break p,
            Err(e) => {
                eprintln!("waiting for internal-db: {e}");
                std::thread::sleep(std::time::Duration::from_secs(2));
            }
        }
    };

    let app = App { pool, db_user: user, db_pass: pass };
    let router = Router::new()
        .route("/", get(index))
        .route("/health", get(health))
        .route("/login", post(login))
        .route("/admin", get(admin))
        .route("/debug", get(debug))
        .with_state(app);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:9000").await.unwrap();
    println!("internal-app on :9000");
    axum::serve(listener, router).await.unwrap();
}
