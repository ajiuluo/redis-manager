use dashmap::DashMap;
use once_cell::sync::Lazy;
use r2d2_redis::redis::{Client, Connection, RedisResult};

static REDIS_CLENTS: Lazy<DashMap<i32, Client>> = Lazy::new(|| DashMap::new());

pub fn get_redis_connection(id: Option<i32>, url: &str) -> RedisResult<Connection> {
    if let Some(id) = id {
        let client = REDIS_CLENTS.entry(id).or_insert_with(|| {
            // 如果缓存不存在，则创建 Client
            Client::open(url).expect("invalid redis url")
        });
        // 获取异步连接
        client.get_connection()
    } else {
        Client::open(url)
            .expect("invalid redis url")
            .get_connection()
    }
}

pub fn close_redis_connection(id: i32) {
    REDIS_CLENTS.remove(&id);
}
