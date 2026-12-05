//! vuln-web —— 故意充滿漏洞的 Rust (axum) Web 應用，供 offensive-lab 練習。
//!
//! 每個 handler 對應一個 OWASP 類別，並有真實可利用的弱點。
//! 註解標 [VULN: 類別] 說明為何脆弱與如何修。

mod auth;
mod attack;
mod db;
mod web;

use axum::{
    routing::{get, post},
    Router,
};
use rusqlite::Connection;
use std::sync::{Arc, Mutex};

/// 全域狀態：一個共用的 SQLite 連線（教學用，實務上應連線池）。
#[derive(Clone)]
pub struct AppState {
    pub conn: Arc<Mutex<Connection>>,
}

#[tokio::main]
async fn main() {
    let db_path = std::env::var("DB_PATH").unwrap_or_else(|_| "/data/vuln.db".to_string());
    std::fs::create_dir_all("/data/uploads").ok();
    std::fs::create_dir_all("/data/files").ok();

    let conn = Connection::open(&db_path).expect("open db");
    db::init(&conn);

    let state = AppState {
        conn: Arc::new(Mutex::new(conn)),
    };

    let app = Router::new()
        .route("/", get(web::index))
        .route("/search", get(web::search))
        .route("/comments", get(web::comments_get).post(web::comments_post))
        .route("/greet", get(web::greet))
        .route("/file", get(web::file))
        .route("/upload", get(web::upload_get).post(web::upload_post))
        .route("/uploads/:name", get(web::uploads))
        .route("/api/login", post(auth::login))
        .route("/note/:id", get(auth::note))
        .route("/admin", get(auth::admin))
        .route("/fetch", get(attack::fetch))
        .route("/ping", get(attack::ping))
        .with_state(state);

    let addr = "0.0.0.0:5000";
    println!("vuln-web listening on {addr}");
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
