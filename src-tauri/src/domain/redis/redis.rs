use r2d2_redis::redis::{self, Commands};

use crate::{
    cache::get_redis_connection,
    domain::{self, connection::connection::Connection},
    errors::ServiceError,
};
pub struct RedisCmd {
    pub conn: domain::connection::connection::Connection,
}

impl RedisCmd {
    pub fn new(conn: Connection) -> Self {
        Self { conn }
    }

    pub fn keys(&self) -> Result<Vec<String>, ServiceError> {
        let mut conn = self.get_connection()?;
        redis::cmd("select").arg(2).execute(&mut conn);
        let keys = conn.scan()?.collect();
        Ok(keys)
    }

    pub fn get(&self, key: &str) -> Result<Option<String>, ServiceError> {
        let mut conn = self.get_connection()?;
        redis::cmd("select").arg(2).execute(&mut conn);
        let value: Option<String> = conn.get(key)?;
        Ok(value)
    }

    pub fn set(&self, key: &str, value: &str) -> Result<String, ServiceError> {
        let mut conn = self.get_connection()?;
        let result: String = conn.set(key, value)?;
        Ok(result)
    }

    pub fn delete(&self, key: &str) -> Result<usize, ServiceError> {
        let mut conn = self.get_connection()?;
        let result = conn.del(key)?;
        Ok(result)
    }

    fn get_connection(&self) -> Result<redis::Connection, ServiceError> {
        let url = match (self.conn.username.clone(), self.conn.password.clone()) {
            // 没有密码
            (_, None) => format!("redis://{}:{}", self.conn.host, self.conn.port),

            // 有密码但没有用户名
            (None, Some(pass)) => {
                format!("redis://:{}@{}:{}", pass, self.conn.host, self.conn.port)
            }

            // 有用户名和密码
            (Some(user), Some(pass)) => {
                format!(
                    "redis://{}:{}@{}:{}",
                    user, pass, self.conn.host, self.conn.port
                )
            }
        };

        let con = get_redis_connection(self.conn.id.unwrap(), &url)?;
        Ok(con)
    }
}
