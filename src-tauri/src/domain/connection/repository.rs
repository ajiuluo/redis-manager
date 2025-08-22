use crate::{domain::connection::connection::Connection, errors::ServiceError};

pub trait ConnectionRepository: Send + Sync {
    fn insert_connection(&self, connection: &Connection) -> Result<usize, ServiceError>;

    fn update_connection(&self, id: i32, connection: &Connection) -> Result<usize, ServiceError>;

    fn delete_connection(&self, id: i32) -> Result<usize, ServiceError>;

    fn get_connection_by_id(&self, id: i32) -> Result<Option<Connection>, ServiceError>;

    fn get_all_connections(&self) -> Result<Vec<Connection>, ServiceError>;
}
