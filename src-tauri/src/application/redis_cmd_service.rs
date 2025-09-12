use std::sync::Arc;

use crate::{
    application::query::{
        redis_info::RedisInfo,
        tree_node::{TreeNode, RedisTreeNodeDto},
    },
    cache,
    domain::{connection::repository::ConnectionRepository, redis::redis::{RedisCmd, ZSetRange}},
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

    pub fn keys_tree(&self, id: i32, db: u8) -> anyhow::Result<Vec<RedisTreeNodeDto>> {
        let connection = self.connection_repo.get_connection_by_id(id)?.unwrap();
        let cmd = RedisCmd::new(connection, db);
        let keys = cmd.keys()?;
        Ok(TreeNode::build_dto(keys))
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

    pub fn ttl(&self, id: i32, db: u8, key: &str) -> anyhow::Result<i64> {
        let connection = self.connection_repo.get_connection_by_id(id)?.unwrap();
        let cmd = RedisCmd::new(connection, db);
        Ok(cmd.ttl(key)?)
    }

    pub fn info(&self, id: i32) -> anyhow::Result<RedisInfo> {
        let connection = self.connection_repo.get_connection_by_id(id)?.unwrap();
        let cmd = RedisCmd::new(connection, 0);
        let info = cmd.info()?;
        Ok(RedisInfo::parse_info(&info))
    }

    pub fn db_size(&self, id: i32, db: u8) -> anyhow::Result<i64> {
        let connection = self.connection_repo.get_connection_by_id(id)?.unwrap();
        let cmd = RedisCmd::new(connection, db);
        Ok(cmd.db_size()?)
    }

    pub fn close_connection(&self, id: i32) -> anyhow::Result<()> {
        cache::close_redis_connection(id);
        Ok(())
    }

    // ZSet operations
    pub fn zrange_with_scores(&self, id: i32, db: u8, key: &str, start: isize, stop: isize) -> anyhow::Result<ZSetRange> {
        let connection = self.connection_repo.get_connection_by_id(id)?.unwrap();
        let cmd = RedisCmd::new(connection, db);
        Ok(cmd.zrange_with_scores(key, start, stop)?)
    }
    
    pub fn zrevrange_with_scores(&self, id: i32, db: u8, key: &str, start: isize, stop: isize) -> anyhow::Result<ZSetRange> {
        let connection = self.connection_repo.get_connection_by_id(id)?.unwrap();
        let cmd = RedisCmd::new(connection, db);
        Ok(cmd.zrevrange_with_scores(key, start, stop)?)
    }
    
    pub fn zadd(&self, id: i32, db: u8, key: &str, score: f64, member: &str) -> anyhow::Result<i32> {
        let connection = self.connection_repo.get_connection_by_id(id)?.unwrap();
        let cmd = RedisCmd::new(connection, db);
        Ok(cmd.zadd(key, score, member)?)
    }
    
    pub fn zrem(&self, id: i32, db: u8, key: &str, member: &str) -> anyhow::Result<i32> {
        let connection = self.connection_repo.get_connection_by_id(id)?.unwrap();
        let cmd = RedisCmd::new(connection, db);
        Ok(cmd.zrem(key, member)?)
    }
    
    pub fn zscore(&self, id: i32, db: u8, key: &str, member: &str) -> anyhow::Result<Option<f64>> {
        let connection = self.connection_repo.get_connection_by_id(id)?.unwrap();
        let cmd = RedisCmd::new(connection, db);
        Ok(cmd.zscore(key, member)?)
    }

    // List operations
    pub fn lpush(&self, id: i32, db: u8, key: &str, value: &str) -> anyhow::Result<i32> {
        let connection = self.connection_repo.get_connection_by_id(id)?.unwrap();
        let cmd = RedisCmd::new(connection, db);
        Ok(cmd.lpush(key, value)?)
    }
    
    pub fn rpush(&self, id: i32, db: u8, key: &str, value: &str) -> anyhow::Result<i32> {
        let connection = self.connection_repo.get_connection_by_id(id)?.unwrap();
        let cmd = RedisCmd::new(connection, db);
        Ok(cmd.rpush(key, value)?)
    }
    
    pub fn lset(&self, id: i32, db: u8, key: &str, index: i32, value: &str) -> anyhow::Result<String> {
        let connection = self.connection_repo.get_connection_by_id(id)?.unwrap();
        let cmd = RedisCmd::new(connection, db);
        Ok(cmd.lset(key, index, value)?)
    }
    
    pub fn lrem(&self, id: i32, db: u8, key: &str, count: i32, value: &str) -> anyhow::Result<i32> {
        let connection = self.connection_repo.get_connection_by_id(id)?.unwrap();
        let cmd = RedisCmd::new(connection, db);
        Ok(cmd.lrem(key, count, value)?)
    }

    // Set operations
    pub fn sadd(&self, id: i32, db: u8, key: &str, member: &str) -> anyhow::Result<i32> {
        let connection = self.connection_repo.get_connection_by_id(id)?.unwrap();
        let cmd = RedisCmd::new(connection, db);
        Ok(cmd.sadd(key, member)?)
    }
    
    pub fn srem(&self, id: i32, db: u8, key: &str, member: &str) -> anyhow::Result<i32> {
        let connection = self.connection_repo.get_connection_by_id(id)?.unwrap();
        let cmd = RedisCmd::new(connection, db);
        Ok(cmd.srem(key, member)?)
    }

    // Hash operations
    pub fn hset(&self, id: i32, db: u8, key: &str, field: &str, value: &str) -> anyhow::Result<i32> {
        let connection = self.connection_repo.get_connection_by_id(id)?.unwrap();
        let cmd = RedisCmd::new(connection, db);
        Ok(cmd.hset(key, field, value)?)
    }
    
    pub fn hget(&self, id: i32, db: u8, key: &str, field: &str) -> anyhow::Result<Option<String>> {
        let connection = self.connection_repo.get_connection_by_id(id)?.unwrap();
        let cmd = RedisCmd::new(connection, db);
        Ok(cmd.hget(key, field)?)
    }
    
    pub fn hdel(&self, id: i32, db: u8, key: &str, field: &str) -> anyhow::Result<i32> {
        let connection = self.connection_repo.get_connection_by_id(id)?.unwrap();
        let cmd = RedisCmd::new(connection, db);
        Ok(cmd.hdel(key, field)?)
    }
    
    pub fn zcard(&self, id: i32, db: u8, key: &str) -> anyhow::Result<usize> {
        let connection = self.connection_repo.get_connection_by_id(id)?.unwrap();
        let cmd = RedisCmd::new(connection, db);
        Ok(cmd.zcard(key)?)
    }
    
    pub fn key_type(&self, id: i32, db: u8, key: &str) -> anyhow::Result<String> {
        let connection = self.connection_repo.get_connection_by_id(id)?.unwrap();
        let cmd = RedisCmd::new(connection, db);
        Ok(cmd.key_type(key)?)
    }
    
    pub fn ping(&self, id: i32) -> anyhow::Result<String> {
        let connection = self.connection_repo.get_connection_by_id(id)?.unwrap();
        let cmd = RedisCmd::new(connection, 0);
        Ok(cmd.ping()?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infrastructure::db::sqlite_repository::SqliteRepository;

    #[test]
    fn test_connect() {
        let connection_repo = Arc::new(SqliteRepository::new());
        let service = RedisCmdService::new(connection_repo);

        let result = service.ping(2);

        println!("{:?}", result.unwrap());
        // assert!(result.is_ok());
    }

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
