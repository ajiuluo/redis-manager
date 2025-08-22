use std::sync::Arc;

use crate::{
    cache,
    domain::{connection::repository::ConnectionRepository, redis::redis::RedisCmd},
};

pub struct RedisCmdService {
    connection_repo: Arc<dyn ConnectionRepository>,
}

impl RedisCmdService {
    pub fn new(connection_repo: Arc<dyn ConnectionRepository>) -> Self {
        Self { connection_repo }
    }

    pub fn keys(&self, id: i32) -> anyhow::Result<Vec<String>> {
        let connection = self.connection_repo.get_connection_by_id(id)?.unwrap();
        let cmd = RedisCmd::new(connection);
        Ok(cmd.keys()?)
    }

    pub fn get(&self, id: i32, key: &str) -> anyhow::Result<Option<String>> {
        let connection = self.connection_repo.get_connection_by_id(id)?.unwrap();
        let cmd = RedisCmd::new(connection);
        Ok(cmd.get(key)?)
    }

    pub fn set(&self, id: i32, key: &str, value: &str) -> anyhow::Result<String> {
        let connection = self.connection_repo.get_connection_by_id(id)?.unwrap();
        let cmd = RedisCmd::new(connection);
        Ok(cmd.set(key, value)?)
    }

    pub fn delete(&self, id: i32, key: &str) -> anyhow::Result<usize> {
        let connection = self.connection_repo.get_connection_by_id(id)?.unwrap();
        let cmd = RedisCmd::new(connection);
        Ok(cmd.delete(key)?)
    }

    pub fn close_connection(&self, id: i32) -> anyhow::Result<()> {
        cache::close_redis_connection(id);
        Ok(())
    }
}


