use once_cell::sync::Lazy;
use r2d2::{CustomizeConnection, Pool};
use r2d2_sqlite::SqliteConnectionManager;
use rusqlite::Result as SqlResult;

use crate::errors::ServiceError;

#[derive(Debug)]
struct WalMode;

impl CustomizeConnection<rusqlite::Connection, rusqlite::Error> for WalMode {
    fn on_acquire(&self, conn: &mut rusqlite::Connection) -> SqlResult<()> {
        // 设置 WAL 模式
        conn.pragma_update(None, "journal_mode", &"WAL")?;

        Ok(())
    }

    fn on_release(&self, _conn: rusqlite::Connection) {}
}

static POOL: Lazy<Pool<SqliteConnectionManager>> = Lazy::new(|| {
    // 在 Tauri v2 中，我们使用应用数据目录而不是资源目录
    let db_path = std::env::current_dir().unwrap().parent().unwrap().join("database").join("redis-manager.db");
    
    // 确保目录存在
    if let Some(parent) = db_path.parent() {
        std::fs::create_dir_all(parent).expect("创建数据库目录失败");
    }
    
    let manager = SqliteConnectionManager::file(db_path);
    Pool::builder()
        .connection_customizer(Box::new(WalMode))
        .build(manager)
        .expect("创建连接池失败")
});

pub fn get_conn() -> Result<r2d2::PooledConnection<SqliteConnectionManager>, ServiceError> {
    POOL.get().map_err(|e| ServiceError::DbPoolError(e))
}


