use std::sync::Arc;

use crate::domain::connection::connection::Connection;
use crate::domain::connection::repository::ConnectionRepository;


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
    pub fn update_connection(&self,  conn: Connection) -> anyhow::Result<usize> {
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
}
