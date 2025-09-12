use r2d2_redis::redis::{self, Commands};
use serde::{Deserialize, Serialize};

use crate::{
    cache::get_redis_connection,
    domain::{self, connection::connection::Connection},
    errors::ServiceError,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZSetMember {
    pub member: String,
    pub score: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZSetRange {
    pub members: Vec<ZSetMember>,
    pub total_count: usize,
}
pub struct RedisCmd {
    pub conn: domain::connection::connection::Connection,
    pub db: u8,
}

impl RedisCmd {
    pub fn new(conn: Connection, db: u8) -> Self {
        Self { conn, db }
    }

    pub fn keys(&self) -> Result<Vec<String>, ServiceError> {
        let mut conn = self.get_connection()?;
        redis::cmd("select").arg(self.db).execute(&mut conn);
        let keys = conn.scan()?.collect();
        Ok(keys)
    }

    pub fn get(&self, key: &str) -> Result<Option<String>, ServiceError> {
        let mut conn = self.get_connection()?;
        redis::cmd("select").arg(self.db).execute(&mut conn);

        // 首先检查键的类型
        let key_type: String = redis::cmd("TYPE").arg(key).query(&mut conn)?;

        match key_type.as_str() {
            "string" => {
                let value: Option<String> = conn.get(key)?;
                Ok(value)
            }
            "list" => {
                // 获取列表的所有元素
                let values: Vec<String> = redis::cmd("LRANGE")
                    .arg(key)
                    .arg(0)
                    .arg(-1)
                    .query(&mut conn)?;
                Ok(Some(
                    serde_json::to_string_pretty(&values)
                        .unwrap_or_else(|_| format!("{:?}", values)),
                ))
            }
            "set" => {
                // 获取集合的所有成员
                let values: Vec<String> = redis::cmd("SMEMBERS").arg(key).query(&mut conn)?;
                Ok(Some(
                    serde_json::to_string_pretty(&values)
                        .unwrap_or_else(|_| format!("{:?}", values)),
                ))
            }
            "hash" => {
                // 获取哈希的所有字段和值
                let values: std::collections::HashMap<String, String> =
                    redis::cmd("HGETALL").arg(key).query(&mut conn)?;
                Ok(Some(
                    serde_json::to_string_pretty(&values)
                        .unwrap_or_else(|_| format!("{:?}", values)),
                ))
            }
            "zset" => {
                // 获取有序集合的所有成员和分数
                let values: Vec<(String, f64)> = redis::cmd("ZRANGE")
                    .arg(key)
                    .arg(0)
                    .arg(-1)
                    .arg("WITHSCORES")
                    .query(&mut conn)?;
                let zset_data: Vec<serde_json::Value> = values
                    .into_iter()
                    .map(|(member, score)| {
                        serde_json::json!({
                            "member": member,
                            "score": score
                        })
                    })
                    .collect();
                Ok(Some(
                    serde_json::to_string_pretty(&zset_data)
                        .unwrap_or_else(|_| format!("{:?}", zset_data)),
                ))
            }
            "none" => {
                // 键不存在
                Ok(None)
            }
            _ => {
                // 未知类型，尝试作为字符串获取
                let value: Option<String> = conn.get(key).unwrap_or(None);
                Ok(value)
            }
        }
    }

    pub fn set(&self, key: &str, value: &str) -> Result<String, ServiceError> {
        let mut conn = self.get_connection()?;
        redis::cmd("select").arg(self.db).execute(&mut conn);
        let result: String = conn.set(key, value)?;
        Ok(result)
    }

    pub fn delete(&self, key: &str) -> Result<usize, ServiceError> {
        let mut conn = self.get_connection()?;
        redis::cmd("select").arg(self.db).execute(&mut conn);
        let result = conn.del(key)?;
        Ok(result)
    }

    pub fn ttl(&self, key: &str) -> Result<i64, ServiceError> {
        let mut conn = self.get_connection()?;
        redis::cmd("select").arg(self.db).execute(&mut conn);
        let result: i64 = conn.ttl(key)?;
        Ok(result)
    }

    pub fn db_size(&self) -> Result<i64, ServiceError> {
        let mut conn = self.get_connection()?;
        redis::cmd("select").arg(self.db).execute(&mut conn);
        let result: i64 = redis::cmd("DBSIZE").query(&mut conn)?;
        Ok(result)
    }

    pub fn info(&self) -> Result<String, ServiceError> {
        let mut conn = self.get_connection()?;
        let result = redis::cmd("INFO").query(&mut conn)?;
        Ok(result)
    }

    // ZSet operations
    pub fn zrange_with_scores(
        &self,
        key: &str,
        start: isize,
        stop: isize,
    ) -> Result<ZSetRange, ServiceError> {
        let mut conn = self.get_connection()?;
        redis::cmd("select").arg(self.db).execute(&mut conn);

        // Get total count
        let total_count: usize = redis::cmd("ZCARD").arg(key).query(&mut conn)?;

        // Get range with scores
        let result: Vec<(String, f64)> = redis::cmd("ZRANGE")
            .arg(key)
            .arg(start)
            .arg(stop)
            .arg("WITHSCORES")
            .query(&mut conn)?;

        let members: Vec<ZSetMember> = result
            .into_iter()
            .map(|(member, score)| ZSetMember { member, score })
            .collect();

        Ok(ZSetRange {
            members,
            total_count,
        })
    }

    pub fn zrevrange_with_scores(
        &self,
        key: &str,
        start: isize,
        stop: isize,
    ) -> Result<ZSetRange, ServiceError> {
        let mut conn = self.get_connection()?;
        redis::cmd("select").arg(self.db).execute(&mut conn);

        // Get total count
        let total_count: usize = redis::cmd("ZCARD").arg(key).query(&mut conn)?;

        // Get reverse range with scores
        let result: Vec<(String, f64)> = redis::cmd("ZREVRANGE")
            .arg(key)
            .arg(start)
            .arg(stop)
            .arg("WITHSCORES")
            .query(&mut conn)?;

        let members: Vec<ZSetMember> = result
            .into_iter()
            .map(|(member, score)| ZSetMember { member, score })
            .collect();

        Ok(ZSetRange {
            members,
            total_count,
        })
    }

    pub fn zadd(&self, key: &str, score: f64, member: &str) -> Result<i32, ServiceError> {
        let mut conn = self.get_connection()?;
        redis::cmd("select").arg(self.db).execute(&mut conn);
        let result: i32 = redis::cmd("ZADD")
            .arg(key)
            .arg(score)
            .arg(member)
            .query(&mut conn)?;
        Ok(result)
    }

    pub fn zrem(&self, key: &str, member: &str) -> Result<i32, ServiceError> {
        let mut conn = self.get_connection()?;
        redis::cmd("select").arg(self.db).execute(&mut conn);
        let result: i32 = redis::cmd("ZREM").arg(key).arg(member).query(&mut conn)?;
        Ok(result)
    }

    pub fn zscore(&self, key: &str, member: &str) -> Result<Option<f64>, ServiceError> {
        let mut conn = self.get_connection()?;
        redis::cmd("select").arg(self.db).execute(&mut conn);
        let result: Option<f64> = redis::cmd("ZSCORE").arg(key).arg(member).query(&mut conn)?;
        Ok(result)
    }

    pub fn zcard(&self, key: &str) -> Result<usize, ServiceError> {
        let mut conn = self.get_connection()?;
        redis::cmd("select").arg(self.db).execute(&mut conn);
        let result: usize = redis::cmd("ZCARD").arg(key).query(&mut conn)?;
        Ok(result)
    }

    pub fn key_type(&self, key: &str) -> Result<String, ServiceError> {
        let mut conn = self.get_connection()?;
        redis::cmd("select").arg(self.db).execute(&mut conn);
        let result: String = redis::cmd("TYPE").arg(key).query(&mut conn)?;
        Ok(result)
    }

    // List operations
    pub fn lpush(&self, key: &str, value: &str) -> Result<i32, ServiceError> {
        let mut conn = self.get_connection()?;
        redis::cmd("select").arg(self.db).execute(&mut conn);
        let result: i32 = redis::cmd("LPUSH").arg(key).arg(value).query(&mut conn)?;
        Ok(result)
    }

    pub fn rpush(&self, key: &str, value: &str) -> Result<i32, ServiceError> {
        let mut conn = self.get_connection()?;
        redis::cmd("select").arg(self.db).execute(&mut conn);
        let result: i32 = redis::cmd("RPUSH").arg(key).arg(value).query(&mut conn)?;
        Ok(result)
    }

    pub fn lset(&self, key: &str, index: i32, value: &str) -> Result<String, ServiceError> {
        let mut conn = self.get_connection()?;
        redis::cmd("select").arg(self.db).execute(&mut conn);
        let result: String = redis::cmd("LSET")
            .arg(key)
            .arg(index)
            .arg(value)
            .query(&mut conn)?;
        Ok(result)
    }

    pub fn lrem(&self, key: &str, count: i32, value: &str) -> Result<i32, ServiceError> {
        let mut conn = self.get_connection()?;
        redis::cmd("select").arg(self.db).execute(&mut conn);
        let result: i32 = redis::cmd("LREM")
            .arg(key)
            .arg(count)
            .arg(value)
            .query(&mut conn)?;
        Ok(result)
    }

    // Set operations
    pub fn sadd(&self, key: &str, member: &str) -> Result<i32, ServiceError> {
        let mut conn = self.get_connection()?;
        redis::cmd("select").arg(self.db).execute(&mut conn);
        let result: i32 = redis::cmd("SADD").arg(key).arg(member).query(&mut conn)?;
        Ok(result)
    }

    pub fn srem(&self, key: &str, member: &str) -> Result<i32, ServiceError> {
        let mut conn = self.get_connection()?;
        redis::cmd("select").arg(self.db).execute(&mut conn);
        let result: i32 = redis::cmd("SREM").arg(key).arg(member).query(&mut conn)?;
        Ok(result)
    }

    // Hash operations
    pub fn hset(&self, key: &str, field: &str, value: &str) -> Result<i32, ServiceError> {
        let mut conn = self.get_connection()?;
        redis::cmd("select").arg(self.db).execute(&mut conn);
        let result: i32 = redis::cmd("HSET")
            .arg(key)
            .arg(field)
            .arg(value)
            .query(&mut conn)?;
        Ok(result)
    }

    pub fn hget(&self, key: &str, field: &str) -> Result<Option<String>, ServiceError> {
        let mut conn = self.get_connection()?;
        redis::cmd("select").arg(self.db).execute(&mut conn);
        let result: Option<String> = redis::cmd("HGET").arg(key).arg(field).query(&mut conn)?;
        Ok(result)
    }

    pub fn hdel(&self, key: &str, field: &str) -> Result<i32, ServiceError> {
        let mut conn = self.get_connection()?;
        redis::cmd("select").arg(self.db).execute(&mut conn);
        let result: i32 = redis::cmd("HDEL").arg(key).arg(field).query(&mut conn)?;
        Ok(result)
    }

    pub fn ping(&self) -> Result<String, ServiceError> {
        let mut conn = self.get_connection()?;
        let result: String = redis::cmd("PING").query(&mut conn)?;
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

        let con = get_redis_connection(self.conn.id, &url)?;
        Ok(con)
    }
}
