use std::sync::Arc;

use crate::application::{
    query::{redis_info::RedisInfo, tree_node::RedisTreeNodeDto}, 
    redis_cmd_service::RedisCmdService
};
use crate::domain::redis::redis::{ZSetRange};

#[tauri::command]
pub fn command_get_value(
    svc: tauri::State<'_, Arc<RedisCmdService>>,
    db: u8,
    id: i32,
    key: String,
) -> Result<String, String> {
    let value = svc.get(id, db, &key).map_err(|e| e.to_string())?;
    Ok(if let Some(value) = value {
        value
    } else {
        "".to_string()
    })
}

#[tauri::command]
pub fn command_set_value(
    svc: tauri::State<'_, Arc<RedisCmdService>>,
    db: u8,
    id: i32,
    key: String,
    value: String,
) -> Result<(), String> {
    svc.set(id, db, &key, &value).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn command_keys(
    svc: tauri::State<'_, Arc<RedisCmdService>>,
    db: u8,
    id: i32,
) -> Result<Vec<String>, String> {
    let keys = svc.keys(id, db).map_err(|e| e.to_string())?;
    Ok(keys)
}

#[tauri::command]
pub fn command_keys_tree(
    svc: tauri::State<'_, Arc<RedisCmdService>>,
    db: u8,
    id: i32,
) -> Result<Vec<RedisTreeNodeDto>, String> {
    let tree = svc.keys_tree(id, db).map_err(|e| e.to_string())?;
    Ok(tree)
}

#[tauri::command]
pub fn command_close_connection(
    svc: tauri::State<'_, Arc<RedisCmdService>>,
    id: i32,
) -> Result<(), String> {
    svc.close_connection(id).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn command_ttl(
    svc: tauri::State<'_, Arc<RedisCmdService>>,
    db: u8,
    id: i32,
    key: String,
) -> Result<i64, String> {
    let ttl = svc.ttl(id, db, &key).map_err(|e| e.to_string())?;
    Ok(ttl)
}

#[tauri::command]
pub fn command_db_size(
    svc: tauri::State<'_, Arc<RedisCmdService>>,
    db: u8,
    id: i32,
) -> Result<i64, String> {
    let size = svc.db_size(id, db).map_err(|e| e.to_string())?;
    Ok(size)
}

#[tauri::command]
pub fn command_info(
    svc: tauri::State<'_, Arc<RedisCmdService>>,
    id: i32,
) -> Result<RedisInfo, String> {
    let info = svc.info(id).map_err(|e| e.to_string())?;
    Ok(info)
}

// ZSet Commands
#[tauri::command]
pub fn command_zrange_with_scores(
    svc: tauri::State<'_, Arc<RedisCmdService>>,
    db: u8,
    id: i32,
    key: String,
    start: isize,
    stop: isize,
) -> Result<ZSetRange, String> {
    let result = svc.zrange_with_scores(id, db, &key, start, stop).map_err(|e| e.to_string())?;
    Ok(result)
}

#[tauri::command]
pub fn command_zrevrange_with_scores(
    svc: tauri::State<'_, Arc<RedisCmdService>>,
    db: u8,
    id: i32,
    key: String,
    start: isize,
    stop: isize,
) -> Result<ZSetRange, String> {
    let result = svc.zrevrange_with_scores(id, db, &key, start, stop).map_err(|e| e.to_string())?;
    Ok(result)
}

#[tauri::command]
pub fn command_zadd(
    svc: tauri::State<'_, Arc<RedisCmdService>>,
    db: u8,
    id: i32,
    key: String,
    score: f64,
    member: String,
) -> Result<i32, String> {
    let result = svc.zadd(id, db, &key, score, &member).map_err(|e| e.to_string())?;
    Ok(result)
}

#[tauri::command]
pub fn command_zrem(
    svc: tauri::State<'_, Arc<RedisCmdService>>,
    db: u8,
    id: i32,
    key: String,
    member: String,
) -> Result<i32, String> {
    let result = svc.zrem(id, db, &key, &member).map_err(|e| e.to_string())?;
    Ok(result)
}

#[tauri::command]
pub fn command_zscore(
    svc: tauri::State<'_, Arc<RedisCmdService>>,
    db: u8,
    id: i32,
    key: String,
    member: String,
) -> Result<Option<f64>, String> {
    let result = svc.zscore(id, db, &key, &member).map_err(|e| e.to_string())?;
    Ok(result)
}

#[tauri::command]
pub fn command_zcard(
    svc: tauri::State<'_, Arc<RedisCmdService>>,
    db: u8,
    id: i32,
    key: String,
) -> Result<usize, String> {
    let result = svc.zcard(id, db, &key).map_err(|e| e.to_string())?;
    Ok(result)
}

#[tauri::command]
pub fn command_key_type(
    svc: tauri::State<'_, Arc<RedisCmdService>>,
    db: u8,
    id: i32,
    key: String,
) -> Result<String, String> {
    let result = svc.key_type(id, db, &key).map_err(|e| e.to_string())?;
    Ok(result)
}

// List Commands
#[tauri::command]
pub fn command_lpush(
    svc: tauri::State<'_, Arc<RedisCmdService>>,
    db: u8,
    id: i32,
    key: String,
    value: String,
) -> Result<i32, String> {
    let result = svc.lpush(id, db, &key, &value).map_err(|e| e.to_string())?;
    Ok(result)
}

#[tauri::command]
pub fn command_rpush(
    svc: tauri::State<'_, Arc<RedisCmdService>>,
    db: u8,
    id: i32,
    key: String,
    value: String,
) -> Result<i32, String> {
    let result = svc.rpush(id, db, &key, &value).map_err(|e| e.to_string())?;
    Ok(result)
}

#[tauri::command]
pub fn command_lset(
    svc: tauri::State<'_, Arc<RedisCmdService>>,
    db: u8,
    id: i32,
    key: String,
    index: i32,
    value: String,
) -> Result<String, String> {
    let result = svc.lset(id, db, &key, index, &value).map_err(|e| e.to_string())?;
    Ok(result)
}

#[tauri::command]
pub fn command_lrem(
    svc: tauri::State<'_, Arc<RedisCmdService>>,
    db: u8,
    id: i32,
    key: String,
    count: i32,
    value: String,
) -> Result<i32, String> {
    let result = svc.lrem(id, db, &key, count, &value).map_err(|e| e.to_string())?;
    Ok(result)
}

// Set Commands
#[tauri::command]
pub fn command_sadd(
    svc: tauri::State<'_, Arc<RedisCmdService>>,
    db: u8,
    id: i32,
    key: String,
    member: String,
) -> Result<i32, String> {
    let result = svc.sadd(id, db, &key, &member).map_err(|e| e.to_string())?;
    Ok(result)
}

#[tauri::command]
pub fn command_srem(
    svc: tauri::State<'_, Arc<RedisCmdService>>,
    db: u8,
    id: i32,
    key: String,
    member: String,
) -> Result<i32, String> {
    let result = svc.srem(id, db, &key, &member).map_err(|e| e.to_string())?;
    Ok(result)
}

// Hash Commands
#[tauri::command]
pub fn command_hset(
    svc: tauri::State<'_, Arc<RedisCmdService>>,
    db: u8,
    id: i32,
    key: String,
    field: String,
    value: String,
) -> Result<i32, String> {
    let result = svc.hset(id, db, &key, &field, &value).map_err(|e| e.to_string())?;
    Ok(result)
}

#[tauri::command]
pub fn command_hget(
    svc: tauri::State<'_, Arc<RedisCmdService>>,
    db: u8,
    id: i32,
    key: String,
    field: String,
) -> Result<Option<String>, String> {
    let result = svc.hget(id, db, &key, &field).map_err(|e| e.to_string())?;
    Ok(result)
}

#[tauri::command]
pub fn command_hdel(
    svc: tauri::State<'_, Arc<RedisCmdService>>,
    db: u8,
    id: i32,
    key: String,
    field: String,
) -> Result<i32, String> {
    let result = svc.hdel(id, db, &key, &field).map_err(|e| e.to_string())?;
    Ok(result)
}

#[tauri::command]
pub fn command_ping(
    svc: tauri::State<'_, Arc<RedisCmdService>>,
    id: i32,
) -> Result<String, String> {
    let result = svc.ping(id).map_err(|e| e.to_string())?;
    Ok(result)
}
