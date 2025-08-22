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
    let manager = SqliteConnectionManager::file("/Users/liuhuan/Downloads/redis-manager.db");
    Pool::builder()
        .connection_customizer(Box::new(WalMode))
        .build(manager)
        .expect("创建连接池失败")
});

pub fn get_conn() -> Result<r2d2::PooledConnection<SqliteConnectionManager>, ServiceError> {
    POOL.get().map_err(|e| ServiceError::DbPoolError(e))
}
