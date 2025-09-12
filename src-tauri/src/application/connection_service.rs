use std::sync::Arc;

use crate::domain::connection::connection::Connection;
use crate::domain::connection::repository::ConnectionRepository;
use crate::domain::redis::redis::RedisCmd;

pub struct ConnectionService {
    repo: Arc<dyn ConnectionRepository>,
}

impl ConnectionService {
    pub fn new(repo: Arc<dyn ConnectionRepository>) -> Self {
        Self { repo }
    }

    pub fn create_connection(&self, conn: Connection) -> anyhow::Result<usize> {
        conn.validate()?;
        let id = self.repo.insert_connection(&conn)?;
        Ok(id)
    }
    pub fn update_connection(&self, conn: Connection) -> anyhow::Result<usize> {
        conn.validate()?;
        let id = self.repo.update_connection(conn.id.unwrap(), &conn)?;
        Ok(id)
    }
    pub fn delete_connection(&self, id: i32) -> anyhow::Result<usize> {
        let id = self.repo.delete_connection(id)?;
        Ok(id)
    }
    pub fn get_connection_by_id(&self, id: i32) -> anyhow::Result<Option<Connection>> {
        let conn = self.repo.get_connection_by_id(id)?;
        Ok(conn)
    }
    pub fn get_all_connections(&self) -> anyhow::Result<Vec<Connection>> {
        let conns = self.repo.get_all_connections()?;
        Ok(conns)
    }
    pub fn test_connection(&self, conn: Connection) -> anyhow::Result<String> {
        let cmd = RedisCmd::new(conn, 0);
        Ok(cmd.ping()?)
    }
}


#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use crate::domain::connection::connection::Connection;
    use crate::infrastructure::db::sqlite_repository::SqliteRepository;

    #[test]
    fn test_test_connection() {
        let repo = Arc::new(SqliteRepository::new());
        let service = super::ConnectionService::new(repo);
        let conn = Connection::new(
            None,
            None,
            "192.168.36.182".to_string(),
            31379,
            None,
            None,
            None,
        );  
        let rs = service.test_connection(conn);

        print!("{:?}", rs)
    }
}