//! 資料庫初始化與共用小工具。
use md5::{Digest, Md5};
use rusqlite::Connection;

/// [VULN: A02] 無 salt 的 MD5 雜湊。
pub fn md5_hex(s: &str) -> String {
    let mut h = Md5::new();
    h.update(s.as_bytes());
    format!("{:x}", h.finalize())
}

pub fn init(conn: &Connection) {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS users (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            username TEXT UNIQUE,
            password_hash TEXT,
            role TEXT DEFAULT 'user',
            email TEXT,
            bio TEXT
        );
        CREATE TABLE IF NOT EXISTS notes (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            owner TEXT,
            title TEXT,
            body TEXT,
            private INTEGER DEFAULT 0
        );
        CREATE TABLE IF NOT EXISTS comments (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            author TEXT,
            body TEXT
        );
        CREATE TABLE IF NOT EXISTS products (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT,
            price INTEGER,
            description TEXT
        );
        ",
    )
    .expect("schema");

    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM users", [], |r| r.get(0))
        .unwrap_or(0);
    if count == 0 {
        let admin_user = std::env::var("ADMIN_USER").unwrap_or_else(|_| "admin".into());
        let admin_pass = std::env::var("ADMIN_PASSWORD").unwrap_or_else(|_| "password".into());
        let rows = [
            (admin_user.as_str(), admin_pass.as_str(), "admin", "admin@lab.local", "I am the admin."),
            ("alice", "alice123", "user", "alice@lab.local", "Hi, I'm alice."),
            ("bob", "bob123", "user", "bob@lab.local", "Hi, I'm bob."),
        ];
        for (u, p, role, email, bio) in rows {
            conn.execute(
                "INSERT INTO users (username, password_hash, role, email, bio) VALUES (?1,?2,?3,?4,?5)",
                rusqlite::params![u, md5_hex(p), role, email, bio],
            )
            .ok();
        }
        conn.execute(
            "INSERT INTO notes (owner, title, body, private) VALUES ('alice','Shopping list','milk, eggs, bread',0)",
            [],
        )
        .ok();
        conn.execute(
            "INSERT INTO notes (owner, title, body, private) VALUES ('admin','FLAG','FLAG{id_the_data_leak_is_easy}',1)",
            [],
        )
        .ok();
        conn.execute_batch(
            "
            INSERT INTO products (name, price, description) VALUES
              ('Laptop', 1200, 'A fast laptop'),
              ('Phone', 800, 'A nice phone'),
              ('Coffee Mug', 12, 'Stay caffeinated');
            INSERT INTO comments (author, body) VALUES
              ('alice', 'This store is great!'),
              ('bob', 'I like the coffee mug.');
            ",
        )
        .ok();
    }
}
