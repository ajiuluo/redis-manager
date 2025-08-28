use std::sync::Arc;

use crate::{
    application::query::{
        redis_info::RedisInfo,
        tree_node::{Tree, TreeNode},
    },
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

    pub fn keys(&self, id: i32, db: u8) -> anyhow::Result<Vec<String>> {
        let connection = self.connection_repo.get_connection_by_id(id)?.unwrap();
        let cmd = RedisCmd::new(connection, db);
        Ok(cmd.keys()?)
    }

    pub fn keys_tree(&self, id: i32, db: u8) -> anyhow::Result<Vec<Tree>> {
        let connection = self.connection_repo.get_connection_by_id(id)?.unwrap();
        let cmd = RedisCmd::new(connection, db);
        let keys = cmd.keys()?;
        Ok(TreeNode::build(keys))
    }

    pub fn get(&self, id: i32, db: u8, key: &str) -> anyhow::Result<Option<String>> {
        let connection = self.connection_repo.get_connection_by_id(id)?.unwrap();
        let cmd = RedisCmd::new(connection, db);
        Ok(cmd.get(key)?)
    }

    pub fn set(&self, id: i32, db: u8, key: &str, value: &str) -> anyhow::Result<String> {
        let connection = self.connection_repo.get_connection_by_id(id)?.unwrap();
        let cmd = RedisCmd::new(connection, db);
        Ok(cmd.set(key, value)?)
    }

    pub fn delete(&self, id: i32, db: u8, key: &str) -> anyhow::Result<usize> {
        let connection = self.connection_repo.get_connection_by_id(id)?.unwrap();
        let cmd = RedisCmd::new(connection, db);
        Ok(cmd.delete(key)?)
    }

    pub fn info(&self, id: i32) -> anyhow::Result<RedisInfo> {
        let connection = self.connection_repo.get_connection_by_id(id)?.unwrap();
        let cmd = RedisCmd::new(connection, 0);
        let info = cmd.info()?;
        Ok(RedisInfo::parse_info(&info))
    }

    pub fn close_connection(&self, id: i32) -> anyhow::Result<()> {
        cache::close_redis_connection(id);
        Ok(())
    }
}

mod tests {
    use super::*;
    use crate::domain::connection::repository::ConnectionRepository;
    use crate::infrastructure::db::sqlite_repository::SqliteRepository;

    #[test]
    fn test_info() {
        let connection_repo = Arc::new(SqliteRepository::new());
        let service = RedisCmdService::new(connection_repo);

        let result = service.info(10);

        println!("{:?}", result.unwrap());
        // assert!(result.is_ok());
    }

    #[test]
    fn keys_tree() {
        let connection_repo = Arc::new(SqliteRepository::new());
        let service = RedisCmdService::new(connection_repo);

        let result = service.keys_tree(10, 2).unwrap();
        let pretty_json = serde_json::to_string_pretty(&result).unwrap();
        println!("Pretty JSON:\n{}", pretty_json);
        // assert!(result.is_ok());
    }
}
