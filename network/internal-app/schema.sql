-- 內網資料庫初始資料
CREATE TABLE IF NOT EXISTS employees (
  id INT AUTO_INCREMENT PRIMARY KEY,
  username VARCHAR(64) UNIQUE,
  password VARCHAR(128),
  role VARCHAR(32) DEFAULT 'employee',
  secret VARCHAR(255)
);

INSERT INTO employees (username, password, role, secret) VALUES
  ('admin', 'admin123', 'admin', 'FLAG{internal_db_pwned}'),
  ('svc_backup', 'backup2024', 'service', 'backup token: bk_live_2f9a1c'),
  ('alice', 'alice123', 'employee', 'nothing here'),
  ('bob', 'bob123', 'employee', 'nothing here');
