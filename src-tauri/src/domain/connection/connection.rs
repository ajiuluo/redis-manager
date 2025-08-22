use serde::{Deserialize, Serialize};

use crate::errors::ServiceError;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Connection {
    pub id: Option<i32>,
    pub username: Option<String>,
    pub host: String,
    pub port: i32,
    pub password: Option<String>,
    #[serde(rename = "connectionName")]
    pub connection_name: Option<String>,
    pub separator: Option<String>,
}

impl Connection {
    pub fn new(
        id: Option<i32>,
        username: Option<String>,
        host: String,
        port: i32,
        password: Option<String>,
        connection_name: Option<String>,
        separator: Option<String>,
    ) -> Self {
        Self {
            id,
            username,
            host,
            port,
            password,
            connection_name,
            separator,
        }
    }

    pub fn validate(&self) -> Result<(), ServiceError> {
        if self.host.is_empty() {
            return Err(ServiceError::InvalidInput("host is empty".to_string()));
        }
        if self.port <= 0 {
            return Err(ServiceError::InvalidInput("port is invalid".to_string()));
        }
        Ok(())
    }
}
